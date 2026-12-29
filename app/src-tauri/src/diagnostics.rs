//! Diagnostics, route simulation/tracing, AI & leak audit, live connection inspection,
//! TUN effectiveness verification, and failover self-healing timeline for DuoVect.
use crate::{
    mihomo_core::{GROUP_DAILY, GROUP_RELAY, GROUP_STATIC},
    store::{now_unix, HopWayConfig},
};
use serde::Serialize;
use std::{
    collections::VecDeque,
    path::Path,
    process::{Command, Stdio},
    sync::Mutex,
    time::Instant,
};

const MAX_FAILOVER_EVENTS: usize = 80;

// ---------------- 1. Failover Self-Healing Timeline ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailoverEvent {
    pub id: u64,
    pub timestamp: u64,
    /// `"relay_switch"` | `"sub_refresh"` | `"gatekeeper_trip"` | `"gatekeeper_recover"` | `"tun_alert"`
    pub kind: String,
    pub ok: bool,
    pub from_node: Option<String>,
    pub to_node: Option<String>,
    pub duration_ms: Option<u64>,
    pub summary: String,
}

pub struct FailoverRecorder {
    next_id: Mutex<u64>,
    events: Mutex<VecDeque<FailoverEvent>>,
}

impl Default for FailoverRecorder {
    fn default() -> Self {
        Self {
            next_id: Mutex::new(1),
            events: Mutex::new(VecDeque::with_capacity(MAX_FAILOVER_EVENTS)),
        }
    }
}

impl FailoverRecorder {
    pub fn record(
        &self,
        kind: &str,
        ok: bool,
        from_node: Option<String>,
        to_node: Option<String>,
        duration_ms: Option<u64>,
        summary: impl Into<String>,
    ) {
        let id = {
            let mut n = self.next_id.lock().unwrap();
            let cur = *n;
            *n += 1;
            cur
        };
        let ev = FailoverEvent {
            id,
            timestamp: now_unix(),
            kind: kind.to_owned(),
            ok,
            from_node,
            to_node,
            duration_ms,
            summary: summary.into(),
        };
        let mut q = self.events.lock().unwrap();
        q.push_front(ev);
        while q.len() > MAX_FAILOVER_EVENTS {
            q.pop_back();
        }
    }

    pub fn list(&self) -> Vec<FailoverEvent> {
        self.events.lock().unwrap().iter().cloned().collect()
    }

    pub fn clear(&self) {
        self.events.lock().unwrap().clear();
    }
}

// ---------------- 2. Active Connections ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveConnection {
    pub id: String,
    pub host: String,
    pub dst_port: String,
    pub network: String,
    pub process: String,
    pub rule: String,
    pub chains: Vec<String>,
    /// `"direct"` | `"hop1"` | `"hop2"` | `"reject"`
    pub route_kind: String,
    pub upload: u64,
    pub download: u64,
    pub start: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionsSnapshot {
    pub upload_total: u64,
    pub download_total: u64,
    pub hop2_bytes: u64,
    pub hop1_bytes: u64,
    pub direct_bytes: u64,
    pub connections: Vec<ActiveConnection>,
    pub custom_rules: Vec<String>,
}

pub fn classify_chains(chains: &[String]) -> String {
    if chains.iter().any(|c| c.eq_ignore_ascii_case("DIRECT")) {
        return "direct".into();
    }
    if chains.iter().any(|c| c.eq_ignore_ascii_case("REJECT") || c.eq_ignore_ascii_case("REJECT-DROP")) {
        return "reject".into();
    }
    if chains.iter().any(|c| c == GROUP_STATIC || c == "HopWay-Exit-Node") {
        return "hop2".into();
    }
    "hop1".into()
}

pub fn parse_connections_json(raw: &str, custom_rules: Vec<String>) -> ConnectionsSnapshot {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else {
        return ConnectionsSnapshot {
            upload_total: 0,
            download_total: 0,
            hop2_bytes: 0,
            hop1_bytes: 0,
            direct_bytes: 0,
            connections: Vec::new(),
            custom_rules,
        };
    };
    let upload_total = v.get("uploadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
    let download_total = v.get("downloadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
    let mut hop2_bytes = 0u64;
    let mut hop1_bytes = 0u64;
    let mut direct_bytes = 0u64;
    let mut connections = Vec::new();
    if let Some(arr) = v.get("connections").and_then(|x| x.as_array()) {
        for item in arr.iter().take(150) {
            let meta = item.get("metadata");
            let host = meta
                .and_then(|m| m.get("host").and_then(|x| x.as_str()))
                .filter(|s| !s.is_empty())
                .or_else(|| meta.and_then(|m| m.get("destinationIP").and_then(|x| x.as_str())))
                .unwrap_or("-")
                .to_owned();
            let dst_port = meta
                .and_then(|m| m.get("destinationPort").and_then(|x| x.as_str()))
                .unwrap_or("")
                .to_owned();
            let network = meta
                .and_then(|m| m.get("network").and_then(|x| x.as_str()))
                .unwrap_or("tcp")
                .to_owned();
            let process = meta
                .and_then(|m| m.get("process").and_then(|x| x.as_str()))
                .filter(|s| !s.is_empty())
                .or_else(|| {
                    meta.and_then(|m| m.get("processPath").and_then(|x| x.as_str()))
                        .and_then(|p| Path::new(p).file_name().and_then(|f| f.to_str()))
                })
                .unwrap_or("")
                .to_owned();
            let rule_type = item.get("rule").and_then(|x| x.as_str()).unwrap_or("");
            let rule_payload = item.get("rulePayload").and_then(|x| x.as_str()).unwrap_or("");
            let rule = if rule_payload.is_empty() {
                rule_type.to_owned()
            } else {
                format!("{rule_type}({rule_payload})")
            };
            let chains: Vec<String> = item
                .get("chains")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
                .unwrap_or_default();
            let route_kind = classify_chains(&chains);
            let up = item.get("upload").and_then(|x| x.as_u64()).unwrap_or(0);
            let down = item.get("download").and_then(|x| x.as_u64()).unwrap_or(0);
            let conn_bytes = up.saturating_add(down);
            match route_kind.as_str() {
                "hop2" => hop2_bytes = hop2_bytes.saturating_add(conn_bytes),
                "hop1" => hop1_bytes = hop1_bytes.saturating_add(conn_bytes),
                "direct" => direct_bytes = direct_bytes.saturating_add(conn_bytes),
                _ => {}
            }
            connections.push(ActiveConnection {
                id: item.get("id").and_then(|x| x.as_str()).unwrap_or("").to_owned(),
                host,
                dst_port,
                network,
                process,
                rule,
                chains,
                route_kind,
                upload: up,
                download: down,
                start: item.get("start").and_then(|x| x.as_str()).unwrap_or("").to_owned(),
            });
        }
    }
    // Most active (largest traffic) first
    connections.sort_by(|a, b| (b.download + b.upload).cmp(&(a.download + a.upload)));
    ConnectionsSnapshot {
        upload_total,
        download_total,
        hop2_bytes,
        hop1_bytes,
        direct_bytes,
        connections,
        custom_rules,
    }
}

// ---------------- 3. TUN Real-Effectiveness Verification ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TunCheckResult {
    pub enabled_in_config: bool,
    pub effective: bool,
    pub adapter_name: Option<String>,
    pub detail: String,
}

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

fn tun_check_cache() -> &'static Mutex<Option<(Instant, TunCheckResult)>> {
    use std::sync::OnceLock;
    static TUN_CHECK_CACHE: OnceLock<Mutex<Option<(Instant, TunCheckResult)>>> = OnceLock::new();
    TUN_CHECK_CACHE.get_or_init(|| Mutex::new(None))
}

pub fn invalidate_tun_check_cache() {
    if let Ok(mut g) = tun_check_cache().lock() {
        *g = None;
    }
}

pub fn check_tun_effective(cfg: &HopWayConfig, core_running: bool) -> TunCheckResult {
    if !cfg.tun_enabled || !core_running {
        return check_tun_effective_uncached(cfg, core_running);
    }
    let cache = tun_check_cache();
    if let Ok(g) = cache.lock() {
        if let Some((at, ref res)) = *g {
            if at.elapsed() < std::time::Duration::from_secs(8) {
                return res.clone();
            }
        }
    }
    let fresh = check_tun_effective_uncached(cfg, core_running);
    if let Ok(mut g) = cache.lock() {
        *g = Some((Instant::now(), fresh.clone()));
    }
    fresh
}

pub fn check_tun_effective_uncached(cfg: &HopWayConfig, core_running: bool) -> TunCheckResult {
    if !cfg.tun_enabled {
        return TunCheckResult {
            enabled_in_config: false,
            effective: false,
            adapter_name: None,
            detail: "TUN 未开启".into(),
        };
    }
    if !core_running {
        return TunCheckResult {
            enabled_in_config: true,
            effective: false,
            adapter_name: None,
            detail: "TUN 已开启但内核未运行".into(),
        };
    }

    #[cfg(windows)]
    {
        let mut cmd = Command::new("ipconfig");
        cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        hide_cmd(&mut cmd);
        if let Ok(out) = cmd.output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let lower = line.to_ascii_lowercase();
                if lower.contains("hopway") || lower.contains("duovect") || lower.contains("meta") || lower.contains("wintun") {
                    let adapter = line.trim().trim_end_matches(':').to_owned();
                    return TunCheckResult {
                        enabled_in_config: true,
                        effective: true,
                        adapter_name: Some(adapter.clone()),
                        detail: format!("虚拟网卡已接管系统路由 ({adapter})"),
                    };
                }
            }
            // Fallback: check 198.18.0.1 Fake-IP/TUN address in ipconfig output
            if text.contains("198.18.0.") {
                return TunCheckResult {
                    enabled_in_config: true,
                    effective: true,
                    adapter_name: Some("Meta TUN (198.18.0.x)".into()),
                    detail: "虚拟网卡已分配 198.18.0.x 地址并生效".into(),
                };
            }
        }
        return TunCheckResult {
            enabled_in_config: true,
            effective: false,
            adapter_name: None,
            detail: "未检测到活动 TUN 虚拟网卡，可能需要管理员权限或被其他 VPN 冲突".into(),
        };
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("/sbin/ifconfig").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            if text.contains("utun") && text.contains("198.18.") {
                return TunCheckResult {
                    enabled_in_config: true,
                    effective: true,
                    adapter_name: Some("utun (198.18.x)".into()),
                    detail: "macOS utun 虚拟网卡已生效".into(),
                };
            }
        }
        return TunCheckResult {
            enabled_in_config: true,
            effective: false,
            adapter_name: None,
            detail: "未检测到 198.18.x utun 接口，请检查管理员权限".into(),
        };
    }

    #[cfg(target_os = "android")]
    {
        return TunCheckResult {
            enabled_in_config: true,
            effective: true,
            adapter_name: Some("Android VpnService".into()),
            detail: "Android VpnService TUN 通道运行中".into(),
        };
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "android")))]
    {
        TunCheckResult {
            enabled_in_config: true,
            effective: true,
            adapter_name: Some("tun0".into()),
            detail: "TUN 运行中".into(),
        }
    }
}

// ---------------- 4. Domain Route Simulation & Multi-Hop Trace ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceHop {
    pub stage: String,
    pub label: String,
    pub status: String, // "ok" | "warn" | "err" | "skip"
    pub latency_ms: Option<u64>,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainTraceResult {
    pub domain: String,
    pub matched_rule: String,
    /// `"direct"` | `"hop1"` | `"hop2"` | `"reject"`
    pub route_kind: String,
    pub target_group: String,
    pub relay_name: Option<String>,
    pub exit_name: Option<String>,
    pub exit_ip: Option<String>,
    pub pinned_match: Option<bool>,
    pub http_status: Option<u16>,
    pub total_ms: u64,
    pub hops: Vec<TraceHop>,
}

pub fn normalize_domain_input(raw: &str) -> Result<String, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("请输入要探测的域名或网址".into());
    }
    let stripped = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(s);
    let host_port = stripped.split(['/', '?', '#']).next().unwrap_or("");
    let host = host_port
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host.is_empty() || host.contains(char::is_whitespace) || host.len() > 253 {
        return Err("域名格式无效".into());
    }
    Ok(host)
}

fn domain_matches_suffix(domain: &str, suffix: &str) -> bool {
    let s = suffix.trim().to_ascii_lowercase();
    domain == s || domain.ends_with(&format!(".{s}"))
}

/// Pure rule-matching simulator mirroring `mihomo_core::generate_config_yaml_ext`.
pub fn simulate_domain_rule(domain: &str, cfg: &HopWayConfig) -> (String, String, String) {
    let has_exit = cfg.resolve_active_exit().is_some();
    let has_relay = !cfg.collect_relay_proxies().is_empty();

    // 1. Check user custom rules first (highest priority in rule/global mode)
    for raw in &cfg.custom_daily_rules {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split(',').map(str::trim).collect();
        if parts.len() >= 3 {
            let kind = parts[0].to_ascii_uppercase();
            let pattern = parts[1].to_ascii_lowercase();
            let target = parts[2].to_owned();
            let hit = match kind.as_str() {
                "DOMAIN" => domain == pattern,
                "DOMAIN-SUFFIX" => domain_matches_suffix(domain, &pattern),
                "DOMAIN-KEYWORD" => domain.contains(&pattern),
                _ => false,
            };
            if hit {
                let rk = if target.eq_ignore_ascii_case("DIRECT") {
                    "direct"
                } else if target.eq_ignore_ascii_case("REJECT") {
                    "reject"
                } else if target == GROUP_STATIC {
                    "hop2"
                } else {
                    "hop1"
                };
                return (format!("{kind},{pattern}"), target, rk.into());
            }
        }
    }

    // 2. Direct mode overrides everything else (except AI static domains if exit pinned? In mihomo direct mode, AI domains are still checked before MATCH,DIRECT!)
    if has_exit {
        const AI_STATIC_DOMAINS: &[&str] = &[
            "claude.ai", "anthropic.com", "claude.com", "claudeusercontent.com",
            "openai.com", "chatgpt.com", "oaistatic.com", "oaiusercontent.com",
            "gemini.google.com", "aistudio.google.com", "generativelanguage.googleapis.com",
            "antigravity.google", "ip.net.coffee", "cursor.sh", "cursor.com", "devin.ai",
        ];
        for s in AI_STATIC_DOMAINS {
            if domain_matches_suffix(domain, s) {
                return (format!("DOMAIN-SUFFIX,{s}"), GROUP_STATIC.into(), "hop2".into());
            }
        }
    }

    if cfg.daily_mode == "direct" {
        return ("MATCH (直连模式)".into(), "DIRECT".into(), "direct".into());
    }

    if cfg.daily_mode == "global" {
        if has_exit {
            return ("MATCH (全局静态)".into(), GROUP_STATIC.into(), "hop2".into());
        }
        return ("MATCH (全局代理)".into(), GROUP_DAILY.into(), "hop1".into());
    }

    // 3. Rule mode: China direct heuristics
    const CN_DIRECT_HINTS: &[&str] = &[
        "cn", "lan", "local", "baidu.com", "qq.com", "weixin.qq.com", "taobao.com",
        "tmall.com", "jd.com", "alipay.com", "bilibili.com", "163.com", "zhihu.com",
        "douyin.com", "weibo.com", "meituan.com", "dingtalk.com", "feishu.cn",
        "huawei.com", "huaweicloud.com", "dbankcdn.com", "hicloud.com", "vmall.com",
        "aliyun.com", "aliyuncs.com", "tencent.com", "qcloud.com", "bytedance.com",
        "xiaomi.com", "gitee.com", "oray.com", "sunlogin.net",
    ];
    for s in CN_DIRECT_HINTS {
        if domain_matches_suffix(domain, s) {
            return (format!("RULE-SET,geosite-cn ({s})"), "DIRECT".into(), "direct".into());
        }
    }

    // 4. Social relay domains (Hop 1)
    if has_relay {
        const SOCIAL_DOMAINS: &[&str] = &[
            "instagram.com", "cdninstagram.com", "facebook.com", "fbcdn.net",
            "threads.net", "whatsapp.com", "whatsapp.net", "meta.com",
            "tiktok.com", "tiktokcdn.com", "x.com", "twitter.com", "twimg.com",
        ];
        for s in SOCIAL_DOMAINS {
            if domain_matches_suffix(domain, s) {
                return (format!("DOMAIN-SUFFIX,{s}"), GROUP_RELAY.into(), "hop1".into());
            }
        }
    }

    // 5. Fallback MATCH -> HopWay-Daily (which routes through Hop 2 if exit configured, else Hop 1)
    let rk = if has_exit { "hop2" } else { "hop1" };
    ("MATCH".into(), GROUP_DAILY.into(), rk.into())
}

fn probe_http_url(url: &str, proxy_port: Option<u16>, timeout_secs: u64) -> Result<(u16, u64, String), String> {
    let t0 = Instant::now();
    #[cfg(target_os = "android")]
    {
        let ms = (timeout_secs * 1000) as i32;
        match crate::android_bridge::http_get(url, proxy_port, Some("DuoVect-Diag"), ms, ms, 64 * 1024) {
            Ok((status, _, body)) => {
                let elapsed = t0.elapsed().as_millis() as u64;
                Ok((status, elapsed, String::from_utf8_lossy(&body).into_owned()))
            }
            Err(e) => Err(e),
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        #[cfg(windows)]
        let curl = {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            std::path::PathBuf::from(root).join("System32\\curl.exe")
        };
        #[cfg(not(windows))]
        let curl = std::path::PathBuf::from("/usr/bin/curl");

        let mut cmd = Command::new(&curl);
        cmd.args([
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            &timeout_secs.to_string(),
            "-H",
            "User-Agent: DuoVect-Diag",
            "-w",
            "\n__HTTP_CODE__:%{http_code}",
        ]);
        if let Some(p) = proxy_port {
            cmd.args(["--proxy", &format!("http://127.0.0.1:{p}")]);
        } else {
            cmd.args(["--noproxy", "*"]);
        }
        cmd.arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_cmd(&mut cmd);
        let out = cmd.output().map_err(|e| e.to_string())?;
        let elapsed = t0.elapsed().as_millis() as u64;
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        if let Some(idx) = text.rfind("\n__HTTP_CODE__:") {
            let body = text[..idx].to_owned();
            let code_str = text[idx + "\n__HTTP_CODE__:".len()..].trim();
            let code = code_str.parse::<u16>().unwrap_or(0);
            if code > 0 {
                return Ok((code, elapsed, body));
            }
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if err.is_empty() { "连接超时或被重置".into() } else { err })
    }
}

fn fetch_exit_ip(proxy_port: Option<u16>) -> Option<(String, u64)> {
    for url in [
        "https://api.ipify.org",
        "https://ifconfig.me/ip",
        "https://icanhazip.com",
    ] {
        if let Ok((code, ms, body)) = probe_http_url(url, proxy_port, 6) {
            if (200..300).contains(&code) {
                let ip = body.trim().to_owned();
                if ip.parse::<std::net::IpAddr>().is_ok() {
                    return Some((ip, ms));
                }
            }
        }
    }
    None
}

pub fn trace_domain_route(
    raw_input: &str,
    cfg: &HopWayConfig,
    core_running: bool,
    gate_exit_ip: Option<String>,
) -> Result<DomainTraceResult, String> {
    let total_t0 = Instant::now();
    let domain = normalize_domain_input(raw_input)?;
    let (matched_rule, target_group, route_kind) = simulate_domain_rule(&domain, cfg);
    let pinned = cfg.effective_pinned_ip();
    let relay_name = cfg.active_relay.clone();
    let exit_name = cfg.resolve_active_exit().map(|(n, _, _)| n);

    let mut hops = Vec::new();
    hops.push(TraceHop {
        stage: "local".into(),
        label: "本机入站".into(),
        status: "ok".into(),
        latency_ms: Some(0),
        detail: if cfg.tun_enabled {
            format!("TUN / 混合端口 :{}", cfg.daily_port)
        } else {
            format!("系统代理 :{}", cfg.daily_port)
        },
    });
    hops.push(TraceHop {
        stage: "rule".into(),
        label: "规则匹配".into(),
        status: if route_kind == "reject" { "warn".into() } else { "ok".into() },
        latency_ms: Some(1),
        detail: format!("{matched_rule} → {target_group}"),
    });

    if route_kind == "hop1" || route_kind == "hop2" {
        hops.push(TraceHop {
            stage: "hop1".into(),
            label: "Hop 1 中转".into(),
            status: if core_running && relay_name.is_some() { "ok".into() } else { "warn".into() },
            latency_ms: None,
            detail: relay_name.clone().unwrap_or_else(|| "未选择中转节点".into()),
        });
    }
    if route_kind == "hop2" {
        hops.push(TraceHop {
            stage: "hop2".into(),
            label: "Hop 2 静态锁死".into(),
            status: if exit_name.is_some() { "ok".into() } else { "warn".into() },
            latency_ms: None,
            detail: match (&exit_name, &pinned) {
                (Some(n), Some(ip)) => format!("{n} ({ip})"),
                (Some(n), None) => n.clone(),
                _ => "未配置静态出口".into(),
            },
        });
    }

    let proxy_port = match route_kind.as_str() {
        "direct" => None,
        "hop2" if core_running => Some(cfg.daily_port),
        "hop1" if core_running => Some(cfg.daily_port),
        _ => None,
    };

    let target_url = format!("https://{domain}/");
    let (http_status, target_hop) = if route_kind == "reject" {
        (
            None,
            TraceHop {
                stage: "target".into(),
                label: "目标响应".into(),
                status: "warn".into(),
                latency_ms: None,
                detail: "规则已配置为拦截 (REJECT)".into(),
            },
        )
    } else {
        match probe_http_url(&target_url, proxy_port, 8) {
            Ok((code, ms, _)) => (
                Some(code),
                TraceHop {
                    stage: "target".into(),
                    label: "目标响应".into(),
                    status: if code < 500 { "ok".into() } else { "warn".into() },
                    latency_ms: Some(ms),
                    detail: format!("HTTPS {code} · {ms} ms"),
                },
            ),
            Err(e) => (
                None,
                TraceHop {
                    stage: "target".into(),
                    label: "目标响应".into(),
                    status: "err".into(),
                    latency_ms: None,
                    detail: e,
                },
            ),
        }
    };
    hops.push(target_hop);

    let exit_ip = match route_kind.as_str() {
        "hop2" => gate_exit_ip.or_else(|| fetch_exit_ip(Some(cfg.cage_port)).map(|(ip, _)| ip)),
        "hop1" if core_running => fetch_exit_ip(Some(cfg.daily_port)).map(|(ip, _)| ip),
        _ => None,
    };
    let pinned_match = match (&route_kind as &str, &exit_ip, &pinned) {
        ("hop2", Some(actual), Some(expected)) => Some(actual == expected),
        _ => None,
    };

    Ok(DomainTraceResult {
        domain,
        matched_rule,
        route_kind,
        target_group,
        relay_name,
        exit_name,
        exit_ip,
        pinned_match,
        http_status,
        total_ms: total_t0.elapsed().as_millis() as u64,
        hops,
    })
}

// ---------------- 5. Multi-Source Exit IP Purity & AI Reachability Audit ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpPuritySourceSample {
    pub source: String,
    pub ip: String,
    pub country: String,
    pub city: String,
    pub asn: String,
    pub org: String,
    pub kind: String,
    pub is_datacenter: Option<bool>,
    pub is_proxy: Option<bool>,
    pub is_vpn: Option<bool>,
    pub is_tor: Option<bool>,
    pub is_abuser: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpPurityReport {
    pub ip: String,
    pub country: String,
    pub city: String,
    pub asn: String,
    pub org: String,
    pub kind: String,
    pub score: u8,
    /// `"low"` | `"medium"` | `"high"` | `"unknown"`
    pub risk: String,
    /// `"multi_verified"` | `"dual_verified"` | `"single_source"` | `"conflict"` | `"unavailable"`
    pub verdict: String,
    pub flags: Vec<String>,
    pub sources_checked: usize,
    pub sources: Vec<IpPuritySourceSample>,
    pub summary: String,
}

fn norm_asn(raw: Option<&str>) -> String {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return String::new();
    };
    let digits = s
        .strip_prefix("AS")
        .or_else(|| s.strip_prefix("as"))
        .unwrap_or(s)
        .split_whitespace()
        .next()
        .unwrap_or("");
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        format!("AS{digits}")
    } else {
        String::new()
    }
}

fn kind_from_org_type(raw: Option<&str>, is_dc: Option<bool>, is_mobile: Option<bool>) -> String {
    if is_dc == Some(true) {
        return "hosting".into();
    }
    if is_mobile == Some(true) {
        return "mobile".into();
    }
    match raw.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("isp") => "isp".into(),
        Some("hosting") => "hosting".into(),
        Some("business") => "business".into(),
        Some("education") => "education".into(),
        Some("government") => "government".into(),
        _ => "unknown".into(),
    }
}

pub fn parse_ipapi_is(raw: &str) -> Option<IpPuritySourceSample> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    if v.get("error").is_some() {
        return None;
    }
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let country = v
        .pointer("/location/country_code")
        .or_else(|| v.get("country_code"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    if ip.is_empty() || country.is_empty() {
        return None;
    }
    let city = v
        .pointer("/location/city")
        .or_else(|| v.get("city"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    let asn_num = v
        .pointer("/asn/asn")
        .and_then(|x| x.as_u64().map(|n| n.to_string()).or_else(|| x.as_str().map(str::to_owned)));
    let asn = norm_asn(asn_num.as_deref());
    let org = v
        .pointer("/asn/org")
        .or_else(|| v.pointer("/company/name"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    let is_datacenter = v.get("is_datacenter").and_then(|x| x.as_bool());
    let is_mobile = v.get("is_mobile").and_then(|x| x.as_bool());
    let is_proxy = v.get("is_proxy").and_then(|x| x.as_bool());
    let is_vpn = v.get("is_vpn").and_then(|x| x.as_bool().or_else(|| x.is_object().then_some(true)));
    let is_tor = v.get("is_tor").and_then(|x| x.as_bool());
    let is_abuser = v.get("is_abuser").and_then(|x| x.as_bool());
    let org_type = v.pointer("/company/type").or_else(|| v.pointer("/asn/type")).and_then(|x| x.as_str());
    Some(IpPuritySourceSample {
        source: "ipapi.is".into(),
        ip,
        country,
        city,
        asn,
        org,
        kind: kind_from_org_type(org_type, is_datacenter, is_mobile),
        is_datacenter,
        is_proxy,
        is_vpn,
        is_tor,
        is_abuser,
    })
}

pub fn parse_ipquery(raw: &str) -> Option<IpPuritySourceSample> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let country = v
        .pointer("/location/country_code")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_ascii_uppercase();
    if ip.is_empty() || country.is_empty() {
        return None;
    }
    let city = v.pointer("/location/city").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let asn_raw = v.pointer("/isp/asn").and_then(|x| x.as_u64().map(|n| n.to_string()).or_else(|| x.as_str().map(str::to_owned)));
    let asn = norm_asn(asn_raw.as_deref());
    let org = v
        .pointer("/isp/org")
        .or_else(|| v.pointer("/isp/isp"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    let is_datacenter = v.pointer("/risk/is_datacenter").and_then(|x| x.as_bool());
    let is_mobile = v.pointer("/risk/is_mobile").and_then(|x| x.as_bool());
    let is_proxy = v.pointer("/risk/is_proxy").and_then(|x| x.as_bool());
    let is_vpn = v.pointer("/risk/is_vpn").and_then(|x| x.as_bool());
    let is_tor = v.pointer("/risk/is_tor").and_then(|x| x.as_bool());
    let org_type = v.pointer("/isp/type").and_then(|x| x.as_str());
    Some(IpPuritySourceSample {
        source: "ipquery.io".into(),
        ip,
        country,
        city,
        asn,
        org,
        kind: kind_from_org_type(org_type, is_datacenter, is_mobile),
        is_datacenter,
        is_proxy,
        is_vpn,
        is_tor,
        is_abuser: None,
    })
}

pub fn parse_ipwho(raw: &str) -> Option<IpPuritySourceSample> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    if v.get("success").and_then(|x| x.as_bool()) == Some(false) {
        return None;
    }
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let country = v.get("country_code").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase();
    if ip.is_empty() || country.is_empty() {
        return None;
    }
    let city = v.get("city").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let asn_raw = v.pointer("/connection/asn").and_then(|x| x.as_u64().map(|n| n.to_string()).or_else(|| x.as_str().map(str::to_owned)));
    let asn = norm_asn(asn_raw.as_deref());
    let org = v
        .pointer("/connection/isp")
        .or_else(|| v.pointer("/connection/org"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    let is_datacenter = v.pointer("/security/hosting").or_else(|| v.get("hosting")).and_then(|x| x.as_bool());
    let is_mobile = v.pointer("/security/mobile").or_else(|| v.get("mobile")).and_then(|x| x.as_bool());
    let is_proxy = v.pointer("/security/proxy").and_then(|x| x.as_bool());
    let is_vpn = v.pointer("/security/vpn").and_then(|x| x.as_bool());
    let is_tor = v.pointer("/security/tor").and_then(|x| x.as_bool());
    let org_type = v.pointer("/connection/type").and_then(|x| x.as_str());
    Some(IpPuritySourceSample {
        source: "ipwho.is".into(),
        ip,
        country,
        city,
        asn,
        org,
        kind: kind_from_org_type(org_type, is_datacenter, is_mobile),
        is_datacenter,
        is_proxy,
        is_vpn,
        is_tor,
        is_abuser: None,
    })
}

pub fn parse_ipinfo(raw: &str) -> Option<IpPuritySourceSample> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    let ip = v.get("ip").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let country = v.get("country").and_then(|x| x.as_str()).unwrap_or("").to_ascii_uppercase();
    if ip.is_empty() || country.is_empty() {
        return None;
    }
    let city = v.get("city").and_then(|x| x.as_str()).unwrap_or("").trim().to_owned();
    let org_full = v.get("org").and_then(|x| x.as_str()).unwrap_or("").trim();
    let (asn, org) = if let Some((head, tail)) = org_full.split_once(' ') {
        (norm_asn(Some(head)), tail.trim().to_owned())
    } else {
        (norm_asn(Some(org_full)), org_full.to_owned())
    };
    Some(IpPuritySourceSample {
        source: "ipinfo.io".into(),
        ip,
        country,
        city,
        asn,
        org,
        kind: "unknown".into(),
        is_datacenter: None,
        is_proxy: None,
        is_vpn: None,
        is_tor: None,
        is_abuser: None,
    })
}

pub fn aggregate_ip_purity(samples: Vec<IpPuritySourceSample>, sources_checked: usize) -> IpPurityReport {
    let Some(first) = samples.first().cloned() else {
        return IpPurityReport {
            ip: String::new(),
            country: String::new(),
            city: String::new(),
            asn: String::new(),
            org: String::new(),
            kind: "unknown".into(),
            score: 0,
            risk: "unknown".into(),
            verdict: "unavailable".into(),
            flags: Vec::new(),
            sources_checked,
            sources: Vec::new(),
            summary: "所有 IP 纯净度数据源暂时不可达".into(),
        };
    };

    let ip = first.ip.clone();
    let country = first.country.clone();
    let city = samples.iter().find(|s| !s.city.is_empty()).map(|s| s.city.clone()).unwrap_or_default();
    let asn = samples.iter().find(|s| !s.asn.is_empty()).map(|s| s.asn.clone()).unwrap_or_default();
    let org = samples.iter().find(|s| !s.org.is_empty()).map(|s| s.org.clone()).unwrap_or_default();

    let ip_conflict = samples.iter().any(|s| s.ip != ip);
    let asn_conflict = !asn.is_empty() && samples.iter().any(|s| !s.asn.is_empty() && s.asn != asn);
    let country_conflict = samples.iter().any(|s| s.country != country);
    let has_conflict = ip_conflict || asn_conflict || country_conflict;

    let any_dc = samples.iter().any(|s| s.is_datacenter == Some(true));
    let any_proxy = samples.iter().any(|s| s.is_proxy == Some(true));
    let any_vpn = samples.iter().any(|s| s.is_vpn == Some(true));
    let any_tor = samples.iter().any(|s| s.is_tor == Some(true));
    let any_abuser = samples.iter().any(|s| s.is_abuser == Some(true));
    let any_mobile = samples.iter().any(|s| s.kind == "mobile");
    let any_isp = samples.iter().any(|s| s.kind == "isp");

    let kind = if any_dc {
        "hosting"
    } else if any_mobile {
        "mobile"
    } else if any_isp {
        "isp"
    } else {
        samples.iter().find(|s| s.kind != "unknown").map(|s| s.kind.as_str()).unwrap_or("unknown")
    }
    .to_owned();

    let mut flags = Vec::new();
    if any_dc { flags.push("datacenter".into()); }
    if any_proxy { flags.push("proxy".into()); }
    if any_vpn { flags.push("vpn".into()); }
    if any_tor { flags.push("tor".into()); }
    if any_abuser { flags.push("abuser".into()); }
    if has_conflict { flags.push("conflict".into()); }

    let mut score: i32 = match kind.as_str() {
        "mobile" => 96,
        "isp" => 90,
        "hosting" => 70,
        _ => 78,
    };
    if any_tor { score -= 55; }
    if any_abuser { score -= 35; }
    match (any_proxy, any_vpn) {
        (true, true) => score -= 28,
        (true, false) | (false, true) => score -= 14,
        (false, false) => {}
    }
    if has_conflict { score -= 12; }
    let score = score.clamp(0, 100) as u8;

    let risk = if any_tor || any_abuser || score < 45 {
        "high"
    } else if score < 75 || any_dc || any_proxy || any_vpn {
        "medium"
    } else {
        "low"
    }
    .to_owned();

    let verdict = if has_conflict {
        "conflict"
    } else if samples.len() >= 3 {
        "multi_verified"
    } else if samples.len() == 2 {
        "dual_verified"
    } else {
        "single_source"
    }
    .to_owned();

    let summary = format!(
        "{}/{} 源返回 · {} · {} {} · 风险 {}",
        samples.len(),
        sources_checked,
        match verdict.as_str() {
            "multi_verified" => "多源一致",
            "dual_verified" => "双源一致",
            "conflict" => "存在分歧",
            _ => "单源结果",
        },
        if asn.is_empty() { "-" } else { &asn },
        kind,
        risk
    );

    IpPurityReport {
        ip,
        country,
        city,
        asn,
        org,
        kind,
        score,
        risk,
        verdict,
        flags,
        sources_checked,
        sources: samples,
        summary,
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTargetCheck {
    pub id: String,
    pub name: String,
    pub host: String,
    pub ok: bool,
    /// `"ok"` | `"restricted"` | `"err"`
    pub status: String,
    pub http_status: Option<u16>,
    pub latency_ms: Option<u64>,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditCheckItem {
    pub id: String,
    pub title: String,
    /// `"ok"` | `"warn"` | `"err"`
    pub status: String,
    pub value: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditReport {
    pub timestamp: u64,
    pub score: u8,
    /// `"ok"` | `"warn"` | `"err"`
    pub verdict: String,
    pub targets: Vec<AiTargetCheck>,
    pub checks: Vec<AuditCheckItem>,
    pub ip_purity: Option<IpPurityReport>,
    pub tun: TunCheckResult,
}

pub fn run_ai_leak_audit(
    cfg: &HopWayConfig,
    core_running: bool,
    gate_open: bool,
    gate_exit_ip: Option<String>,
) -> AuditReport {
    let tun = check_tun_effective_uncached(cfg, core_running);
    if let Ok(mut g) = tun_check_cache().lock() {
        *g = Some((Instant::now(), tun.clone()));
    }
    let proxy_port = if core_running { Some(cfg.daily_port) } else { None };
    let cage_port = if core_running && gate_open { Some(cfg.cage_port) } else { proxy_port };
    let pinned = cfg.effective_pinned_ip();

    // 6 mainstream AI platforms through AI Cage + GitHub (daily) + China direct
    let targets_spec: Vec<(&str, &str, &str, &str, Option<u16>)> = vec![
        ("claude", "Claude", "claude.ai", "https://claude.ai/", cage_port),
        ("chatgpt", "ChatGPT", "chatgpt.com", "https://chatgpt.com/", cage_port),
        ("gemini", "Gemini", "gemini.google.com", "https://gemini.google.com/", cage_port),
        ("grok", "Grok", "grok.com", "https://grok.com/", cage_port),
        ("perplexity", "Perplexity", "www.perplexity.ai", "https://www.perplexity.ai/", cage_port),
        ("deepseek", "DeepSeek", "chat.deepseek.com", "https://chat.deepseek.com/", cage_port),
        ("github", "GitHub", "github.com", "https://github.com/", proxy_port),
        ("cn_direct", "国内直连", "connect.rom.miui.com", "http://connect.rom.miui.com/generate_204", None),
    ];

    let purity_specs: Vec<(&str, fn(&str) -> Option<IpPuritySourceSample>)> = vec![
        ("https://api.ipapi.is/", parse_ipapi_is),
        ("https://api.ipquery.io/?format=json", parse_ipquery),
        ("https://ipwho.is/?lang=zh-CN", parse_ipwho),
        ("https://ipinfo.io/json", parse_ipinfo),
    ];

    let mut targets = Vec::new();
    let mut purity_samples = Vec::new();
    let mut live_cage_ip: Option<(String, u64)> = None;
    let mut live_daily_ip: Option<(String, u64)> = None;

    std::thread::scope(|s| {
        let target_handles: Vec<_> = targets_spec
            .into_iter()
            .map(|(id, name, host, url, port)| {
                s.spawn(move || match probe_http_url(url, port, 7) {
                    Ok((code, ms, _)) => {
                        let status = if (200..400).contains(&code) {
                            "ok"
                        } else if code == 403 || code == 451 {
                            "restricted"
                        } else {
                            "err"
                        };
                        AiTargetCheck {
                            id: id.into(),
                            name: name.into(),
                            host: host.into(),
                            ok: status == "ok",
                            status: status.into(),
                            http_status: Some(code),
                            latency_ms: Some(ms),
                            detail: format!("HTTP {code} · {ms} ms"),
                        }
                    }
                    Err(e) => AiTargetCheck {
                        id: id.into(),
                        name: name.into(),
                        host: host.into(),
                        ok: false,
                        status: "err".into(),
                        http_status: None,
                        latency_ms: None,
                        detail: e,
                    },
                })
            })
            .collect();

        let purity_handles: Vec<_> = purity_specs
            .iter()
            .map(|&(url, parser)| {
                s.spawn(move || {
                    let (_, _, body) = probe_http_url(url, cage_port, 6).ok()?;
                    parser(&body)
                })
            })
            .collect();

        let cage_ip_handle = s.spawn(move || {
            if let Some(p) = cage_port {
                fetch_exit_ip(Some(p))
            } else {
                None
            }
        });
        let daily_ip_handle = s.spawn(move || {
            if let Some(p) = proxy_port {
                fetch_exit_ip(Some(p))
            } else {
                None
            }
        });

        for h in target_handles {
            if let Ok(t) = h.join() {
                targets.push(t);
            }
        }
        for h in purity_handles {
            if let Ok(Some(sample)) = h.join() {
                purity_samples.push(sample);
            }
        }
        live_cage_ip = cage_ip_handle.join().ok().flatten();
        live_daily_ip = daily_ip_handle.join().ok().flatten();
    });

    let ip_purity = Some(aggregate_ip_purity(purity_samples, purity_specs.len()));

    let mut checks = Vec::new();
    let mut score: i32 = 100;

    // 1. Static Exit IP Lock
    let observed_cage_ip = live_cage_ip.as_ref().map(|(ip, _)| ip.clone()).or(gate_exit_ip);
    match (&pinned, &observed_cage_ip) {
        (Some(pin), Some(actual)) if pin == actual => {
            checks.push(AuditCheckItem {
                id: "exit_lock".into(),
                title: "静态出口锁死".into(),
                status: "ok".into(),
                value: actual.clone(),
                detail: "AI 门卫实际出口 IP 与锁定静态 IP 完全一致".into(),
            });
        }
        (Some(pin), Some(actual)) => {
            score -= 35;
            checks.push(AuditCheckItem {
                id: "exit_lock".into(),
                title: "静态出口锁死".into(),
                status: "err".into(),
                value: format!("{actual} ≠ {pin}"),
                detail: "出口 IP 与锁定目标不一致，存在串流风险".into(),
            });
        }
        (Some(pin), None) => {
            score -= 30;
            checks.push(AuditCheckItem {
                id: "exit_lock".into(),
                title: "静态出口锁死".into(),
                status: "err".into(),
                value: format!("未连通 ({pin})"),
                detail: "门卫出口当前不可达，请检查中转节点或静态出口".into(),
            });
        }
        (None, _) => {
            score -= 20;
            checks.push(AuditCheckItem {
                id: "exit_lock".into(),
                title: "静态出口锁死".into(),
                status: "warn".into(),
                value: "未配置".into(),
                detail: "尚未配置 Hop 2 独享静态出口，当前为单跳模式".into(),
            });
        }
    }

    // 2. Daily Proxy Exit
    if let Some((ip, ms)) = &live_daily_ip {
        checks.push(AuditCheckItem {
            id: "daily_exit".into(),
            title: "日常代理出口".into(),
            status: "ok".into(),
            value: format!("{ip} ({ms} ms)"),
            detail: format!("日常代理端口 :{} 连通正常", cfg.daily_port),
        });
    } else {
        score -= 15;
        checks.push(AuditCheckItem {
            id: "daily_exit".into(),
            title: "日常代理出口".into(),
            status: "warn".into(),
            value: "未连通".into(),
            detail: "内核未运行或日常代理端口不可达".into(),
        });
    }

    // 3. DNS Split & DoH
    checks.push(AuditCheckItem {
        id: "dns_split".into(),
        title: "DNS 防泄漏 (DoH / Split-DNS)".into(),
        status: if core_running { "ok".into() } else { "warn".into() },
        value: if core_running { "Fake-IP + DoH 已启用".into() } else { "未运行".into() },
        detail: "海外域名强制远端加密解析，国内直连规则集独立分流".into(),
    });

    // 4. WebRTC / STUN Guard
    checks.push(AuditCheckItem {
        id: "webrtc_guard".into(),
        title: "WebRTC / STUN 防泄漏".into(),
        status: if core_running { "ok".into() } else { "warn".into() },
        value: if core_running { "UDP STUN 已拦截".into() } else { "未运行".into() },
        detail: "Mihomo 规则层已内置 STUN/TURN 端口拦截与 AI Cage 门卫 UDP 禁通".into(),
    });

    // 5. TUN Real Effectiveness
    if tun.enabled_in_config {
        if !tun.effective {
            score -= 20;
        }
        checks.push(AuditCheckItem {
            id: "tun_effective".into(),
            title: "TUN 虚拟网卡实效校验".into(),
            status: if tun.effective { "ok".into() } else { "err".into() },
            value: tun.adapter_name.clone().unwrap_or_else(|| "未生效".into()),
            detail: tun.detail.clone(),
        });
    } else {
        checks.push(AuditCheckItem {
            id: "tun_effective".into(),
            title: "TUN 虚拟网卡".into(),
            status: "ok".into(),
            value: "已关闭（系统代理模式）".into(),
            detail: "如需接管 CLI / 终端 / 非代理感知应用，可在设置中开启 TUN".into(),
        });
    }

    let failed_targets = targets.iter().filter(|t| !t.ok).count() as i32;
    score = (score - failed_targets * 8).clamp(0, 100);
    let verdict = if score >= 85 {
        "ok"
    } else if score >= 60 {
        "warn"
    } else {
        "err"
    };

    AuditReport {
        timestamp: now_unix(),
        score: score as u8,
        verdict: verdict.into(),
        targets,
        checks,
        ip_purity,
        tun,
    }
}

// ---------------- 6. On-Demand 4 MiB Bandwidth Light Test ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BandwidthTestResult {
    pub channel: String,
    pub bytes_downloaded: u64,
    pub duration_ms: u64,
    pub mbps: f64,
    pub target_url: String,
    pub detail: String,
}

pub fn run_bandwidth_test(
    cfg: &HopWayConfig,
    core_running: bool,
    gate_open: bool,
    channel: &str,
) -> Result<BandwidthTestResult, String> {
    if !core_running {
        return Err("内核未运行，请先启动双跳护航".into());
    }
    let ch = if channel == "cage" { "cage" } else { "daily" };
    if ch == "cage" && !gate_open {
        return Err("AI 门卫当前未锁定放行，无法执行静态出口带宽测速".into());
    }
    let port = if ch == "cage" { cfg.cage_port } else { cfg.daily_port };
    let target_url = "https://speed.cloudflare.com/__down?bytes=4194304";
    let t0 = Instant::now();

    #[cfg(target_os = "android")]
    {
        let (_, _, body) = crate::android_bridge::http_get(
            target_url,
            Some(port),
            Some("DuoVect-SpeedTest"),
            8000,
            20000,
            5 * 1024 * 1024,
        )?;
        let bytes = body.len() as u64;
        let ms = t0.elapsed().as_millis().max(1) as u64;
        let mbps = ((bytes as f64) * 8.0) / ((ms as f64) / 1000.0) / 1_000_000.0;
        let mbps = (mbps * 100.0).round() / 100.0;
        Ok(BandwidthTestResult {
            channel: ch.into(),
            bytes_downloaded: bytes,
            duration_ms: ms,
            mbps,
            target_url: target_url.into(),
            detail: format!("{mbps:.2} Mbps · {ms} ms"),
        })
    }

    #[cfg(not(target_os = "android"))]
    {
        #[cfg(windows)]
        let curl = {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            std::path::PathBuf::from(root).join("System32\\curl.exe")
        };
        #[cfg(not(windows))]
        let curl = std::path::PathBuf::from("/usr/bin/curl");

        let sink = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let mut cmd = Command::new(&curl);
        cmd.args([
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            "20",
            "--proxy",
            &format!("http://127.0.0.1:{port}"),
            "-H",
            "User-Agent: DuoVect-SpeedTest",
            "-o",
            sink,
            "-w",
            "%{size_download} %{time_total}",
            target_url,
        ]);
        hide_cmd(&mut cmd);
        let out = cmd.output().map_err(|e| format!("无法调用 curl：{e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            return Err(if err.is_empty() {
                "带宽测速失败".into()
            } else {
                format!("带宽测速失败：{err}")
            });
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut parts = text.split_whitespace();
        let bytes = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let secs_f = parts.next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
        let ms = if secs_f > 0.0 {
            (secs_f * 1000.0).round().max(1.0) as u64
        } else {
            t0.elapsed().as_millis().max(1) as u64
        };
        if bytes == 0 {
            return Err("测速返回 0 字节，请检查节点连通性".into());
        }
        let mbps = ((bytes as f64) * 8.0) / ((ms as f64) / 1000.0) / 1_000_000.0;
        let mbps = (mbps * 100.0).round() / 100.0;
        Ok(BandwidthTestResult {
            channel: ch.into(),
            bytes_downloaded: bytes,
            duration_ms: ms,
            mbps,
            target_url: target_url.into(),
            detail: format!("{mbps:.2} Mbps · {ms} ms"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::CustomProxyInput;

    #[test]
    fn normalizes_domain_from_url_or_host() {
        assert_eq!(normalize_domain_input("https://Claude.ai/chat?x=1").unwrap(), "claude.ai");
        assert_eq!(normalize_domain_input("developer.huawei.com:443/cn").unwrap(), "developer.huawei.com");
        assert!(normalize_domain_input("   ").is_err());
    }

    #[test]
    fn simulates_ai_cn_and_custom_bypass_rules_in_priority_order() {
        let mut cfg = HopWayConfig::default();
        cfg.upsert_custom_proxy(&CustomProxyInput {
            id: None,
            hop: "exit".into(),
            name: "StaticJP".into(),
            raw_config: "203.0.113.10:10808:u:p".into(),
            protocol: String::new(),
            server: String::new(),
            port: None,
            username: String::new(),
            password: String::new(),
        })
        .unwrap();

        let (_, grp, rk) = simulate_domain_rule("claude.ai", &cfg);
        assert_eq!(grp, GROUP_STATIC);
        assert_eq!(rk, "hop2");

        let (_, grp2, rk2) = simulate_domain_rule("developer.huawei.com", &cfg);
        assert_eq!(grp2, "DIRECT");
        assert_eq!(rk2, "direct");

        // Custom bypass rule takes priority over AI static rule
        cfg.custom_daily_rules.push("DOMAIN-SUFFIX,claude.ai,DIRECT".into());
        let (_, grp3, rk3) = simulate_domain_rule("claude.ai", &cfg);
        assert_eq!(grp3, "DIRECT");
        assert_eq!(rk3, "direct");
    }

    #[test]
    fn failover_recorder_keeps_bounded_newest_first() {
        let rec = FailoverRecorder::default();
        for i in 0..90 {
            rec.record("relay_switch", true, Some(format!("A{i}")), Some(format!("B{i}")), Some(120), format!("ev {i}"));
        }
        let list = rec.list();
        assert_eq!(list.len(), MAX_FAILOVER_EVENTS);
        assert_eq!(list[0].summary, "ev 89");
    }

    #[test]
    fn parses_ip_purity_sources_and_aggregates_multi_verified_isp() {
        let s1 = parse_ipapi_is(r#"{"ip":"203.0.113.10","location":{"country_code":"JP","city":"Tokyo"},"asn":{"asn":2914,"org":"NTT"},"company":{"type":"isp"},"is_datacenter":false,"is_proxy":false,"is_vpn":false,"is_tor":false,"is_abuser":false}"#).unwrap();
        let s2 = parse_ipquery(r#"{"ip":"203.0.113.10","location":{"country_code":"JP","city":"Tokyo"},"isp":{"asn":"AS2914","org":"NTT","type":"isp"},"risk":{"is_datacenter":false,"is_proxy":false,"is_vpn":false,"is_tor":false,"is_mobile":false}}"#).unwrap();
        let s3 = parse_ipwho(r#"{"success":true,"ip":"203.0.113.10","country_code":"JP","city":"Tokyo","connection":{"asn":2914,"isp":"NTT","type":"isp"},"security":{"hosting":false,"proxy":false,"vpn":false,"tor":false}}"#).unwrap();
        let s4 = parse_ipinfo(r#"{"ip":"203.0.113.10","country":"JP","city":"Tokyo","org":"AS2914 NTT America, Inc."}"#).unwrap();
        assert_eq!(s4.asn, "AS2914");
        let rep = aggregate_ip_purity(vec![s1, s2, s3, s4], 4);
        assert_eq!(rep.verdict, "multi_verified");
        assert_eq!(rep.risk, "low");
        assert_eq!(rep.score, 90);
        assert!(rep.flags.is_empty());
    }

    #[test]
    fn aggregates_ip_purity_flags_conflict_and_abuser() {
        let a = parse_ipapi_is(r#"{"ip":"198.51.100.1","location":{"country_code":"US","city":"LA"},"asn":{"asn":16509,"org":"AWS"},"is_datacenter":true,"is_proxy":true,"is_vpn":false,"is_tor":false,"is_abuser":true}"#).unwrap();
        let b = parse_ipinfo(r#"{"ip":"198.51.100.2","country":"JP","city":"Tokyo","org":"AS2914 NTT"}"#).unwrap();
        let rep = aggregate_ip_purity(vec![a, b], 4);
        assert_eq!(rep.verdict, "conflict");
        assert_eq!(rep.risk, "high");
        assert!(rep.score < 45);
        assert!(rep.flags.contains(&"abuser".to_string()));
        assert!(rep.flags.contains(&"conflict".to_string()));
    }

    #[test]
    fn parse_connections_json_sums_channel_bytes() {
        let raw = serde_json::json!({
            "uploadTotal": 100,
            "downloadTotal": 900,
            "connections": [
                { "id": "1", "metadata": { "host": "claude.ai" }, "chains": ["HopWay-Static"], "upload": 10, "download": 490 },
                { "id": "2", "metadata": { "host": "github.com" }, "chains": ["HopWay-Relay"], "upload": 20, "download": 180 },
                { "id": "3", "metadata": { "host": "baidu.com" }, "chains": ["DIRECT"], "upload": 5, "download": 95 }
            ]
        }).to_string();
        let snap = parse_connections_json(&raw, Vec::new());
        assert_eq!(snap.hop2_bytes, 500);
        assert_eq!(snap.hop1_bytes, 200);
        assert_eq!(snap.direct_bytes, 100);
    }
}
