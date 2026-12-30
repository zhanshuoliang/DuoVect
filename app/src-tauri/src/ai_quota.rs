//! AI Token & Quota Collector (Codex JSONL + Antigravity `agy usage` + Volcengine `GetAFPUsage`).
//! Pure read-only local telemetry plus optional direct Volcengine V4-signed quota query.

use chrono::{DateTime, Datelike, Local, TimeZone, Utc};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::{Instant, SystemTime},
};

#[cfg(windows)]
fn hide_cmd(cmd: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x08000000);
    cmd
}

#[cfg(not(windows))]
fn hide_cmd(cmd: &mut Command) -> &mut Command {
    cmd
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaWindow {
    pub label: String,
    pub remaining_pct: u8,
    pub resets_at: Option<String>,
    pub low: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderQuota {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub source: String,
    pub available: bool,
    pub primary_pct: Option<u8>,
    pub low_alert: bool,
    pub today_tokens: u64,
    pub total_tokens: u64,
    pub windows: Vec<QuotaWindow>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyTrendPoint {
    pub day: String,
    pub codex: u64,
    pub antigravity: u64,
    pub volcengine: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiQuotaSnapshot {
    pub updated_at: i64,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub cached_tokens: u64,
    pub output_tokens: u64,
    pub cache_hit_pct: u8,
    pub messages: u64,
    pub active_minutes: u64,
    pub tpm: u64,
    pub trend_7d: Vec<DailyTrendPoint>,
    pub providers: Vec<ProviderQuota>,
}

#[derive(Default)]
pub struct AiQuotaCache {
    inner: Mutex<Option<(Instant, String, AiQuotaSnapshot)>>,
}

impl AiQuotaCache {
    pub fn get_if_fresh(&self, range: &str, max_age_secs: u64) -> Option<AiQuotaSnapshot> {
        let guard = self.inner.lock().ok()?;
        let (ts, cached_range, snap) = guard.as_ref()?;
        if cached_range == range && ts.elapsed().as_secs() < max_age_secs {
            Some(snap.clone())
        } else {
            None
        }
    }

    pub fn set(&self, range: &str, snap: AiQuotaSnapshot) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = Some((Instant::now(), range.to_owned(), snap));
        }
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = None;
        }
    }
}

// ---------------- Crypto: Pure-Rust HMAC-SHA256 & Hex ----------------

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{:02x}", b);
    }
    s
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    to_hex(&hasher.finalize())
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k_block = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let mut h = Sha256::new();
        h.update(key);
        k_block[..32].copy_from_slice(&h.finalize());
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let mut out = [0u8; 32];
    out.copy_from_slice(&outer.finalize());
    out
}

// ---------------- Helpers ----------------

fn user_home_dir() -> Option<PathBuf> {
    std::env::var_os("DUOVECT_USER_HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn epoch_to_rfc3339(secs: i64) -> Option<String> {
    Utc.timestamp_opt(secs, 0)
        .single()
        .map(|dt| dt.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn collect_jsonl_files(dir: &Path, out: &mut Vec<(PathBuf, SystemTime)>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if out.len() >= limit {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl_files(&path, out, limit);
        } else if path.extension().and_then(|e| e.to_str()) == Some("jsonl") {
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            out.push((path, mtime));
        }
    }
}

// ---------------- Collector 1: Codex (~/.codex/sessions) ----------------

#[derive(Default)]
struct CodexStats {
    input_tokens: u64,
    cached_tokens: u64,
    output_tokens: u64,
    total_tokens: u64,
    today_tokens: u64,
    messages: u64,
    active_sessions: u64,
    by_day: BTreeMap<String, u64>,
    windows: Vec<QuotaWindow>,
}

fn parse_rate_limits_value(rl: &Value) -> Vec<QuotaWindow> {
    let mut windows = Vec::new();
    for (key, default_label) in [("primary", "5-hour Window"), ("secondary", "Weekly Window")] {
        let Some(w) = rl.get(key).filter(|v| v.is_object()) else { continue };
        let label = match w.get("window_minutes").and_then(Value::as_i64) {
            Some(m) if m >= 7200 => "Weekly Window",
            Some(m) if m <= 600 => "5-hour Window",
            _ => default_label,
        };
        let used = w
            .get("used_percent")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            .clamp(0.0, 100.0);
        let rem = (100.0 - used).round().clamp(0.0, 100.0) as u8;
        let resets_at = w
            .get("resets_at")
            .and_then(|v| v.as_i64())
            .and_then(epoch_to_rfc3339);
        windows.push(QuotaWindow {
            label: label.to_owned(),
            remaining_pct: rem,
            resets_at,
            low: rem < 15,
        });
    }
    windows
}

fn collect_codex(range: &str) -> (ProviderQuota, CodexStats) {
    let mut stats = CodexStats::default();
    let Some(home) = user_home_dir() else {
        return (
            ProviderQuota {
                id: "codex".into(),
                name: "Codex".into(),
                plan: "未找到目录".into(),
                source: "local-jsonl".into(),
                available: false,
                primary_pct: None,
                low_alert: false,
                today_tokens: 0,
                total_tokens: 0,
                windows: Vec::new(),
                error: Some("HOME directory unavailable".into()),
            },
            stats,
        );
    };

    let sessions_dir = home.join(".codex").join("sessions");
    if !sessions_dir.exists() {
        return (
            ProviderQuota {
                id: "codex".into(),
                name: "Codex".into(),
                plan: "未检测到会话".into(),
                source: "local-jsonl".into(),
                available: false,
                primary_pct: None,
                low_alert: false,
                today_tokens: 0,
                total_tokens: 0,
                windows: Vec::new(),
                error: None,
            },
            stats,
        );
    }

    let mut files = Vec::new();
    collect_jsonl_files(&sessions_dir, &mut files, 600);
    files.sort_by(|a, b| b.1.cmp(&a.1));

    let now_local = Local::now();
    let today_key = format!("{:04}-{:02}-{:02}", now_local.year(), now_local.month(), now_local.day());
    let now_epoch = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let cutoff_secs: u64 = match range {
        "today" => 2 * 86400,
        "7d" => 8 * 86400,
        "30d" => 31 * 86400,
        _ => 365 * 86400,
    };

    let mut latest_rl_ts: i64 = 0;

    for (path, mtime) in files.iter().take(240) {
        let f_epoch = mtime
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // Always inspect the top 10 newest files for rate_limits, skip older files outside range
        if now_epoch.saturating_sub(f_epoch) > cutoff_secs && latest_rl_ts > 0 {
            continue;
        }
        let Ok(file) = fs::File::open(path) else { continue };
        let reader = BufReader::new(file);

        let mut last_in = 0u64;
        let mut last_cached = 0u64;
        let mut last_out = 0u64;
        let mut last_total = 0u64;
        let mut file_msgs = 0u64;

        let dt_local: DateTime<Local> = (*mtime).into();
        let day_key = format!("{:04}-{:02}-{:02}", dt_local.year(), dt_local.month(), dt_local.day());

        for line in reader.lines().flatten() {
            if !line.contains("\"token_count\"") {
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            let Some(payload) = v.get("payload") else { continue };
            if payload.get("type").and_then(Value::as_str) != Some("token_count") {
                continue;
            }
            file_msgs += 1;
            if let Some(usage) = payload.get("info").and_then(|i| i.get("total_token_usage")) {
                last_in = usage.get("input_tokens").and_then(Value::as_u64).unwrap_or(last_in);
                last_cached = usage.get("cached_input_tokens").and_then(Value::as_u64).unwrap_or(last_cached);
                last_out = usage.get("output_tokens").and_then(Value::as_u64).unwrap_or(last_out);
                last_total = usage.get("total_tokens").and_then(Value::as_u64).unwrap_or(last_total);
            }
            if let Some(rl) = payload.get("rate_limits").filter(|x| x.is_object()) {
                let ts = v
                    .get("timestamp")
                    .and_then(Value::as_str)
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .map(|d| d.timestamp())
                    .unwrap_or(f_epoch as i64);
                if ts >= latest_rl_ts {
                    let parsed = parse_rate_limits_value(rl);
                    if !parsed.is_empty() {
                        latest_rl_ts = ts;
                        stats.windows = parsed;
                    }
                }
            }
        }

        if last_total > 0 {
            let include_in_range = match range {
                "today" => day_key == today_key,
                "7d" => now_epoch.saturating_sub(f_epoch) <= 7 * 86400,
                "30d" => now_epoch.saturating_sub(f_epoch) <= 30 * 86400,
                _ => true,
            };
            if day_key == today_key {
                stats.today_tokens += last_total;
            }
            *stats.by_day.entry(day_key).or_insert(0) += last_total;
            if include_in_range {
                stats.input_tokens += last_in;
                stats.cached_tokens += last_cached;
                stats.output_tokens += last_out;
                stats.total_tokens += last_total;
                stats.messages += file_msgs;
                stats.active_sessions += 1;
            }
        }
    }

    let primary_pct = stats.windows.first().map(|w| w.remaining_pct);
    let low_alert = stats.windows.iter().any(|w| w.low);
    let prov = ProviderQuota {
        id: "codex".into(),
        name: "Codex".into(),
        plan: "本地 JSONL 自动探测".into(),
        source: "local-jsonl".into(),
        available: stats.active_sessions > 0 || !stats.windows.is_empty(),
        primary_pct,
        low_alert,
        today_tokens: stats.today_tokens,
        total_tokens: stats.total_tokens,
        windows: stats.windows.clone(),
        error: None,
    };
    (prov, stats)
}

// ---------------- Collector 2: Antigravity (`agy usage`) ----------------

pub fn parse_agy_usage_output(raw: &str) -> Vec<QuotaWindow> {
    let mut windows = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        let group = cols[0].trim();
        let kind = cols[1].trim();
        let pct_str = cols[2].trim().trim_end_matches('%');
        let Ok(pct_f) = pct_str.parse::<f64>() else { continue };
        let pct = pct_f.round().clamp(0.0, 100.0) as u8;
        let resets_at = cols
            .get(3)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);

        let short_group = if group.to_lowercase().contains("gemini") {
            "Gemini"
        } else if group.to_lowercase().contains("claude") {
            "Claude/GPT"
        } else {
            group
        };
        let short_kind = if kind.to_lowercase().contains("five") || kind.contains("5") {
            "5-hour"
        } else if kind.to_lowercase().contains("week") {
            "Weekly"
        } else {
            kind
        };

        windows.push(QuotaWindow {
            label: format!("{short_group} {short_kind}"),
            remaining_pct: pct,
            resets_at,
            low: pct < 15,
        });
    }
    // Put 5-hour windows before weekly windows for each group for cleaner display
    windows.sort_by_key(|w| {
        let g = if w.label.starts_with("Gemini") { 0 } else { 1 };
        let k = if w.label.contains("5-hour") { 0 } else { 1 };
        (g, k)
    });
    windows
}

fn resolve_agy_binary() -> PathBuf {
    if let Some(path_os) = std::env::var_os("PATH") {
        let names: &[&str] = if cfg!(windows) {
            &["agy.exe", "agy.cmd", "agy"]
        } else {
            &["agy"]
        };
        for dir in std::env::split_paths(&path_os) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
    }
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local);
        for rel in [
            "agy\\bin\\agy.exe",
            "Microsoft\\WinGet\\Links\\agy.exe",
            "Programs\\Antigravity\\bin\\agy.exe",
        ] {
            let candidate = base.join(rel);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = user_home_dir() {
            for rel in [
                ".local/bin/agy",
                ".antigravity/antigravity/bin/agy",
            ] {
                let candidate = home.join(rel);
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
        for abs in [
            "/opt/homebrew/bin/agy",
            "/usr/local/bin/agy",
            "/Applications/Antigravity.app/Contents/Resources/app/bin/agy",
        ] {
            let candidate = PathBuf::from(abs);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    PathBuf::from("agy")
}

fn collect_antigravity(proxy_url: Option<&str>, allow_remote: bool) -> ProviderQuota {
    let mut conv_count = 0u64;
    if let Some(home) = user_home_dir() {
        let brain_dir = home.join(".gemini").join("antigravity").join("brain");
        if let Ok(entries) = fs::read_dir(brain_dir) {
            conv_count = entries.flatten().filter(|e| e.path().is_dir()).count() as u64;
        }
    }

    if !allow_remote {
        return ProviderQuota {
            id: "antigravity".into(),
            name: "Antigravity".into(),
            plan: "等待出口锁定".into(),
            source: "agy-cli".into(),
            available: false,
            primary_pct: None,
            low_alert: false,
            today_tokens: 0,
            total_tokens: 0,
            windows: Vec::new(),
            error: None,
        };
    }

    let mut cmd = Command::new(resolve_agy_binary());
    cmd.arg("usage");
    if let Some(home) = user_home_dir() {
        cmd.env("HOME", home);
    }
    if let Some(p) = proxy_url.filter(|s| !s.is_empty()) {
        cmd.env("HTTP_PROXY", p)
            .env("HTTPS_PROXY", p)
            .env("ALL_PROXY", p)
            .env("http_proxy", p)
            .env("https_proxy", p)
            .env("all_proxy", p)
            .env("NO_PROXY", "127.0.0.1,localhost");
    }
    hide_cmd(&mut cmd);

    match cmd.output() {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let windows = parse_agy_usage_output(&stdout);
            let primary_pct = windows
                .iter()
                .find(|w| w.label == "Gemini 5-hour")
                .or_else(|| windows.first())
                .map(|w| w.remaining_pct);
            let low_alert = windows.iter().any(|w| w.low);
            ProviderQuota {
                id: "antigravity".into(),
                name: "Antigravity".into(),
                plan: if conv_count > 0 {
                    format!("agy usage · {conv_count} 会话")
                } else {
                    "agy usage 自动查询".into()
                },
                source: "agy-cli".into(),
                available: !windows.is_empty(),
                primary_pct,
                low_alert,
                today_tokens: 0,
                total_tokens: 0,
                windows,
                error: None,
            }
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            ProviderQuota {
                id: "antigravity".into(),
                name: "Antigravity".into(),
                plan: "agy usage 异常".into(),
                source: "agy-cli".into(),
                available: false,
                primary_pct: None,
                low_alert: false,
                today_tokens: 0,
                total_tokens: 0,
                windows: Vec::new(),
                error: if err.is_empty() { None } else { Some(err) },
            }
        }
        Err(_) => ProviderQuota {
            id: "antigravity".into(),
            name: "Antigravity".into(),
            plan: "未检测到 agy CLI".into(),
            source: "agy-cli".into(),
            available: false,
            primary_pct: None,
            low_alert: false,
            today_tokens: 0,
            total_tokens: 0,
            windows: Vec::new(),
            error: Some("未安装 agy CLI".into()),
        },
    }
}

// ---------------- Collector 3: Volcengine (Ark Agent/Coding Plan) ----------------

fn epoch_any_to_rfc3339(v: Option<&Value>) -> Option<String> {
    let val = v?;
    if let Some(s) = val.as_str() {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return None;
        }
        if let Ok(n) = trimmed.parse::<i64>() {
            let secs = if n > 20_000_000_000 { n / 1000 } else { n };
            return epoch_to_rfc3339(secs);
        }
        return Some(trimmed.to_owned());
    }
    let raw = val.as_i64().or_else(|| val.as_f64().map(|f| f as i64))?;
    if raw <= 0 {
        return None;
    }
    let secs = if raw > 20_000_000_000 { raw / 1000 } else { raw };
    epoch_to_rfc3339(secs)
}

fn volcengine_env_first(names: &[&str]) -> String {
    for name in names {
        if let Ok(val) = std::env::var(name) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
    }
    String::new()
}

fn resolve_arkcli_binary() -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path_os) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_os));
    }
    #[cfg(windows)]
    {
        for (env_key, rel) in [
            ("APPDATA", "npm"),
            ("LOCALAPPDATA", "npm"),
            ("LOCALAPPDATA", "pnpm"),
            ("USERPROFILE", ".npm-global"),
        ] {
            if let Some(base) = std::env::var_os(env_key) {
                dirs.push(PathBuf::from(base).join(rel));
            }
        }
    }
    #[cfg(not(windows))]
    {
        for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"] {
            dirs.push(PathBuf::from(d));
        }
        if let Some(home) = user_home_dir() {
            dirs.push(home.join(".npm-global").join("bin"));
            dirs.push(home.join(".bun").join("bin"));
            dirs.push(home.join(".local").join("bin"));
        }
    }

    let suffixes: &[&str] = if cfg!(windows) {
        &["", ".exe", ".cmd"]
    } else {
        &[""]
    };
    let target_os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let target_arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    };
    let native_name = format!(
        "arkcli-{target_os}-{target_arch}{}",
        if cfg!(windows) { ".exe" } else { "" }
    );

    let mut fallback: Option<PathBuf> = None;
    for dir in dirs {
        // Prefer native binary under node_modules/@volcengine/ark-cli/bin
        let native_in_dir = dir
            .join("node_modules")
            .join("@volcengine")
            .join("ark-cli")
            .join("bin")
            .join(&native_name);
        if native_in_dir.is_file() {
            return Some(native_in_dir);
        }
        for suffix in suffixes {
            let candidate = dir.join(format!("arkcli{suffix}"));
            if !candidate.is_file() {
                continue;
            }
            if let Ok(real) = fs::canonicalize(&candidate) {
                if let Some(root) = real.parent().and_then(Path::parent) {
                    if root.file_name().and_then(|n| n.to_str()) == Some("ark-cli") {
                        let native_bin = root.join("bin").join(&native_name);
                        if native_bin.is_file() {
                            return Some(native_bin);
                        }
                    }
                }
                let is_shim = real
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
                    .unwrap_or(false);
                if !is_shim {
                    return Some(real);
                }
            }
            if fallback.is_none() {
                fallback = Some(candidate);
            }
        }
    }
    fallback
}

pub fn parse_arkcli_plan_json(raw: &str) -> Result<(String, Vec<QuotaWindow>), String> {
    let v: Value = serde_json::from_str(raw).map_err(|_| "arkcli 输出格式无效")?;
    if v.pointer("/viewer/auth_method").and_then(Value::as_str) == Some("none") {
        return Err("arkcli 未登录".into());
    }
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| "arkcli 缺少 items".to_owned())?;

    let mut plans = Vec::new();
    let mut windows = Vec::new();

    for (product, fallback_name) in [("agent-plan", "Agent Plan"), ("coding-plan", "Coding Plan")] {
        let Some(item) = items
            .iter()
            .find(|e| e.get("product").and_then(Value::as_str) == Some(product))
        else {
            continue;
        };
        if item.get("error").is_some_and(|e| !e.is_null()) {
            continue;
        }
        if item.get("subscribed").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let Some(periods) = item.get("periods").and_then(Value::as_array) else {
            continue;
        };
        let mut plan_windows = Vec::new();
        for (raw_label, title) in [
            ("5h", "5-hour"),
            ("daily", "Daily"),
            ("weekly", "Weekly"),
            ("monthly", "Monthly"),
        ] {
            let Some(period) = periods.iter().find(|entry| {
                let lbl = entry.get("label").and_then(Value::as_str).unwrap_or("");
                lbl == raw_label || (raw_label == "5h" && lbl == "session")
            }) else {
                continue;
            };
            let resets_at = period
                .get("reset_at")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
            let total = period.get("total").and_then(Value::as_f64);
            let used = period.get("used").and_then(Value::as_f64);
            let pct_field = period.get("percent").and_then(Value::as_f64);

            let rem_pct = if total.is_none() && used.is_none() {
                let Some(used_pct) = pct_field else { continue };
                if !used_pct.is_finite() || used_pct < 0.0 {
                    continue;
                }
                (100.0 - used_pct.clamp(0.0, 100.0)).round().clamp(0.0, 100.0) as u8
            } else {
                let Some(t) = total else { continue };
                if !t.is_finite() || t <= 0.0 {
                    continue;
                }
                let u = match (used, pct_field) {
                    (Some(u), _) if u.is_finite() && u >= 0.0 => u,
                    (None, Some(0.0)) => 0.0,
                    _ => continue,
                };
                let used_pct = (u / t * 100.0).clamp(0.0, 100.0);
                (100.0 - used_pct).round().clamp(0.0, 100.0) as u8
            };
            plan_windows.push(QuotaWindow {
                label: title.to_owned(),
                remaining_pct: rem_pct,
                resets_at,
                low: rem_pct < 15,
            });
        }
        if !plan_windows.is_empty() {
            let tier = item
                .get("tier")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(fallback_name);
            plans.push(tier.to_owned());
            windows.extend(plan_windows);
        }
    }

    if windows.is_empty() {
        return Err("arkcli 未发现有效套餐额度".into());
    }
    Ok((plans.join(" · "), windows))
}

fn collect_volcengine_via_arkcli() -> Option<ProviderQuota> {
    let bin = resolve_arkcli_binary()?;
    let is_cmd = cfg!(windows)
        && bin
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
            .unwrap_or(false);
    let mut cmd = if is_cmd {
        let mut c = Command::new("cmd.exe");
        c.args(["/C", &bin.to_string_lossy(), "usage", "plan", "--format", "json"]);
        c
    } else {
        let mut c = Command::new(&bin);
        c.args(["usage", "plan", "--format", "json"]);
        c
    };
    hide_cmd(&mut cmd);

    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let (plan, windows) = parse_arkcli_plan_json(&stdout).ok()?;
    let primary_pct = windows.first().map(|w| w.remaining_pct);
    let low_alert = windows.iter().any(|w| w.low);
    Some(ProviderQuota {
        id: "volcengine".into(),
        name: "火山引擎 Volcengine".into(),
        plan: format!("{plan} · arkcli"),
        source: "arkcli".into(),
        available: true,
        primary_pct,
        low_alert,
        today_tokens: 0,
        total_tokens: 0,
        windows,
        error: None,
    })
}

pub fn parse_volcengine_afp_usage_json(raw: &str) -> Result<(String, Vec<QuotaWindow>), String> {
    let v: Value = serde_json::from_str(raw).map_err(|_| "火山接口返回格式无效")?;
    if let Some(err_msg) = v
        .pointer("/ResponseMetadata/Error/Message")
        .and_then(Value::as_str)
    {
        return Err(err_msg.to_owned());
    }
    let result = v.get("Result").or_else(|| v.get("result")).unwrap_or(&v);
    let plan = result
        .get("PlanType")
        .or_else(|| result.get("planType"))
        .or_else(|| result.get("PlanName"))
        .or_else(|| result.get("planName"))
        .or_else(|| result.get("ProductName"))
        .or_else(|| result.get("productName"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Agent Plan")
        .to_owned();

    let mut windows = Vec::new();
    for (field, lower_field, label) in [
        ("AFPFiveHour", "afpfivehour", "5-hour"),
        ("AFPDaily", "afpdaily", "Daily"),
        ("AFPWeekly", "afpweekly", "Weekly"),
        ("AFPMonthly", "afpmonthly", "Monthly"),
    ] {
        let Some(w) = result.get(field).or_else(|| result.get(lower_field)) else {
            continue;
        };
        let Some(quota) = w.get("Quota").or_else(|| w.get("quota")).and_then(Value::as_f64) else {
            continue;
        };
        if !quota.is_finite() || quota <= 0.0 {
            continue;
        }
        let Some(used) = w.get("Used").or_else(|| w.get("used")).and_then(Value::as_f64) else {
            continue;
        };
        if !used.is_finite() {
            continue;
        }
        let rem_pct = (((quota - used) / quota) * 100.0).round().clamp(0.0, 100.0) as u8;
        let resets_at = epoch_any_to_rfc3339(
            w.get("ResetTime")
                .or_else(|| w.get("resetTime"))
                .or_else(|| w.get("resetTimestamp")),
        );
        windows.push(QuotaWindow {
            label: label.to_owned(),
            remaining_pct: rem_pct,
            resets_at,
            low: rem_pct < 15,
        });
    }
    Ok((plan, windows))
}

pub fn parse_volcengine_coding_plan_json(raw: &str) -> Result<(String, Vec<QuotaWindow>), String> {
    let v: Value = serde_json::from_str(raw).map_err(|_| "火山接口返回格式无效")?;
    if let Some(err_msg) = v
        .pointer("/ResponseMetadata/Error/Message")
        .and_then(Value::as_str)
    {
        return Err(err_msg.to_owned());
    }
    let result = v.get("Result").or_else(|| v.get("result")).unwrap_or(&v);
    let plan = result
        .get("PlanName")
        .or_else(|| result.get("planName"))
        .or_else(|| result.get("PlanTier"))
        .or_else(|| result.get("planTier"))
        .or_else(|| result.get("ProductName"))
        .or_else(|| result.get("productName"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Coding Plan")
        .to_owned();

    let mut windows = Vec::new();
    let arr = result
        .get("QuotaUsage")
        .or_else(|| result.get("quotaUsage"))
        .and_then(Value::as_array);
    if let Some(items) = arr {
        for item in items {
            let level = item
                .get("Level")
                .or_else(|| item.get("level"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_lowercase();
            let label = match level.as_str() {
                "session" | "5-hour" | "five_hour" | "5h" => "5-hour",
                "weekly" | "week" => "Weekly",
                "monthly" | "month" => "Monthly",
                _ => continue,
            };
            let Some(used_pct) = item
                .get("Percent")
                .or_else(|| item.get("percent"))
                .and_then(Value::as_f64)
            else {
                continue;
            };
            if !used_pct.is_finite() {
                continue;
            }
            let rem_pct = (100.0 - used_pct.clamp(0.0, 100.0)).round().clamp(0.0, 100.0) as u8;
            let resets_at = epoch_any_to_rfc3339(
                item.get("ResetTimestamp")
                    .or_else(|| item.get("resetTimestamp"))
                    .or_else(|| item.get("reset_time")),
            );
            windows.push(QuotaWindow {
                label: label.to_owned(),
                remaining_pct: rem_pct,
                resets_at,
                low: rem_pct < 15,
            });
        }
    }
    Ok((plan, windows))
}

fn call_volcengine_openapi(ak: &str, sk: &str, action: &str) -> Result<String, String> {
    let now = Utc::now();
    let x_date = now.format("%Y%m%dT%H%M%SZ").to_string();
    let short_date = now.format("%Y%m%d").to_string();
    let host = "open.volcengineapi.com";
    let service = "ark";
    let region = "cn-beijing";
    let query = format!("Action={action}&Version=2024-01-01");
    let body = "";
    let payload_hash = sha256_hex(body.as_bytes());
    let content_type = "application/x-www-form-urlencoded; charset=utf-8";

    let canonical_headers = format!(
        "content-type:{content_type}\nhost:{host}\nx-content-sha256:{payload_hash}\nx-date:{x_date}\n"
    );
    let signed_headers = "content-type;host;x-content-sha256;x-date";
    let canonical_request = format!(
        "POST\n/\n{query}\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );
    let scope = format!("{short_date}/{region}/{service}/request");
    let string_to_sign = format!(
        "HMAC-SHA256\n{x_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(sk.as_bytes(), short_date.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    let k_signing = hmac_sha256(&k_service, b"request");
    let signature = to_hex(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));
    let auth_header = format!(
        "HMAC-SHA256 Credential={ak}/{scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let url = format!("https://{host}/?{query}");
    let mut cmd = Command::new(curl_bin);
    cmd.args([
        "--noproxy",
        "*",
        "-sS",
        "--max-time",
        "8",
        "-X",
        "POST",
        "-H",
        "Accept: application/json",
        "-H",
        &format!("Content-Type: {content_type}"),
        "-H",
        &format!("X-Date: {x_date}"),
        "-H",
        &format!("X-Content-Sha256: {payload_hash}"),
        "-H",
        &format!("Authorization: {auth_header}"),
        "-d",
        body,
        &url,
    ]);
    hide_cmd(&mut cmd);

    let out = cmd.output().map_err(|_| "curl unavailable".to_owned())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            "Request failed".into()
        } else {
            err
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn collect_volcengine(ak: &str, sk: &str) -> ProviderQuota {
    let mut ak = ak.trim().to_owned();
    let mut sk = sk.trim().to_owned();
    if ak.is_empty() {
        ak = volcengine_env_first(&[
            "VOLCENGINE_ACCESS_KEY_ID",
            "VOLCENGINE_ACCESS_KEY",
            "VOLC_ACCESSKEY",
            "VOLC_ACCESS_KEY_ID",
            "DOUBAO_ACCESS_KEY_ID",
        ]);
    }
    if sk.is_empty() {
        sk = volcengine_env_first(&[
            "VOLCENGINE_SECRET_ACCESS_KEY",
            "VOLCENGINE_SECRET_KEY",
            "VOLCENGINE_ACCESS_KEY_SECRET",
            "VOLC_SECRETKEY",
            "VOLC_SECRET_ACCESS_KEY",
            "DOUBAO_SECRET_ACCESS_KEY",
        ]);
    }

    if ak.is_empty() || sk.is_empty() {
        if let Some(cli_quota) = collect_volcengine_via_arkcli() {
            return cli_quota;
        }
        return ProviderQuota {
            id: "volcengine".into(),
            name: "火山引擎 Volcengine".into(),
            plan: "未配置（支持 arkcli 或 AK/SK）".into(),
            source: "volcengine-api".into(),
            available: false,
            primary_pct: None,
            low_alert: false,
            today_tokens: 0,
            total_tokens: 0,
            windows: Vec::new(),
            error: None,
        };
    }

    let mut plan_names = Vec::new();
    let mut all_windows = Vec::new();
    let mut last_err: Option<String> = None;

    match call_volcengine_openapi(&ak, &sk, "GetAFPUsage")
        .and_then(|raw| parse_volcengine_afp_usage_json(&raw))
    {
        Ok((plan, windows)) if !windows.is_empty() => {
            plan_names.push(plan);
            all_windows.extend(windows);
        }
        Ok(_) => {}
        Err(e) => last_err = Some(e),
    }

    if all_windows.is_empty() {
        match call_volcengine_openapi(&ak, &sk, "GetCodingPlanUsage")
            .and_then(|raw| parse_volcengine_coding_plan_json(&raw))
        {
            Ok((plan, windows)) if !windows.is_empty() => {
                plan_names.push(plan);
                all_windows.extend(windows);
                last_err = None;
            }
            Ok(_) => {}
            Err(e) => {
                if last_err.is_none() {
                    last_err = Some(e);
                }
            }
        }
    }

    if !all_windows.is_empty() {
        let primary_pct = all_windows.first().map(|w| w.remaining_pct);
        let low_alert = all_windows.iter().any(|w| w.low);
        return ProviderQuota {
            id: "volcengine".into(),
            name: "火山引擎 Volcengine".into(),
            plan: plan_names.join(" · "),
            source: "volcengine-api".into(),
            available: true,
            primary_pct,
            low_alert,
            today_tokens: 0,
            total_tokens: 0,
            windows: all_windows,
            error: None,
        };
    }

    ProviderQuota {
        id: "volcengine".into(),
        name: "火山引擎 Volcengine".into(),
        plan: "接口鉴权/响应异常".into(),
        source: "volcengine-api".into(),
        available: false,
        primary_pct: None,
        low_alert: false,
        today_tokens: 0,
        total_tokens: 0,
        windows: Vec::new(),
        error: last_err,
    }
}

// ---------------- Public Aggregator ----------------

pub fn collect_snapshot(
    range: &str,
    volcengine_ak: &str,
    volcengine_sk: &str,
    agy_proxy_url: Option<&str>,
    allow_agy_remote: bool,
) -> AiQuotaSnapshot {
    let (codex_prov, codex_stats) = collect_codex(range);
    let ag_prov = collect_antigravity(agy_proxy_url, allow_agy_remote);
    let ve_prov = collect_volcengine(volcengine_ak, volcengine_sk);

    let total_tokens = codex_stats.total_tokens;
    let input_tokens = codex_stats.input_tokens;
    let cached_tokens = codex_stats.cached_tokens;
    let output_tokens = codex_stats.output_tokens;
    let cache_hit_pct = if input_tokens > 0 {
        ((cached_tokens as f64 / input_tokens as f64) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8
    } else {
        0
    };

    // Build 7-day trend points (oldest -> today)
    let mut trend_7d = Vec::with_capacity(7);
    let now_local = Local::now();
    for offset in (0..7).rev() {
        let dt = now_local - chrono::Duration::days(offset);
        let key = format!("{:04}-{:02}-{:02}", dt.year(), dt.month(), dt.day());
        let label = if offset == 0 {
            "今日".into()
        } else {
            format!("{}/{}", dt.month(), dt.day())
        };
        let cx = *codex_stats.by_day.get(&key).unwrap_or(&0);
        trend_7d.push(DailyTrendPoint {
            day: label,
            codex: cx,
            antigravity: 0,
            volcengine: 0,
        });
    }

    let active_minutes = (codex_stats.messages / 2).max(if codex_stats.active_sessions > 0 { 1 } else { 0 });
    let tpm = if active_minutes > 0 {
        codex_stats.today_tokens / active_minutes.max(1)
    } else {
        0
    };

    AiQuotaSnapshot {
        updated_at: Utc::now().timestamp(),
        total_tokens,
        input_tokens,
        cached_tokens,
        output_tokens,
        cache_hit_pct,
        messages: codex_stats.messages,
        active_minutes,
        tpm,
        trend_7d,
        providers: vec![codex_prov, ve_prov, ag_prov],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_agy_usage_tsv_lines_cleanly() {
        let sample = "\
Gemini Models\tWeekly Limit Remaining\t67%\t2027-01-05T01:25:13Z
Gemini Models\tFive Hour Limit Remaining\t67%\t2026-12-30T06:22:56Z
Claude and GPT models\tWeekly Limit Remaining\t100%\t
Claude and GPT models\tFive Hour Limit Remaining\t100%\t
";
        let windows = parse_agy_usage_output(sample);
        assert_eq!(windows.len(), 4);
        assert_eq!(windows[0].label, "Gemini 5-hour");
        assert_eq!(windows[0].remaining_pct, 67);
        assert_eq!(windows[0].resets_at.as_deref(), Some("2026-12-30T06:22:56Z"));
        assert_eq!(windows[1].label, "Gemini Weekly");
        assert_eq!(windows[2].label, "Claude/GPT 5-hour");
        assert_eq!(windows[2].remaining_pct, 100);
        assert!(windows[2].resets_at.is_none());
    }

    #[test]
    fn parses_codex_token_count_and_rate_limits() {
        let rl = serde_json::json!({
            "primary": { "used_percent": 16.0, "resets_at": 1798620000 },
            "secondary": { "used_percent": 90.0, "resets_at": 1799000000 }
        });
        let windows = parse_rate_limits_value(&rl);
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].label, "5-hour Window");
        assert_eq!(windows[0].remaining_pct, 84);
        assert!(!windows[0].low);
        assert_eq!(windows[1].label, "Weekly Window");
        assert_eq!(windows[1].remaining_pct, 10);
        assert!(windows[1].low);
    }

    #[test]
    fn hmac_sha256_matches_rfc4231_test_vector() {
        // RFC 4231 Test Case 2: Key = "Jefe", Data = "what do ya want for nothing?"
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            to_hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn parses_volcengine_afp_usage_response() {
        let raw = r#"{
            "Result": {
                "PlanType": "Agent Plan Small",
                "AFPFiveHour": { "Quota": 1000, "Used": 20, "ResetTime": 1798620000 },
                "AFPDaily": { "Quota": 2000, "Used": 0, "ResetTime": 1798650000 },
                "AFPWeekly": { "Quota": 8000, "Used": 2000, "ResetTime": 1798900000 },
                "AFPMonthly": { "Quota": 20000, "Used": 18200, "ResetTime": 1799900000 }
            }
        }"#;
        let (plan, windows) = parse_volcengine_afp_usage_json(raw).unwrap();
        assert_eq!(plan, "Agent Plan Small");
        assert_eq!(windows.len(), 4);
        assert_eq!(windows[0].label, "5-hour");
        assert_eq!(windows[0].remaining_pct, 98);
        assert!(!windows[0].low);
        assert_eq!(windows[1].label, "Daily");
        assert_eq!(windows[1].remaining_pct, 100);
        assert_eq!(windows[2].label, "Weekly");
        assert_eq!(windows[2].remaining_pct, 75);
        assert_eq!(windows[3].label, "Monthly");
        assert_eq!(windows[3].remaining_pct, 9);
        assert!(windows[3].low);
    }

    #[test]
    fn parses_volcengine_coding_plan_response() {
        let raw = r#"{
            "Result": {
                "PlanName": "Coding Plan Pro",
                "QuotaUsage": [
                    { "Level": "session", "Percent": 12.4, "ResetTimestamp": 1798620000 },
                    { "Level": "weekly", "Percent": 88.0, "ResetTimestamp": 1798900000 },
                    { "Level": "monthly", "Percent": 40.0, "ResetTimestamp": 1799900000 }
                ]
            }
        }"#;
        let (plan, windows) = parse_volcengine_coding_plan_json(raw).unwrap();
        assert_eq!(plan, "Coding Plan Pro");
        assert_eq!(windows.len(), 3);
        assert_eq!(windows[0].label, "5-hour");
        assert_eq!(windows[0].remaining_pct, 88);
        assert_eq!(windows[1].label, "Weekly");
        assert_eq!(windows[1].remaining_pct, 12);
        assert!(windows[1].low);
        assert_eq!(windows[2].label, "Monthly");
        assert_eq!(windows[2].remaining_pct, 60);
    }

    #[test]
    fn parses_arkcli_plan_json_response() {
        let raw = r#"{
            "viewer": { "auth_method": "sso", "account_id": "2100000001" },
            "items": [
                {
                    "product": "agent-plan",
                    "subscribed": true,
                    "tier": "Agent Plan Small",
                    "periods": [
                        { "label": "5h", "total": 1000, "used": 250, "reset_at": "2026-12-30T12:00:00Z" },
                        { "label": "daily", "percent": 0, "total": 5000, "reset_at": "2026-12-31T00:00:00Z" }
                    ]
                },
                {
                    "product": "coding-plan",
                    "subscribed": true,
                    "tier": "Coding Plan Lite",
                    "periods": [
                        { "label": "weekly", "percent": 35.0, "reset_at": "2027-01-05T00:00:00Z" }
                    ]
                }
            ]
        }"#;
        let (plan, windows) = parse_arkcli_plan_json(raw).unwrap();
        assert_eq!(plan, "Agent Plan Small · Coding Plan Lite");
        assert_eq!(windows.len(), 3);
        assert_eq!(windows[0].label, "5-hour");
        assert_eq!(windows[0].remaining_pct, 75);
        assert_eq!(windows[1].label, "Daily");
        assert_eq!(windows[1].remaining_pct, 100);
        assert_eq!(windows[2].label, "Weekly");
        assert_eq!(windows[2].remaining_pct, 65);
    }
}
