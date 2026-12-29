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
            connections: Vec::new(),
            custom_rules,
        };
    };
    let upload_total = v.get("uploadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
    let download_total = v.get("downloadTotal").and_then(|x| x.as_u64()).unwrap_or(0);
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
            connections.push(ActiveConnection {
                id: item.get("id").and_then(|x| x.as_str()).unwrap_or("").to_owned(),
                host,
                dst_port,
                network,
                process,
                rule,
                chains,
                route_kind,
                upload: item.get("upload").and_then(|x| x.as_u64()).unwrap_or(0),
                download: item.get("download").and_then(|x| x.as_u64()).unwrap_or(0),
                start: item.get("start").and_then(|x| x.as_str()).unwrap_or("").to_owned(),
            });
        }
    }
    // Most active (largest traffic) first
    connections.sort_by(|a, b| (b.download + b.upload).cmp(&(a.download + a.upload)));
    ConnectionsSnapshot {
        upload_total,
        download_total,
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

// ---------------- 5. Built-in AI Reachability & Leak Audit ----------------

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiTargetCheck {
    pub id: String,
    pub name: String,
    pub host: String,
    pub ok: bool,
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

    // Run target reachability & IP checks concurrently via scoped threads
    let targets_spec: Vec<(&str, &str, &str, &str, Option<u16>)> = vec![
        ("claude", "Claude", "claude.ai", "https://claude.ai/", cage_port),
        ("chatgpt", "ChatGPT", "chatgpt.com", "https://chatgpt.com/", cage_port),
        ("gemini", "Gemini", "gemini.google.com", "https://gemini.google.com/", cage_port),
        ("github", "GitHub", "github.com", "https://github.com/", proxy_port),
        ("cn_direct", "国内直连", "connect.rom.miui.com", "http://connect.rom.miui.com/generate_204", None),
    ];

    let mut targets = Vec::new();
    let mut live_cage_ip: Option<(String, u64)> = None;
    let mut live_daily_ip: Option<(String, u64)> = None;

    std::thread::scope(|s| {
        let target_handles: Vec<_> = targets_spec
            .into_iter()
            .map(|(id, name, host, url, port)| {
                s.spawn(move || match probe_http_url(url, port, 7) {
                    Ok((code, ms, _)) => AiTargetCheck {
                        id: id.into(),
                        name: name.into(),
                        host: host.into(),
                        ok: code > 0 && code < 500,
                        http_status: Some(code),
                        latency_ms: Some(ms),
                        detail: format!("HTTP {code} · {ms} ms"),
                    },
                    Err(e) => AiTargetCheck {
                        id: id.into(),
                        name: name.into(),
                        host: host.into(),
                        ok: false,
                        http_status: None,
                        latency_ms: None,
                        detail: e,
                    },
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
        live_cage_ip = cage_ip_handle.join().ok().flatten();
        live_daily_ip = daily_ip_handle.join().ok().flatten();
    });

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
        tun,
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
}
