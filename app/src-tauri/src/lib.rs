pub mod android_bridge;
mod ai_quota;
mod diagnostics;
mod firewall;
mod gatekeeper;
mod launcher;
mod logger;
mod migrate;
mod mihomo_core;
mod node_uri;
mod store;
mod sysproxy;
#[cfg(not(target_os = "android"))]
mod tray_assets;
#[cfg(not(target_os = "android"))]
mod tray_icon;
mod updater;
mod webdav;

use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};
#[cfg(all(not(target_os = "android"), not(target_os = "macos")))]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
#[cfg(not(target_os = "android"))]
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{TrayIcon, TrayIconBuilder},
    Emitter, Manager, State,
};
#[cfg(target_os = "android")]
use tauri::{Emitter, Manager, State};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OtaRuntimeSnapshot {
    /// `"idle"` | `"checking"` | `"available"` | `"downloading"` | `"ready"` | `"up_to_date"` | `"error"`
    status: String,
    info: Option<updater::UpdateCheckResult>,
    ready_path: Option<String>,
    last_checked_at: Option<u64>,
    last_error: Option<String>,
}

impl Default for OtaRuntimeSnapshot {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            info: None,
            ready_path: None,
            last_checked_at: None,
            last_error: None,
        }
    }
}

struct RuntimeState {
    config: Mutex<store::HopWayConfig>,
    mihomo: Arc<mihomo_core::MihomoManager>,
    gatekeeper: Arc<gatekeeper::Gatekeeper>,
    logger: Arc<logger::PersistentLogger>,
    sysproxy: sysproxy::SystemProxyGuard,
    launched_cage_apps: Mutex<Vec<launcher::TrackedCagedProcess>>,
    exit_cleaned: AtomicBool,
    relay_failover: Mutex<RelayFailoverState>,
    failover_log: Arc<diagnostics::FailoverRecorder>,
    ota_state: Mutex<OtaRuntimeSnapshot>,
    ota_busy: AtomicBool,
    ai_quota_cache: Arc<ai_quota::AiQuotaCache>,
}

/// Tracks exit-leg auto failover: static ISP exits (LinkStatic etc.) silently drop some airport
/// egress ranges, so a relay that passes general health checks can still black-hole the exit
/// chain. Recently-failed relays get a cooldown so rotation explores new lines instead of
/// oscillating between two dead ends.
struct RelayFailoverState {
    last_rotate: Option<std::time::Instant>,
    rotating: bool,
    failed: Vec<(String, std::time::Instant)>,
    outage_attempts: u32,
    last_sub_refresh: Option<std::time::Instant>,
    was_tripped: bool,
}

impl Default for RelayFailoverState {
    fn default() -> Self {
        Self {
            last_rotate: None,
            rotating: false,
            failed: Vec::new(),
            outage_attempts: 0,
            last_sub_refresh: None,
            was_tripped: false,
        }
    }
}

#[cfg(not(target_os = "android"))]
struct TrayInner {
    tray: TrayIcon<tauri::Wry>,
    status_item: MenuItem<tauri::Wry>,
    route_item: MenuItem<tauri::Wry>,
    core_item: MenuItem<tauri::Wry>,
    sysproxy_item: MenuItem<tauri::Wry>,
    tun_item: MenuItem<tauri::Wry>,
    probe_item: MenuItem<tauri::Wry>,
    mode_submenu: Submenu<tauri::Wry>,
    mode_rule_item: MenuItem<tauri::Wry>,
    mode_global_item: MenuItem<tauri::Wry>,
    mode_direct_item: MenuItem<tauri::Wry>,
    relay_submenu: Submenu<tauri::Wry>,
    relay_items: Vec<(MenuItem<tauri::Wry>, String)>,
    relay_sep: PredefinedMenuItem<tauri::Wry>,
    relay_auto_item: MenuItem<tauri::Wry>,
    ai_submenu: Submenu<tauri::Wry>,
    ai_term_item: MenuItem<tauri::Wry>,
    copy_env_item: MenuItem<tauri::Wry>,
    main_item: MenuItem<tauri::Wry>,
    widget_item: MenuItem<tauri::Wry>,
    ota_item: MenuItem<tauri::Wry>,
    quit_item: MenuItem<tauri::Wry>,
    last_visual: Option<(tray_icon::TrayVisualState, bool, u32)>,
    last_tooltip: String,
    last_relay_names: Vec<String>,
}

#[cfg(not(target_os = "android"))]
struct TrayHandles(Mutex<Option<TrayInner>>);

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct WidgetDockInfo {
    dock: String, // "float" | "top" | "right" | "left" | "peek"
    expanded: bool,
    peek_open: bool,
}

struct WidgetDockInner {
    dock: String,
    expanded: bool,
    peek_open: bool,
    hover_card: bool,
    move_seq: u64,
    ignore_move_until: std::time::Instant,
}

struct WidgetDockState(Mutex<WidgetDockInner>);

impl Default for WidgetDockState {
    fn default() -> Self {
        Self(Mutex::new(WidgetDockInner {
            dock: "float".into(),
            expanded: false,
            peek_open: false,
            hover_card: false,
            move_seq: 0,
            ignore_move_until: std::time::Instant::now(),
        }))
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppOverview {
    app_version: String,
    platform: String,
    android_ai_apps: Vec<android_bridge::AndroidAiAppStatus>,
    store: store::StoreView,
    core: mihomo_core::CoreStatus,
    gate: gatekeeper::GatekeeperSnapshot,
    system_proxy: sysproxy::SystemProxyStatus,
    detected: launcher::DetectedPaths,
    launched_cage_app_ids: Vec<String>,
    verge_import_available: bool,
    is_elevated: bool,
    launch_at_login: bool,
    elevated_service_task: bool,
    tun_check: diagnostics::TunCheckResult,
    ota: OtaRuntimeSnapshot,
}

pub(crate) fn region_from_node_name(name: &str) -> Option<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut flags = HashSet::new();
    for pair in chars.windows(2) {
        let a = pair[0] as u32;
        let b = pair[1] as u32;
        if (0x1f1e6..=0x1f1ff).contains(&a) && (0x1f1e6..=0x1f1ff).contains(&b) {
            flags.insert(format!(
                "{}{}",
                (b'a' + (a - 0x1f1e6) as u8) as char,
                (b'a' + (b - 0x1f1e6) as u8) as char
            ));
        }
    }
    if flags.len() == 1 {
        return flags.into_iter().next();
    }
    if !flags.is_empty() {
        return None;
    }
    let lower = name.to_lowercase();
    let tokens: HashSet<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let hints: &[(&str, &[&str], &[&str])] = &[
        ("hk", &["香港", "hong kong"], &["hk", "hkg"]),
        ("jp", &["日本", "东京", "東京", "大阪", "osaka", "tokyo"], &["jp", "jpn"]),
        ("sg", &["新加坡", "singapore"], &["sg", "sgp"]),
        ("tw", &["台湾", "台灣", "taiwan"], &["tw", "twn"]),
        ("us", &["美国", "美國", "洛杉矶", "圣何塞", "united states"], &["us", "usa"]),
        ("gb", &["英国", "英國", "伦敦", "united kingdom"], &["uk", "gb"]),
        ("kr", &["韩国", "韓國", "首尔", "south korea"], &["kr", "kor"]),
        ("de", &["德国", "德國", "germany"], &["de", "deu"]),
        ("fr", &["法国", "法國", "france"], &["fr", "fra"]),
        ("ca", &["加拿大", "canada"], &["ca", "can"]),
        ("au", &["澳大利亚", "澳洲", "australia"], &["au", "aus"]),
        ("nl", &["荷兰", "荷蘭", "netherlands"], &["nl", "nld"]),
    ];
    let matches: Vec<&str> = hints
        .iter()
        .filter_map(|(code, words, codes)| {
            (words.iter().any(|w| lower.contains(w)) || codes.iter().any(|t| tokens.contains(t)))
                .then_some(*code)
        })
        .collect();
    if matches.len() == 1 { Some(matches[0].to_owned()) } else { None }
}

fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path, skip_name: Option<&str>) {
    let Ok(entries) = std::fs::read_dir(src) else { return };
    let _ = std::fs::create_dir_all(dst);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if skip_name.is_some_and(|s| s == name_str) {
            continue;
        }
        let from = entry.path();
        let to = dst.join(&name);
        if from.is_dir() {
            copy_dir_recursive(&from, &to, skip_name);
        } else if from.is_file() && !to.exists() {
            let _ = std::fs::copy(&from, &to);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if name_str == ".hopway-vault.key" {
                    let _ = std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o600));
                } else if name_str == "mihomo" {
                    let _ = std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o755));
                }
            }
        }
    }
}

fn migrate_legacy_hopway_data_dir(new_dir: &std::path::Path) {
    if new_dir.join("hopway-v2.dat").is_file() {
        return;
    }
    let Some(parent) = new_dir.parent() else { return };
    let legacy = parent.join("com.kuaige.hopway");
    if legacy == new_dir || !legacy.is_dir() {
        return;
    }
    let has_data = legacy.join("hopway-v2.dat").is_file() || legacy.join("core").is_dir();
    if !has_data {
        return;
    }
    let _ = std::fs::create_dir_all(new_dir);
    for file in ["hopway-v2.dat", ".hopway-vault.key"] {
        let src = legacy.join(file);
        let dst = new_dir.join(file);
        if src.is_file() && !dst.exists() {
            let _ = std::fs::copy(&src, &dst);
            #[cfg(unix)]
            if file == ".hopway-vault.key" {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&dst, std::fs::Permissions::from_mode(0o600));
            }
        }
    }
    for sub in ["core", "geodata", "runtime", "logs"] {
        let src = legacy.join(sub);
        if src.is_dir() {
            let skip = if sub == "runtime" { Some("mihomo.log") } else { None };
            copy_dir_recursive(&src, &new_dir.join(sub), skip);
        }
    }
}

fn app_data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(h) = std::env::var("DUOVECT_USER_HOME") {
            let trimmed = h.trim();
            if !trimmed.is_empty() {
                return Ok(PathBuf::from(trimmed).join("Library/Application Support/com.kuaige.duovect"));
            }
        }
        let p = app.path().app_data_dir().map_err(|_| "无法定位 DuoVect 数据目录")?;
        if p.starts_with("/var/root/") {
            let console_user = std::env::var("SUDO_USER")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty() && s != "root")
                .or_else(|| {
                    std::process::Command::new("/usr/bin/stat")
                        .args(["-f", "%Su", "/dev/console"])
                        .output()
                        .ok()
                        .and_then(|o| String::from_utf8(o.stdout).ok())
                        .map(|s| s.trim().to_owned())
                        .filter(|s| !s.is_empty() && s != "root")
                });
            if let Some(user) = console_user {
                let candidate = PathBuf::from("/Users").join(user).join("Library/Application Support");
                if candidate.is_dir() {
                    return Ok(candidate.join("com.kuaige.duovect"));
                }
            }
        }
        return Ok(p);
    }
    #[cfg(not(target_os = "macos"))]
    app.path().app_data_dir().map_err(|_| "无法定位 DuoVect 数据目录".into())
}

fn config_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(app_data_dir(app)?.join("hopway-v2.dat"))
}

fn effective_has_exit(cfg: &store::HopWayConfig) -> bool {
    cfg.hop_mode != "single_relay" && cfg.resolve_active_exit().is_some()
}

fn sync_watchdog(state: &RuntimeState, cfg: &store::HopWayConfig) {
    let pinned_ip = cfg
        .effective_pinned_ip()
        .and_then(|s| s.parse::<IpAddr>().ok());
    state.gatekeeper.update_params(gatekeeper::WatchdogParams {
        cage_port: cfg.cage_port,
        upstream_port: cfg.mihomo_cage_port,
        pinned_ip,
        probe_interval_secs: if cfg!(target_os = "android") && cfg.android_power_mode == "saver" {
            cfg.probe_interval_secs.saturating_mul(3).clamp(30, 180)
        } else {
            cfg.probe_interval_secs
        },
        recovery_threshold: cfg.recovery_threshold,
        core_running: state.mihomo.is_running(),
        has_exit: effective_has_exit(cfg),
    });
}

/// React to watchdog snapshots: on a *link-dead* trip (probe timeout, not IP drift / drill)
/// rotate the active relay (only when `fallback_enabled` is true!) so the exit chain gets a
/// source IP range the static exit accepts. On a clean `open` the cooldown list is cleared and
/// the actual leaf relay serving traffic inside Mihomo is persisted as proven-good (`relay_good`).
fn on_gate_snapshot(app: &tauri::AppHandle, snap: &gatekeeper::GatekeeperSnapshot) {
    let Some(st) = app.try_state::<RuntimeState>() else { return };
    // Keep the kernel-level Fail-Closed `HopWay-Static` gate strictly synchronized with Watchdog state
    // so Android TUN apps (Claude / ChatGPT) and domain-pinned traffic cut instantly on drift/timeout.
    {
        let has_exit = effective_has_exit(&st.config.lock().unwrap());
        let want_open = snap.state == "open" && has_exit;
        let sever = snap.state == "tripped";
        let mihomo_gate = Arc::clone(&st.mihomo);
        tauri::async_runtime::spawn(async move {
            mihomo_gate.set_static_gate(want_open, sever).await;
        });
    }
    if snap.state == "open" {
        let had_outage = {
            let mut fo = st.relay_failover.lock().unwrap();
            let was = fo.was_tripped || fo.outage_attempts > 0 || !fo.failed.is_empty();
            fo.was_tripped = false;
            fo.failed.clear();
            fo.outage_attempts = 0;
            was
        };
        if had_outage {
            let cur_relay = st.config.lock().unwrap().active_relay.clone();
            st.failover_log.record(
                "gatekeeper_recover",
                true,
                None,
                cur_relay.clone(),
                None,
                format!("门卫复验通过，静态出口已恢复锁定{}", snap.observed_ip.as_deref().map(|ip| format!(" ({ip})")).unwrap_or_default()),
            );
        }
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            let Some(st) = app2.try_state::<RuntimeState>() else { return };
            let live_leaf = st.mihomo.current_effective_relay().await;
            let Ok(path) = config_file(&app2) else { return };
            let mut cfg = st.config.lock().unwrap();
            let valid_names: HashSet<String> = cfg
                .collect_relay_proxies()
                .into_iter()
                .map(|(n, _, _)| n)
                .collect();
            let chosen = live_leaf
                .filter(|n| valid_names.contains(n))
                .or_else(|| cfg.active_relay.clone().filter(|n| valid_names.contains(n)));
            if let Some(cur) = chosen {
                if cfg.relay_good.first() != Some(&cur) {
                    cfg.relay_good.retain(|n| n != &cur);
                    cfg.relay_good.insert(0, cur);
                    cfg.relay_good.truncate(8);
                    let _ = store::save(&path, &cfg);
                }
            }
        });
        return;
    }
    if snap.state != "tripped" {
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Some(ws) = app.try_state::<WidgetDockState>() {
        let need_open = {
            let g = ws.0.lock().unwrap();
            g.dock == "peek" && !g.expanded && !g.peek_open
        };
        if need_open {
            apply_widget_geometry(app, "peek", false, false, true, false);
        }
    }
    {
        let first_trip = {
            let mut fo = st.relay_failover.lock().unwrap();
            if fo.was_tripped {
                false
            } else {
                fo.was_tripped = true;
                true
            }
        };
        if first_trip {
            let cur_relay = st.config.lock().unwrap().active_relay.clone();
            let reason_txt = snap.trip_reason.as_deref().unwrap_or("出口校验异常");
            st.failover_log.record(
                "gatekeeper_trip",
                false,
                cur_relay,
                None,
                None,
                format!("Net Cage 触发熔断拦截：{reason_txt}"),
            );
        }
    }
    let reason = snap.trip_reason.as_deref().unwrap_or("");
    if !reason.contains("链路中断") {
        return; // IP drift or drill: relay selection is not the problem
    }
    let (fb_on, refresh_on) = {
        let cfg = st.config.lock().unwrap();
        (cfg.fallback_enabled, cfg.auto_refresh_on_fail)
    };
    if !fb_on && !refresh_on {
        return; // Both auto-failover and auto-refresh-on-fail are explicitly turned off
    }
    let now = std::time::Instant::now();
    {
        let mut fo = st.relay_failover.lock().unwrap();
        if fo.rotating {
            return;
        }
        if let Some(t) = fo.last_rotate {
            // Short post-swap settle window (6s) so the triggered probe finishes before rotating again.
            if now.duration_since(t) < std::time::Duration::from_secs(6) {
                return;
            }
        }
        fo.rotating = true;
    }
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(st) = app2.try_state::<RuntimeState>() else { return };
        let result = rotate_relay_once(&app2, &st).await;
        {
            let mut fo = st.relay_failover.lock().unwrap();
            fo.rotating = false;
            fo.last_rotate = Some(std::time::Instant::now());
        }
        if let Err(e) = result {
            st.gatekeeper.push_log("warn", format!("出口链路自动换线失败：{e}"));
        }
    });
}

/// Refresh enabled URL subscriptions, reload Mihomo if updated, speed-test all relay nodes
/// concurrently (emitting live UI delays), and hot-swap into the lowest-latency reachable node.
async fn auto_refresh_and_pick_fastest(app: &tauri::AppHandle, st: &RuntimeState) -> Result<bool, String> {
    let dir = app_data_dir(app)?;
    let path = config_file(app)?;
    let jobs: Vec<(String, String, String, String, bool, Option<String>)> = {
        let cfg = st.config.lock().unwrap();
        let mut list = Vec::new();
        for (hop, subs) in [("relay", &cfg.relay_subscriptions), ("exit", &cfg.exit_subscriptions)] {
            for s in subs {
                if s.enabled && s.source_kind == "url" && !s.url.trim().is_empty() {
                    list.push((hop.to_owned(), s.id.clone(), s.name.clone(), s.url.clone(), s.use_proxy, s.user_agent.clone()));
                }
            }
        }
        list
    };

    st.gatekeeper.push_log(
        "info",
        if jobs.is_empty() {
            "🔄 链路持续中断：正在并发测速全部中转节点并自动优选...".to_string()
        } else {
            format!("🔄 链路持续中断：正在自动刷新 {} 个远程订阅并重新测速优选...", jobs.len())
        },
    );

    let daily_port = st.config.lock().unwrap().daily_port;
    let core_up = st.mihomo.is_running();
    let mut updated_subs = 0usize;
    let mut total_fetched_nodes = 0usize;
    let mut fetched_items = Vec::new();

    for (hop, id, name, url, use_proxy, ua) in jobs {
        // When proxy is currently dead, only offer daily_port if the user explicitly set `use_proxy`,
        // avoiding a wasted 15s fallback stall on dead :7897 for normal direct airport URLs.
        let dp = if core_up && use_proxy { Some(daily_port) } else { None };
        if let Ok(Ok(fetched)) = tauri::async_runtime::spawn_blocking(move || {
            store::fetch_subscription_smart(&url, use_proxy, dp, ua.as_deref())
        })
        .await
        {
            updated_subs += 1;
            total_fetched_nodes += fetched.proxies.len();
            fetched_items.push((hop, id, name, fetched));
        }
    }

    if !fetched_items.is_empty() {
        let cfg_clone = {
            let mut cfg = st.config.lock().unwrap();
            for (hop, id, name, fetched) in fetched_items {
                let _ = cfg.upsert_subscription_ex(&hop, Some(id), name, String::new(), fetched.proxies, None, None, None, None, fetched.sub_info);
            }
            cfg.reconcile_selections();
            store::save(&path, &cfg)?;
            cfg.clone()
        };
        if st.mihomo.is_running() {
            let mihomo = Arc::clone(&st.mihomo);
            let c = cfg_clone.clone();
            let d = dir.clone();
            let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await;
        }
        // Fresh subscription may contain rotated server IPs/ports, so clear old failure cooldowns.
        st.relay_failover.lock().unwrap().failed.clear();
        sync_watchdog(st, &cfg_clone);
        st.gatekeeper.push_log(
            "ok",
            format!("已自动更新 {updated_subs} 个订阅（共 {total_fetched_nodes} 个节点），正在测速筛选最快线路..."),
        );
    }

    let (relay_names, starred_pool) = {
        let cfg = st.config.lock().unwrap();
        let names: Vec<String> = cfg.collect_relay_proxies().into_iter().map(|(n, _, _)| n).collect();
        (names, cfg.fallback_pool.clone())
    };
    if relay_names.is_empty() || !st.mihomo.is_running() {
        emit_overview(app, st);
        return Ok(false);
    }

    let total = relay_names.len();
    let app_emit = app.clone();
    let delays = st
        .mihomo
        .test_relay_delays_streaming(relay_names, move |name, delay| {
            let _ = app_emit.emit(
                "hopway:relay-delay",
                RelayDelayEvent {
                    name: name.to_owned(),
                    delay: delay.map(|v| v as i64).unwrap_or(-1),
                },
            );
        })
        .await;

    let failed_set: HashSet<String> = st
        .relay_failover
        .lock()
        .unwrap()
        .failed
        .iter()
        .map(|(n, _)| n.clone())
        .collect();

    let mut reachable: Vec<(String, u64)> = delays
        .into_iter()
        .filter_map(|(n, d)| d.map(|ms| (n, ms)))
        .collect();
    reachable.sort_by_key(|(_, ms)| *ms);
    let reachable_cnt = reachable.len();

    // Prefer fastest reachable starred node (not recently failed on exit leg), then fastest overall reachable node.
    let best = reachable
        .iter()
        .find(|(n, _)| starred_pool.contains(n) && !failed_set.contains(n))
        .or_else(|| reachable.iter().find(|(n, _)| !failed_set.contains(n)))
        .or_else(|| reachable.first())
        .cloned();

    if let Some((best_name, best_ms)) = best {
        let prev_relay = {
            let mut cfg = st.config.lock().unwrap();
            let prev = cfg.active_relay.clone();
            cfg.active_relay = Some(best_name.clone());
            store::save(&path, &cfg)?;
            prev
        };
        st.mihomo.hot_swap_relay(&best_name, false).await?;
        st.failover_log.record(
            "sub_refresh",
            true,
            prev_relay,
            Some(best_name.clone()),
            Some(best_ms),
            format!("自动刷新订阅并优选最快中转（{reachable_cnt}/{total} 可达）"),
        );
        st.gatekeeper.push_log(
            "ok",
            format!("⚡ 自动测速优选完成（{reachable_cnt}/{total} 可达）→ 已切至「{best_name}」({best_ms} ms)，正在复检出口..."),
        );
        st.gatekeeper.trigger_probe();
        emit_overview(app, st);
        Ok(true)
    } else {
        st.gatekeeper.push_log(
            "warn",
            format!("自动刷新测速完成：0/{total} 个中转节点可达，请检查本机网络或稍后自动重试"),
        );
        emit_overview(app, st);
        Ok(false)
    }
}

async fn rotate_relay_once(app: &tauri::AppHandle, st: &RuntimeState) -> Result<(), String> {
    const SUB_REFRESH_COOLDOWN: std::time::Duration = std::time::Duration::from_secs(600);

    let path = config_file(app)?;
    let (candidates, current, fallback_enabled, auto_refresh_on_fail) = {
        let cfg = st.config.lock().unwrap();
        let names: Vec<String> = cfg.collect_relay_proxies().into_iter().map(|(n, _, _)| n).collect();
        (names, cfg.active_relay.clone(), cfg.fallback_enabled, cfg.auto_refresh_on_fail)
    };
    if !fallback_enabled && !auto_refresh_on_fail {
        return Ok(());
    }

    let now = std::time::Instant::now();
    let can_refresh_now = {
        let fo = st.relay_failover.lock().unwrap();
        auto_refresh_on_fail
            && fo.last_sub_refresh.map(|t| now.duration_since(t) >= SUB_REFRESH_COOLDOWN).unwrap_or(true)
    };
    let attempts_so_far = st.relay_failover.lock().unwrap().outage_attempts;

    // Trigger auto-subscription-refresh + full speed-test when:
    // - user only enabled `auto_refresh_on_fail` (manual relay mode), OR
    // - relay pool is empty, OR
    // - >= 2 quick relay rotations already failed in this outage episode!
    if can_refresh_now && (!fallback_enabled || candidates.is_empty() || attempts_so_far >= 2) {
        st.relay_failover.lock().unwrap().last_sub_refresh = Some(now);
        if auto_refresh_and_pick_fastest(app, st).await? {
            return Ok(());
        }
    }

    if !fallback_enabled {
        return Ok(());
    }
    if candidates.is_empty() {
        return Err("没有可用中转节点，无法自动换线".into());
    }
    let effective_current = st
        .mihomo
        .current_effective_relay()
        .await
        .filter(|n| candidates.contains(n))
        .or(current);
    let (pick, exhausted_all) = {
        let mut fo = st.relay_failover.lock().unwrap();
        fo.failed.retain(|(_, t)| now.duration_since(*t) < std::time::Duration::from_secs(600));
        let failed: HashSet<String> = fo.failed.iter().map(|(n, _)| n.clone()).collect();
        let starred: Vec<String> = {
            let cfg = st.config.lock().unwrap();
            cfg.fallback_pool.iter().filter(|n| candidates.contains(n)).cloned().collect()
        };
        let good: Vec<String> = {
            let cfg = st.config.lock().unwrap();
            cfg.relay_good.iter().filter(|n| candidates.contains(n)).cloned().collect()
        };
        let mut ordered = starred;
        for n in good.iter().chain(candidates.iter()) {
            if !ordered.contains(n) {
                ordered.push(n.clone());
            }
        }
        let mut pick = ordered
            .iter()
            .find(|n| Some((*n).clone()) != effective_current && !failed.contains(*n))
            .cloned();
        let mut exhausted = false;
        if pick.is_none() {
            exhausted = true;
            // Every line already failed recently: forget the cooldown and keep exploring.
            fo.failed.clear();
            pick = ordered.into_iter().find(|n| Some(n.clone()) != effective_current);
        }
        let Some(pick) = pick else { return Err("所有中转均已尝试失败".into()) };
        if let Some(cur) = &effective_current {
            fo.failed.push((cur.clone(), now));
        }
        fo.outage_attempts = fo.outage_attempts.saturating_add(1);
        (pick, exhausted)
    };

    // If all candidates were exhausted (e.g. single-node / 2-node sub) and refresh hasn't run yet, run it now!
    if exhausted_all && can_refresh_now {
        st.relay_failover.lock().unwrap().last_sub_refresh = Some(std::time::Instant::now());
        if auto_refresh_and_pick_fastest(app, st).await? {
            return Ok(());
        }
    }

    let prev_relay = {
        let mut cfg = st.config.lock().unwrap();
        let prev = cfg.active_relay.clone();
        cfg.active_relay = Some(pick.clone());
        store::save(&path, &cfg)?;
        prev
    };
    st.mihomo.hot_swap_relay(&pick, false).await?;
    let attempts = st.relay_failover.lock().unwrap().failed.len();
    st.failover_log.record(
        "relay_switch",
        true,
        prev_relay,
        Some(pick.clone()),
        None,
        format!("出口链路中断，自动热切至备选中转（第 {attempts} 次尝试）"),
    );
    st.gatekeeper.push_log("info", format!("出口链路中断，自动换线 → {pick}（累计尝试 {attempts} 条，正在复检）"));
    st.gatekeeper.trigger_probe();
    emit_overview(app, st);
    Ok(())
}

fn is_en_locale(ui_language: &str) -> bool {
    match ui_language.trim().to_ascii_lowercase().as_str() {
        "en" => true,
        "zh" => false,
        _ => {
            #[cfg(windows)]
            {
                #[link(name = "kernel32")]
                extern "system" {
                    fn GetUserDefaultUILanguage() -> u16;
                }
                let lang_id = unsafe { GetUserDefaultUILanguage() };
                (lang_id & 0x03FF) != 0x04
            }
            #[cfg(not(windows))]
            {
                let lang = std::env::var("LC_ALL")
                    .or_else(|_| std::env::var("LANG"))
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                !lang.starts_with("zh")
            }
        }
    }
}

#[cfg(target_os = "android")]
fn update_tray(app: &tauri::AppHandle, cfg: &store::HopWayConfig, gate: &gatekeeper::GatekeeperSnapshot) {
    let en = is_en_locale(&cfg.ui_language);
    let core_running = app
        .try_state::<RuntimeState>()
        .map(|st| st.mihomo.is_running())
        .unwrap_or(gate.state != "core_stopped");
    let ip = gate
        .pinned_ip
        .as_deref()
        .or(gate.observed_ip.as_deref())
        .unwrap_or(if en { "Unlocked" } else { "未锁定" });
    let title = if !core_running {
        if en { "DuoVect · Stopped".to_owned() } else { "DuoVect · 已停止".to_owned() }
    } else if en {
        match gate.state.as_str() {
            "open" => format!("🟢 Exit Locked · {ip}"),
            "tripped" => "🔴 Tripped (Fail-Closed)".to_owned(),
            "recovering" => "🟠 Auto-recovering...".to_owned(),
            "verifying" => "🟠 Verifying static exit...".to_owned(),
            _ => "🔵 Daily proxy active (no static exit)".to_owned(),
        }
    } else {
        match gate.state.as_str() {
            "open" => format!("🟢 出口已锁定 · {ip}"),
            "tripped" => "🔴 已熔断拦截（严禁直连泄露）".to_owned(),
            "recovering" => "🟠 自动恢复复检中...".to_owned(),
            "verifying" => "🟠 正在校验静态出口...".to_owned(),
            _ => "🔵 日常代理运行中（待配静态出口）".to_owned(),
        }
    };
    let mode_label = if cfg.android_vpn_mode == "ai_only" {
        if en { "AI Guard Only" } else { "AI 专属护航" }
    } else if en {
        "Global Split"
    } else {
        "全局智能分流"
    };
    let relay = cfg.active_relay.as_deref().unwrap_or(if en { "No Relay" } else { "未选中转" });
    let subtitle = if gate.state == "tripped" {
        gate.trip_reason.clone().unwrap_or_else(|| {
            if en { format!("Mode: {mode_label} · AI connections cut") } else { format!("模式：{mode_label} · 已切断 AI 连接") }
        })
    } else if en {
        format!("Mode: {mode_label} · Relay: {relay}")
    } else {
        format!("模式：{mode_label} · 中转：{relay}")
    };
    android_bridge::update_vpn_notification(&title, &subtitle, &gate.state);
}

#[cfg(not(target_os = "android"))]
fn update_tray(app: &tauri::AppHandle, cfg: &store::HopWayConfig, gate: &gatekeeper::GatekeeperSnapshot) {
    let en = is_en_locale(&cfg.ui_language);
    let core_running = app
        .try_state::<RuntimeState>()
        .map(|st| st.mihomo.is_running())
        .unwrap_or(gate.state != "core_stopped");
    let tun_active = cfg.tun_enabled && firewall::is_elevated();
    let visual = tray_icon::TrayVisualState::from_runtime(&gate.state, core_running, tun_active);
    let (taskbar_dark, tray_px) = tray_icon::current_tray_style();
    let visual_key = (visual, taskbar_dark, tray_px);

    let Some(handles) = app.try_state::<TrayHandles>() else { return };
    if let Ok(mut guard) = handles.0.lock() {
        if let Some(inner) = guard.as_mut() {
            let tun_suffix = if core_running && tun_active { " · TUN" } else { "" };
            let state_label = if en {
                match gate.state.as_str() {
                    "open" => format!("● Exit Locked{tun_suffix}"),
                    "tripped" => "● Tripped (Fail-Closed)".into(),
                    "recovering" => "● Auto-Recovering...".into(),
                    "verifying" => "● Verifying Exit...".into(),
                    "unconfigured" if core_running => format!("● Daily Proxy{tun_suffix}"),
                    "unconfigured" => "○ Exit Unconfigured".into(),
                    _ => "○ Core Stopped".into(),
                }
            } else {
                match gate.state.as_str() {
                    "open" => format!("● 出口已锁定{tun_suffix}"),
                    "tripped" => "● 已熔断拦截（严禁泄底）".into(),
                    "recovering" => "● 自动恢复复检中...".into(),
                    "verifying" => "● 正在校验出口...".into(),
                    "unconfigured" if core_running => format!("● 日常代理运行中{tun_suffix}"),
                    "unconfigured" => "○ 待配置静态出口".into(),
                    _ => "○ 内核已停止".into(),
                }
            };
            let relay = cfg.active_relay.as_deref().unwrap_or(if en { "No Relay" } else { "未选中转" });
            let ip = gate
                .pinned_ip
                .as_deref()
                .or(gate.observed_ip.as_deref())
                .unwrap_or(if en { "Unlocked" } else { "未锁定" });
            let route_text = if en {
                format!("{relay} → {ip}")
            } else {
                format!("{relay} → {ip}")
            };
            let tooltip = match gate.state.as_str() {
                "tripped" => {
                    let reason = gate.trip_reason.as_deref().unwrap_or(if en { "Exit blocked" } else { "出口异常已阻断" });
                    if en { format!("DuoVect · Tripped\n{reason}") } else { format!("DuoVect · 已熔断拦截\n{reason}") }
                }
                _ if !core_running => if en {
                    "DuoVect · Core Stopped".into()
                } else {
                    "DuoVect · 内核已停止".into()
                },
                _ => format!("DuoVect · {}\n{route_text}", state_label.trim_start_matches(['●', '○', ' '])),
            };

            let _ = inner.status_item.set_text(&state_label);
            let _ = inner.route_item.set_text(&route_text);
            let _ = inner.core_item.set_text(if core_running {
                if en { "■  Stop Two-Hop Guard" } else { "■  停止双跳护航" }
            } else if en {
                "▶  Start Two-Hop Guard"
            } else {
                "▶  启动双跳护航"
            });
            let sys_on = sysproxy::read_status(cfg.daily_port).matches_hopway;
            let _ = inner.sysproxy_item.set_text(if sys_on {
                if en { format!("✓  System Proxy (:{})", cfg.daily_port) } else { format!("✓  系统代理 (:{})", cfg.daily_port) }
            } else if en {
                "    System Proxy".into()
            } else {
                "    系统代理".into()
            });
            let _ = inner.tun_item.set_text(if cfg.tun_enabled {
                if tun_active {
                    if en { "✓  TUN Virtual NIC (Active)" } else { "✓  TUN 虚拟网卡（生效中）" }
                } else if en {
                    "✓  TUN Virtual NIC (Needs Admin)"
                } else {
                    "✓  TUN 虚拟网卡（需管理员权限）"
                }
            } else if en {
                "    TUN Virtual NIC"
            } else {
                "    TUN 虚拟网卡"
            });
            let _ = inner.probe_item.set_text(if en { "    Probe Exit IP Now" } else { "    立即复检出口 IP" });
            let mode_cur = match cfg.daily_mode.as_str() {
                "global" => if en { "Global" } else { "全局" },
                "direct" => if en { "Direct" } else { "直连" },
                _ => if en { "Rule" } else { "规则" },
            };
            let _ = inner.mode_submenu.set_text(if en {
                format!("    Outbound Mode ({mode_cur})")
            } else {
                format!("    出站模式（{mode_cur}）")
            });
            let _ = inner.mode_rule_item.set_text(if cfg.daily_mode == "rule" {
                if en { "●  Rule (CN Direct)" } else { "●  智能分流（国内直连）" }
            } else if en {
                "    Rule (CN Direct)"
            } else {
                "    智能分流（国内直连）"
            });
            let _ = inner.mode_global_item.set_text(if cfg.daily_mode == "global" {
                if en { "●  Global Static" } else { "●  全局静态" }
            } else if en {
                "    Global Static"
            } else {
                "    全局静态"
            });
            let _ = inner.mode_direct_item.set_text(if cfg.daily_mode == "direct" {
                if en { "●  Direct" } else { "●  直连" }
            } else if en {
                "    Direct"
            } else {
                "    直连"
            });

            // Sync top-6 Hop 1 relay submenu (starred + proven-good + active first)
            let _ = inner.relay_submenu.set_text(if en { "    Switch Hop 1 Relay" } else { "    切换中转节点" });
            let _ = inner.relay_auto_item.set_text(if en { "⚡  Auto Speed-Test & Pick Fastest" } else { "⚡  自动测速并切最快" });
            let mut ordered: Vec<String> = Vec::new();
            let all_names: Vec<String> = cfg.collect_relay_proxies().into_iter().map(|(n, _, _)| n).collect();
            if let Some(cur) = &cfg.active_relay {
                if all_names.contains(cur) { ordered.push(cur.clone()); }
            }
            for s in &cfg.fallback_pool {
                if all_names.contains(s) && !ordered.contains(s) { ordered.push(s.clone()); }
            }
            for g in &cfg.relay_good {
                if all_names.contains(g) && !ordered.contains(g) { ordered.push(g.clone()); }
            }
            for n in &all_names {
                if ordered.len() >= 6 { break; }
                if !ordered.contains(n) { ordered.push(n.clone()); }
            }
            ordered.truncate(6);
            if ordered != inner.last_relay_names {
                for (item, _) in inner.relay_items.drain(..) {
                    let _ = inner.relay_submenu.remove(&item);
                }
                let _ = inner.relay_submenu.remove(&inner.relay_sep);
                let _ = inner.relay_submenu.remove(&inner.relay_auto_item);
                for (idx, name) in ordered.iter().enumerate() {
                    let is_cur = cfg.active_relay.as_deref() == Some(name.as_str());
                    let is_star = cfg.fallback_pool.contains(name);
                    let prefix = if is_cur { "●  " } else if is_star { "★  " } else { "    " };
                    if let Ok(mi) = MenuItem::with_id(app, format!("tray_relay_{idx}"), format!("{prefix}{name}"), true, None::<&str>) {
                        let _ = inner.relay_submenu.append(&mi);
                        inner.relay_items.push((mi, name.clone()));
                    }
                }
                let _ = inner.relay_submenu.append(&inner.relay_sep);
                let _ = inner.relay_submenu.append(&inner.relay_auto_item);
                inner.last_relay_names = ordered;
            } else {
                for (item, name) in &inner.relay_items {
                    let is_cur = cfg.active_relay.as_deref() == Some(name.as_str());
                    let is_star = cfg.fallback_pool.contains(name);
                    let prefix = if is_cur { "●  " } else if is_star { "★  " } else { "    " };
                    let _ = item.set_text(format!("{prefix}{name}"));
                }
            }

            let _ = inner.ai_submenu.set_text(if en { "    AI Cage Quick Launch" } else { "    AI Cage 快捷启动" });
            let _ = inner.ai_term_item.set_text(if en { "    Protected AI Terminal" } else { "    受保护 AI 终端" });
            let _ = inner.copy_env_item.set_text(if en { "    Copy Terminal Proxy Env" } else { "    复制终端代理命令" });
            let _ = inner.main_item.set_text(if en { "    Open DuoVect" } else { "    打开 DuoVect 主界面" });
            let widget_visible = app
                .get_webview_window("widget")
                .and_then(|w| w.is_visible().ok())
                .unwrap_or(false);
            let _ = inner.widget_item.set_text(if widget_visible {
                if en { "    Hide Edge Widget" } else { "    隐藏贴边小组件" }
            } else if en {
                "    Show Edge Widget"
            } else {
                "    显示贴边小组件"
            });
            let ota_snap = app
                .try_state::<RuntimeState>()
                .map(|st| st.ota_state.lock().unwrap().clone())
                .unwrap_or_default();
            let ota_ver = ota_snap.info.as_ref().map(|i| i.latest_version.as_str()).unwrap_or("");
            let ota_label = match ota_snap.status.as_str() {
                "ready" if !ota_ver.is_empty() => if en {
                    format!("↻  Restart to Update (v{ota_ver})")
                } else {
                    format!("↻  重启更新至 v{ota_ver}")
                },
                "downloading" if !ota_ver.is_empty() => if en {
                    format!("↓  Downloading v{ota_ver}...")
                } else {
                    format!("↓  正在后台下载 v{ota_ver}...")
                },
                "available" if !ota_ver.is_empty() => if en {
                    format!("↓  Update Available (v{ota_ver})")
                } else {
                    format!("↓  发现新版本 v{ota_ver}")
                },
                _ => if en {
                    "    Check for Updates...".into()
                } else {
                    "    检查更新...".into()
                },
            };
            let _ = inner.ota_item.set_text(&ota_label);
            let _ = inner.quit_item.set_text(if en { "    Quit DuoVect" } else { "    退出 DuoVect" });
            if inner.last_visual != Some(visual_key) {
                let img = tray_icon::icon_for_state_styled(visual, taskbar_dark, tray_px);
                if inner.tray.set_icon(Some(img)).is_ok() {
                    inner.last_visual = Some(visual_key);
                }
            }
            if inner.last_tooltip != tooltip {
                if inner.tray.set_tooltip(Some(&tooltip)).is_ok() {
                    inner.last_tooltip = tooltip;
                }
            }
        }
    };
}

fn launched_ids(state: &RuntimeState) -> Vec<String> {
    let mut tracked = state.launched_cage_apps.lock().unwrap();
    tracked.retain_mut(launcher::TrackedCagedProcess::is_running);
    let mut ids: Vec<String> = tracked.iter().map(|p| p.app_id.clone()).collect();
    ids.sort();
    ids.dedup();
    ids
}

fn cleanup_on_exit(state: &RuntimeState) {
    if state.exit_cleaned.swap(true, Ordering::SeqCst) {
        return;
    }
    let mut tracked = {
        let mut g = state.launched_cage_apps.lock().unwrap();
        std::mem::take(&mut *g)
    };
    if !tracked.is_empty() {
        let names: Vec<String> = tracked.iter().map(|t| t.app_name.clone()).collect();
        let closed = launcher::terminate_caged_processes(&mut tracked);
        state.logger.append(
            "info",
            Some("cage"),
            format!("DuoVect 退出：已同步关闭 {closed} 个由 AI Cage 启动的应用（{}）", names.join("、")),
        );
    }
    state.mihomo.stop();
    let daily_port = state.config.lock().unwrap().daily_port;
    state.sysproxy.restore_on_exit();
    state.sysproxy.disable_if_pointing_to(daily_port);
    sysproxy::flush_system_dns();
    state.logger.append("info", Some("system"), "DuoVect 已退出，已停止内置 Mihomo 并恢复日常系统代理");
}

fn build_overview(app: &tauri::AppHandle, state: &RuntimeState) -> Result<AppOverview, String> {
    let dir = app_data_dir(app)?;
    let cfg = state.config.lock().unwrap().clone();
    let core = state.mihomo.status(&cfg, &dir);
    let gate = state.gatekeeper.snapshot();
    let system_proxy = sysproxy::read_status(cfg.daily_port);
    let detected = launcher::detect_environment(&cfg.caged_apps);
    update_tray(app, &cfg, &gate);
    let platform = if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
    .to_owned();
    let android_ai_apps = if cfg!(target_os = "android") {
        android_bridge::list_installed_ai_apps(&cfg.android_ai_packages)
    } else {
        Vec::new()
    };
    let tun_check = diagnostics::check_tun_effective(&cfg, core.running);
    let ota = state.ota_state.lock().unwrap().clone();
    Ok(AppOverview {
        app_version: updater::current_version().to_owned(),
        platform,
        android_ai_apps,
        store: cfg.to_view(),
        core,
        gate,
        system_proxy,
        detected,
        launched_cage_app_ids: launched_ids(state),
        verge_import_available: migrate::has_verge_config(),
        is_elevated: firewall::is_elevated(),
        launch_at_login: sysproxy::read_launch_at_login(),
        elevated_service_task: sysproxy::read_elevated_service_task(),
        tun_check,
        ota,
    })
}

fn emit_overview(app: &tauri::AppHandle, state: &RuntimeState) {
    if let Ok(ov) = build_overview(app, state) {
        let _ = app.emit("hopway:overview", ov);
    }
}

// ---------------- Tauri Commands ----------------

#[tauri::command]
async fn get_overview(app: tauri::AppHandle) -> Result<AppOverview, String> {
    tauri::async_runtime::spawn_blocking(move || build_overview(&app, &app.state::<RuntimeState>()))
        .await
        .map_err(|_| "读取系统状态失败")?
}

#[tauri::command]
async fn list_firewall_rules() -> Result<Vec<firewall::FirewallRuleInfo>, String> {
    tauri::async_runtime::spawn_blocking(firewall::list_rules)
        .await
        .map_err(|_| "读取防火墙规则失败")?
}

#[tauri::command]
async fn import_from_clash_verge(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let (summary, cfg_clone) = {
        let mut cfg = state.config.lock().unwrap();
        let summary = migrate::import_from_verge(&mut cfg)?;
        store::save(&path, &cfg)?;
        (summary, cfg.clone())
    };
    state.gatekeeper.push_log(
        "ok",
        format!(
            "已从 Clash Verge 只读导入：{} 个订阅（{} 个中转节点）、{} 个静态出口节点（已 DPAPI 加密）",
            summary.relay_subs_imported, summary.relay_nodes_imported, summary.exit_nodes_imported
        ),
    );
    let mihomo = Arc::clone(&state.mihomo);
    let c = cfg_clone.clone();
    let d = dir.clone();
    match tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await {
        Ok(Ok(_)) => {
            state.gatekeeper.push_log("ok", "内置 Mihomo 已加载导入的两跳配置，正在校验锁定出口 IP...");
        }
        Ok(Err(e)) => {
            state.gatekeeper.push_log("warn", format!("配置已导入，但自动启动内核失败：{e}"));
        }
        Err(_) => {}
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn save_subscription(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    input: store::SubscriptionInput,
) -> Result<AppOverview, String> {
    let daily_port = {
        let cfg = state.config.lock().unwrap();
        state.mihomo.is_running().then_some(cfg.daily_port)
    };
    let should_fetch = !input.url.trim().is_empty();
    let has_raw = !input.raw_content.trim().is_empty();
    let (proxies, sub_info) = if should_fetch {
        let url_clone = input.url.clone();
        let prefer_proxy = input.use_proxy.unwrap_or(false);
        let ua_clone = input.user_agent.clone();
        let fetched = tauri::async_runtime::spawn_blocking(move || {
            store::fetch_subscription_smart(&url_clone, prefer_proxy, daily_port, ua_clone.as_deref())
        })
        .await
        .map_err(|_| "下载订阅失败")??;
        (fetched.proxies, fetched.sub_info)
    } else if has_raw {
        let parsed = store::parse_subscription(input.raw_content.as_bytes())?;
        (parsed, None)
    } else {
        (Vec::new(), None)
    };

    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let count = proxies.len();
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.upsert_subscription_ex(
            &input.hop,
            input.id,
            input.name.clone(),
            input.url,
            proxies,
            input.source_kind,
            input.auto_update_hours,
            input.use_proxy,
            input.user_agent,
            sub_info,
        )?;
        store::save(&path, &cfg)?;
        cfg.clone()
    };

    let count_note = if count > 0 { format!("（{count} 个节点）") } else { String::new() };
    state.gatekeeper.push_log("ok", format!("已保存{}订阅「{}」{count_note}", if input.hop == "relay" { "中转" } else { "出口" }, input.name));
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let d = dir.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn refresh_subscription(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    hop: String,
    id: String,
) -> Result<AppOverview, String> {
    let (url, name, use_proxy, user_agent, daily_port) = {
        let cfg = state.config.lock().unwrap();
        let list = if hop == "relay" { &cfg.relay_subscriptions } else { &cfg.exit_subscriptions };
        let sub = list.iter().find(|s| s.id == id).ok_or("订阅不存在")?;
        if sub.url.trim().is_empty() {
            return Err("该配置为本地/文本导入，无远程订阅链接可刷新".into());
        }
        (
            sub.url.clone(),
            sub.name.clone(),
            sub.use_proxy,
            sub.user_agent.clone(),
            state.mihomo.is_running().then_some(cfg.daily_port),
        )
    };

    let fetched = tauri::async_runtime::spawn_blocking(move || {
        store::fetch_subscription_smart(&url, use_proxy, daily_port, user_agent.as_deref())
    })
    .await
    .map_err(|_| "刷新订阅失败")??;

    let count = fetched.proxies.len();
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.upsert_subscription_ex(&hop, Some(id), name.clone(), String::new(), fetched.proxies, None, None, None, None, fetched.sub_info)?;
        cfg.reconcile_selections();
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    state.gatekeeper.push_log("ok", format!("已刷新订阅「{name}」（{count} 个节点）"));
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let d = dir.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn refresh_all_subscriptions(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<AppOverview, String> {
    let (targets, daily_port) = {
        let cfg = state.config.lock().unwrap();
        let mut list: Vec<(String, String, String, String, bool, Option<String>)> = Vec::new();
        for s in &cfg.relay_subscriptions {
            if s.enabled && !s.url.trim().is_empty() {
                list.push(("relay".into(), s.id.clone(), s.name.clone(), s.url.clone(), s.use_proxy, s.user_agent.clone()));
            }
        }
        for s in &cfg.exit_subscriptions {
            if s.enabled && !s.url.trim().is_empty() {
                list.push(("exit".into(), s.id.clone(), s.name.clone(), s.url.clone(), s.use_proxy, s.user_agent.clone()));
            }
        }
        (list, state.mihomo.is_running().then_some(cfg.daily_port))
    };

    if targets.is_empty() {
        return Err("没有可刷新的远程 URL 订阅".into());
    }

    let mut updated_subs = 0usize;
    let mut total_nodes = 0usize;
    let mut failed_names: Vec<String> = Vec::new();
    let mut results: Vec<(String, String, String, store::FetchedSubscription)> = Vec::new();

    for (hop, id, name, url, use_proxy, ua) in targets {
        let res = tauri::async_runtime::spawn_blocking(move || {
            store::fetch_subscription_smart(&url, use_proxy, daily_port, ua.as_deref())
        })
        .await;
        match res {
            Ok(Ok(fetched)) => {
                updated_subs += 1;
                total_nodes += fetched.proxies.len();
                results.push((hop, id, name, fetched));
            }
            _ => failed_names.push(name),
        }
    }

    if updated_subs == 0 {
        return Err(format!("全部订阅刷新失败：{}", failed_names.join("、")));
    }

    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        for (hop, id, name, fetched) in results {
            let _ = cfg.upsert_subscription_ex(&hop, Some(id), name, String::new(), fetched.proxies, None, None, None, None, fetched.sub_info);
        }
        cfg.reconcile_selections();
        store::save(&path, &cfg)?;
        cfg.clone()
    };

    let fail_note = if failed_names.is_empty() {
        String::new()
    } else {
        format!("，{} 失败", failed_names.join("、"))
    };
    state.gatekeeper.push_log("ok", format!("已批量刷新 {updated_subs} 个订阅（共 {total_nodes} 个节点{fail_note}）"));
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let d = dir.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn toggle_subscription_enabled(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    hop: String,
    id: String,
    enabled: bool,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.toggle_subscription_enabled(&hop, &id, enabled)?;
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn delete_subscription(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    hop: String,
    id: String,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.remove_subscription(&hop, &id)?;
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    state.gatekeeper.push_log("info", "已删除订阅并重新整理节点列表");
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn save_custom_proxy(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    input: store::CustomProxyInput,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let hop_label = if input.hop == "relay" { "中转节点" } else { "静态出口节点" };
    let node_label = input.name.clone();
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        let entry_id = cfg.upsert_custom_proxy(&input)?;
        if input.hop == "exit" {
            cfg.active_exit_ref = Some(format!("custom:{entry_id}"));
        }
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    state.gatekeeper.push_log("ok", format!("已保存{hop_label}「{node_label}」（凭证已 DPAPI 加密）"));
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn delete_custom_proxy(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    hop: String,
    id: String,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.remove_custom_proxy(&hop, &id)?;
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn select_relay(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    relay_name: String,
) -> Result<AppOverview, String> {
    let path = config_file(&app)?;
    let fallback_enabled = {
        let mut cfg = state.config.lock().unwrap();
        cfg.active_relay = Some(relay_name.clone());
        store::save(&path, &cfg)?;
        cfg.fallback_enabled
    };
    // Instant hot-swap via Mihomo REST API without restarting core; exit IP stays pinned!
    if state.mihomo.is_running() {
        state.mihomo.hot_swap_relay(&relay_name, false).await?;
        if fallback_enabled {
            // Keep manual choice immediate; user can keep fallback enabled for failure recovery
            let _ = state.mihomo.set_fallback_mode(false).await;
        }
    }
    state.gatekeeper.push_log("info", format!("热切换中转节点 → {relay_name}（出口 IP 保持锁定，正在复检）"));
    state.gatekeeper.trigger_probe();
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn toggle_fallback_star(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    relay_name: String,
) -> Result<AppOverview, String> {
    let path = config_file(&app)?;
    {
        let mut cfg = state.config.lock().unwrap();
        if let Some(pos) = cfg.fallback_pool.iter().position(|n| n == &relay_name) {
            cfg.fallback_pool.remove(pos);
        } else {
            cfg.fallback_pool.push(relay_name);
        }
        store::save(&path, &cfg)?;
    }
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn select_exit(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    exit_ref: String,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        cfg.active_exit_ref = Some(exit_ref);
        cfg.pinned_exit_ip = None; // reset manual override so new exit's IP auto-pins
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
            .await
            .map_err(|_| "重载内核失败")??;
    }
    state.gatekeeper.push_log("info", "已切换静态出口落地节点，正在重新校验锁定 IP");
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn update_settings(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    patch: store::SettingsPatch,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let mut need_restart = false;
    let mut fallback_changed = None;

    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        if let Some(mode) = patch.daily_mode {
            if ["rule", "global", "direct"].contains(&mode.as_str()) && cfg.daily_mode != mode {
                cfg.daily_mode = mode;
                need_restart = true;
            }
        }
        if let Some(hmode) = patch.hop_mode {
            if ["dual", "single_relay", "single_exit"].contains(&hmode.as_str()) && cfg.hop_mode != hmode {
                cfg.hop_mode = hmode;
                need_restart = true;
            }
        }
        if let Some(tun) = patch.tun_enabled {
            if cfg.tun_enabled != tun {
                cfg.tun_enabled = tun;
                need_restart = true;
                diagnostics::invalidate_tun_check_cache();
            }
        }
        if let Some(fb) = patch.fallback_enabled {
            if cfg.fallback_enabled != fb {
                cfg.fallback_enabled = fb;
                fallback_changed = Some(fb);
            }
        }
        if let Some(arf) = patch.auto_refresh_on_fail {
            if cfg.auto_refresh_on_fail != arf {
                cfg.auto_refresh_on_fail = arf;
                state.gatekeeper.push_log(
                    "info",
                    if arf { "已开启断连自动刷新订阅并测速优选" } else { "已关闭断连自动刷新订阅并测速优选" },
                );
            }
        }
        if let Some(secs) = patch.probe_interval_secs {
            cfg.probe_interval_secs = secs.clamp(5, 120);
        }
        if let Some(th) = patch.recovery_threshold {
            cfg.recovery_threshold = th.clamp(1, 5);
        }
        if patch.clear_pinned_exit_ip == Some(true) {
            cfg.pinned_exit_ip = None;
        } else if let Some(ip) = patch.pinned_exit_ip {
            let trimmed = ip.trim();
            if trimmed.is_empty() {
                cfg.pinned_exit_ip = None;
            } else {
                trimmed.parse::<IpAddr>().map_err(|_| "请输入有效的 IPv4/IPv6 地址")?;
                cfg.pinned_exit_ip = Some(trimmed.to_owned());
            }
        }
        if let Some(rules) = patch.custom_daily_rules {
            cfg.custom_daily_rules = rules;
            need_restart = true;
        }
        if let Some(theme) = patch.theme {
            if theme == "dark" || theme == "light" {
                cfg.theme = theme;
            }
        }
        if let Some(port) = patch.daily_port {
            if port >= 1024 && port != cfg.daily_port {
                cfg.daily_port = port;
                need_restart = true;
            }
        }
        if let Some(v) = patch.auto_start_core {
            cfg.auto_start_core = v;
        }
        if let Some(v) = patch.start_minimized {
            cfg.start_minimized = v;
        }
        if let Some(v) = patch.show_widget_on_start {
            cfg.show_widget_on_start = v;
        }
        if let Some(mode) = patch.android_vpn_mode {
            if ["ai_only", "global"].contains(&mode.as_str()) && cfg.android_vpn_mode != mode {
                cfg.android_vpn_mode = mode;
                need_restart = true;
            }
        }
        if let Some(pkgs) = patch.android_ai_packages {
            let cleaned: Vec<String> = pkgs
                .into_iter()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty() && !s.contains('\n') && !s.contains(','))
                .collect();
            if cfg.android_ai_packages != cleaned {
                cfg.android_ai_packages = cleaned;
                if cfg.android_vpn_mode == "ai_only" {
                    need_restart = true;
                }
            }
        }
        if let Some(pkgs) = patch.android_bypass_packages {
            let cleaned: Vec<String> = pkgs
                .into_iter()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty() && !s.contains('\n') && !s.contains(','))
                .collect();
            if cfg.android_bypass_packages != cleaned {
                cfg.android_bypass_packages = cleaned;
                if cfg.android_vpn_mode == "global" {
                    need_restart = true;
                }
            }
        }
        if let Some(v) = patch.auto_check_update {
            cfg.auto_check_update = v;
        }
        if let Some(url) = patch.update_manifest_url {
            cfg.update_manifest_url = url.trim().to_owned();
        }
        if let Some(lang) = patch.ui_language {
            let norm = lang.trim().to_ascii_lowercase();
            if ["auto", "zh", "en"].contains(&norm.as_str()) {
                cfg.ui_language = norm;
            }
        }
        if let Some(pm) = patch.android_power_mode {
            let norm = pm.trim().to_ascii_lowercase();
            if ["standard", "saver"].contains(&norm.as_str()) {
                cfg.android_power_mode = norm;
            }
        }
        if let Some(v) = patch.lightweight_mode {
            cfg.lightweight_mode = v;
        }
        if let Some(url) = patch.webdav_url {
            cfg.webdav_url = url.trim().to_owned();
        }
        if let Some(u) = patch.webdav_username {
            cfg.webdav_username = u.trim().to_owned();
        }
        if let Some(p) = patch.webdav_password {
            // Leave empty in UI to keep existing saved password
            if !p.is_empty() {
                cfg.webdav_password = p;
            }
        }
        if let Some(rp) = patch.webdav_path {
            let trimmed = rp.trim();
            cfg.webdav_path = if trimmed.is_empty() {
                "duovect-sync.dat".into()
            } else {
                trimmed.to_owned()
            };
        }
        if let Some(ak) = patch.volcengine_ak {
            let trimmed = ak.trim();
            if !trimmed.is_empty() {
                cfg.volcengine_ak = trimmed.to_owned();
                state.ai_quota_cache.clear();
            }
        }
        if let Some(sk) = patch.volcengine_sk {
            let trimmed = sk.trim();
            if !trimmed.is_empty() {
                cfg.volcengine_sk = trimmed.to_owned();
                state.ai_quota_cache.clear();
            }
        }
        store::save(&path, &cfg)?;
        cfg.clone()
    };

    if let Some(fb) = fallback_changed {
        let _ = state.mihomo.set_fallback_mode(fb).await;
        state.gatekeeper.push_log("info", if fb { "已开启中转故障自动转移" } else { "已切为手动固定中转" });
    }
    if need_restart && state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
            .await
            .map_err(|_| "重载内核失败")??;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn start_core(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let cfg = state.config.lock().unwrap().clone();
    let mihomo = Arc::clone(&state.mihomo);
    let c = cfg.clone();
    tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
        .await
        .map_err(|_| "启动内核失败")??;
    if cfg.system_proxy_enabled {
        let _ = state.sysproxy.set_enabled(true, cfg.daily_port);
    }
    diagnostics::invalidate_tun_check_cache();
    let tun_note = if cfg.tun_enabled && firewall::is_elevated() { " + TUN 虚拟网卡" } else { "" };
    state.gatekeeper.push_log("ok", format!("内置 Mihomo 启动成功{tun_note}（日常 :{} / Net Cage 上游 :{}）", cfg.daily_port, cfg.mihomo_cage_port));
    sync_watchdog(&state, &cfg);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn stop_core(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<AppOverview, String> {
    state.mihomo.stop();
    diagnostics::invalidate_tun_check_cache();
    let cfg = state.config.lock().unwrap().clone();
    // Cleanly restore & clear any stale system proxy pointing at dead daily_port, and flush TUN Fake-IP DNS cache.
    state.sysproxy.restore_on_exit();
    state.sysproxy.disable_if_pointing_to(cfg.daily_port);
    sysproxy::flush_system_dns();
    sync_watchdog(&state, &cfg);
    state.gatekeeper.push_log("warn", "内置 Mihomo 已停止，已关闭系统代理并刷新 DNS 缓存");
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn download_core(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let proxy = state.mihomo.is_running().then(|| state.config.lock().unwrap().daily_port);
    let saved = tauri::async_runtime::spawn_blocking(move || mihomo_core::download_official_mihomo(&dir, proxy))
        .await
        .map_err(|_| "下载 Mihomo 内核失败")??;
    state.gatekeeper.push_log("ok", format!("已下载官方开源 Mihomo 内核：{}", saved.display()));
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn download_geodata(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let proxy = state.mihomo.is_running().then(|| state.config.lock().unwrap().daily_port);
    let files = tauri::async_runtime::spawn_blocking(move || mihomo_core::download_mrs_geodata(&dir, proxy))
        .await
        .map_err(|_| "下载 MRS 规则集失败")??;
    state.gatekeeper.push_log("ok", format!("已更新 Geodata MRS 规则集：{}", files.join(", ")));
    if state.mihomo.is_running() {
        let cfg = state.config.lock().unwrap().clone();
        let mihomo = Arc::clone(&state.mihomo);
        let d = app_data_dir(&app)?;
        tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&cfg, &d))
            .await
            .map_err(|_| "重载内核失败")??;
    }
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RelayDelayEvent {
    name: String,
    delay: i64,
}

#[tauri::command]
async fn test_single_relay_delay(state: State<'_, RuntimeState>, relay_name: String) -> Result<Option<u64>, String> {
    Ok(state.mihomo.test_single_relay_delay(&relay_name).await)
}

#[tauri::command]
async fn test_relay_delays(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<HashMap<String, Option<u64>>, String> {
    let names: Vec<String> = state
        .config
        .lock()
        .unwrap()
        .collect_relay_proxies()
        .into_iter()
        .map(|(n, _, _)| n)
        .collect();
    let total = names.len();
    let app_emit = app.clone();
    let results = state
        .mihomo
        .test_relay_delays_streaming(names, move |name, delay| {
            let _ = app_emit.emit(
                "hopway:relay-delay",
                RelayDelayEvent {
                    name: name.to_owned(),
                    delay: delay.map(|v| v as i64).unwrap_or(-1),
                },
            );
        })
        .await;
    let reachable: Vec<u64> = results.values().filter_map(|v| *v).collect();
    let fastest = reachable.iter().min().copied();
    let summary = match fastest {
        Some(ms) => format!("中转节点测速完成：{}/{total} 节点可达，最低延迟 {ms} ms", reachable.len()),
        None => format!("中转节点测速完成：0/{total} 节点可达"),
    };
    state.logger.append(if fastest.is_some() { "info" } else { "warn" }, Some("proxy"), summary);
    Ok(results)
}

#[tauri::command]
fn get_logs(state: State<'_, RuntimeState>) -> logger::LogsSnapshot {
    state.logger.snapshot()
}

#[tauri::command]
fn clear_logs(state: State<'_, RuntimeState>) -> Result<logger::LogsSnapshot, String> {
    state.logger.clear()?;
    state.logger.append("info", Some("system"), "用户已手动清空历史日志");
    Ok(state.logger.snapshot())
}

#[tauri::command]
fn open_logs_folder(state: State<'_, RuntimeState>) -> Result<(), String> {
    state.logger.open_folder()
}

#[tauri::command]
fn set_launch_at_login(app: tauri::AppHandle, state: State<'_, RuntimeState>, enabled: bool) -> Result<AppOverview, String> {
    let actual = sysproxy::set_launch_at_login(enabled)?;
    state.gatekeeper.push_log("info", if actual { "已开启开机自启" } else { "已关闭开机自启" });
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
fn set_system_proxy(app: tauri::AppHandle, state: State<'_, RuntimeState>, enabled: bool) -> Result<AppOverview, String> {
    let path = config_file(&app)?;
    let port = {
        let mut cfg = state.config.lock().unwrap();
        cfg.system_proxy_enabled = enabled;
        let _ = store::save(&path, &cfg);
        cfg.daily_port
    };
    state.sysproxy.set_enabled(enabled, port)?;
    state.gatekeeper.push_log(
        "info",
        if enabled {
            format!("已开启 Windows 日常系统代理（127.0.0.1:{port}，国内直连）；Net Cage 独立运行")
        } else {
            "已关闭 Windows 日常系统代理；Net Cage 依然独立锁死运行".into()
        },
    );
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
fn probe_now(state: State<'_, RuntimeState>) -> Result<gatekeeper::GatekeeperSnapshot, String> {
    state.gatekeeper.trigger_probe();
    Ok(state.gatekeeper.snapshot())
}

#[tauri::command]
fn drill_trip(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<gatekeeper::GatekeeperSnapshot, String> {
    state.gatekeeper.trigger_drill_trip();
    emit_overview(&app, &state);
    Ok(state.gatekeeper.snapshot())
}

#[tauri::command]
async fn save_caged_app(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    entry: store::CagedAppConfig,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let is_ai = entry.is_ai_app();
    let cfg_clone = {
        let mut cfg = state.config.lock().unwrap();
        if let Some(existing) = cfg.caged_apps.iter_mut().find(|a| a.id == entry.id) {
            *existing = entry.clone();
        } else {
            let mut item = entry.clone();
            if item.id.trim().is_empty() {
                item.id = format!("app-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
            }
            cfg.caged_apps.push(item);
        }
        store::save(&path, &cfg)?;
        cfg.clone()
    };
    if is_ai && state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    state.gatekeeper.push_log("info", format!("已更新 Net Cage 软件配置「{}」", entry.name));
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn remove_caged_app(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    app_id: String,
) -> Result<AppOverview, String> {
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let (was_ai, cfg_clone) = {
        let mut cfg = state.config.lock().unwrap();
        let was_ai = cfg.caged_apps.iter().any(|a| a.id == app_id && a.is_ai_app());
        cfg.caged_apps.retain(|a| a.id != app_id);
        store::save(&path, &cfg)?;
        (was_ai, cfg.clone())
    };
    if was_ai && state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
    }
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn apply_firewall_lock(state: State<'_, RuntimeState>, app_id: String) -> Result<(), String> {
    let (target, port) = {
        let cfg = state.config.lock().unwrap();
        let target = cfg.caged_apps.iter().find(|a| a.id == app_id).ok_or("找不到该程序")?;
        if !target.supports_firewall_lock() {
            return Err("只有进程保护中的自定义程序可以设置防火墙规则".into());
        }
        (target.clone(), cfg.cage_port)
    };
    let exe = launcher::resolve_launch_exe(&target)?;
    let name = target.name.clone();
    tauri::async_runtime::spawn_blocking(move || firewall::apply_app_lock(&target.id, &target.name, &[exe], port))
        .await
        .map_err(|_| "写入防火墙规则失败")??;
    state.gatekeeper.push_log("ok", format!("已为「{name}」设置进程保护防火墙规则"));
    Ok(())
}

#[tauri::command]
async fn remove_firewall_lock(state: State<'_, RuntimeState>, app_id: String) -> Result<(), String> {
    let id = app_id.clone();
    tauri::async_runtime::spawn_blocking(move || firewall::remove_app_locks(&[&id]))
        .await
        .map_err(|_| "移除防火墙规则失败")??;
    state.gatekeeper.push_log("info", format!("已解除软件 {app_id} 的防火墙规则"));
    Ok(())
}

#[tauri::command]
async fn remove_legacy_ai_locks(state: State<'_, RuntimeState>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| firewall::remove_app_locks(store::BUILTIN_AI_IDS))
        .await
        .map_err(|_| "还原旧版 AI Cage 规则失败")??;
    state.gatekeeper.push_log("info", "已还原旧版 AI Cage 防火墙规则");
    Ok(())
}

#[tauri::command]
async fn clear_all_firewall_locks(state: State<'_, RuntimeState>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(firewall::clear_all_locks)
        .await
        .map_err(|_| "清理防火墙规则失败")??;
    state.gatekeeper.push_log("info", "已清理 DuoVect 的进程保护防火墙规则");
    Ok(())
}

struct OtaBusyGuard<'a>(&'a AtomicBool);
impl Drop for OtaBusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

async fn run_ota_check_and_prefetch(
    app: &tauri::AppHandle,
    st: &RuntimeState,
    auto_download: bool,
) -> Result<updater::UpdateCheckResult, String> {
    if st.ota_busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        if let Some(existing) = st.ota_state.lock().unwrap().info.clone() {
            return Ok(existing);
        }
        return Err("正在检查更新中".into());
    }
    let _busy_guard = OtaBusyGuard(&st.ota_busy);

    let (manifest_url, proxy_port) = {
        let cfg = st.config.lock().unwrap();
        let dp = st.mihomo.is_running().then_some(cfg.daily_port);
        (cfg.update_manifest_url.clone(), dp)
    };
    {
        let mut ota = st.ota_state.lock().unwrap();
        ota.status = "checking".into();
        ota.last_error = None;
    }
    emit_overview(app, st);

    let check_res = tauri::async_runtime::spawn_blocking(move || {
        updater::check_for_update(&manifest_url, proxy_port)
    })
    .await
    .map_err(|_| "检查更新任务异常终止".to_owned())
    .and_then(|r| r);

    let res = match check_res {
        Ok(r) => r,
        Err(e) => {
            {
                let mut ota = st.ota_state.lock().unwrap();
                ota.status = "error".into();
                ota.last_error = Some(e.clone());
                ota.last_checked_at = Some(store::now_unix());
            }
            emit_overview(app, st);
            return Err(e);
        }
    };

    if !res.has_update {
        {
            let mut ota = st.ota_state.lock().unwrap();
            ota.status = "up_to_date".into();
            ota.info = Some(res.clone());
            ota.ready_path = None;
            ota.last_checked_at = Some(store::now_unix());
            ota.last_error = None;
        }
        emit_overview(app, st);
        return Ok(res);
    }

    let already_ready = {
        let ota = st.ota_state.lock().unwrap();
        ota.status == "ready"
            && ota.info.as_ref().map(|i| i.latest_version == res.latest_version).unwrap_or(false)
            && ota.ready_path.as_deref().map(|p| std::path::Path::new(p).is_file()).unwrap_or(false)
    };
    if already_ready {
        {
            let mut ota = st.ota_state.lock().unwrap();
            ota.last_checked_at = Some(store::now_unix());
            ota.info = Some(res.clone());
        }
        emit_overview(app, st);
        return Ok(res);
    }

    {
        let mut ota = st.ota_state.lock().unwrap();
        ota.status = "available".into();
        ota.info = Some(res.clone());
        ota.ready_path = None;
        ota.last_checked_at = Some(store::now_unix());
        ota.last_error = None;
    }
    st.gatekeeper.push_log(
        "info",
        format!("发现 DuoVect 新版本 v{}（当前 v{}）", res.latest_version, res.current_version),
    );
    let _ = app.emit("hopway:ota-available", res.clone());
    emit_overview(app, st);

    #[cfg(not(target_os = "android"))]
    if auto_download {
        if let (Some(url), Ok(dir)) = (res.download_url.clone(), app_data_dir(app)) {
            let expected_sha = res.sha256.clone();
            let expected_size = res.size;
            {
                let mut ota = st.ota_state.lock().unwrap();
                ota.status = "downloading".into();
            }
            emit_overview(app, st);

            let app_ev = app.clone();
            let dl = tauri::async_runtime::spawn_blocking(move || {
                updater::download_and_verify_update_with_progress(
                    &url,
                    &expected_sha,
                    expected_size,
                    &dir,
                    proxy_port,
                    move |prog| {
                        let _ = app_ev.emit("hopway:ota-progress", prog);
                    },
                )
            })
            .await;

            match dl {
                Ok(Ok(path)) => {
                    {
                        let mut ota = st.ota_state.lock().unwrap();
                        ota.status = "ready".into();
                        ota.ready_path = Some(path.to_string_lossy().into_owned());
                    }
                    st.gatekeeper.push_log(
                        "ok",
                        format!("DuoVect v{} 已在后台下载并通过 SHA-256 校验，随时可重启更新", res.latest_version),
                    );
                    let _ = app.emit("hopway:ota-available", res.clone());
                    emit_overview(app, st);
                }
                _ => {
                    let mut ota = st.ota_state.lock().unwrap();
                    ota.status = "available".into();
                    emit_overview(app, st);
                }
            }
        }
    }
    #[cfg(target_os = "android")]
    let _ = auto_download;

    Ok(res)
}

#[tauri::command]
async fn check_update(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<updater::UpdateCheckResult, String> {
    run_ota_check_and_prefetch(&app, &state, false).await
}

#[tauri::command]
fn maybe_background_check_update(app: tauri::AppHandle, state: State<'_, RuntimeState>) {
    let should_run = {
        let cfg = state.config.lock().unwrap();
        if !cfg.auto_check_update || state.ota_busy.load(Ordering::SeqCst) {
            false
        } else {
            let last = state.ota_state.lock().unwrap().last_checked_at;
            last.map(|ts| store::now_unix().saturating_sub(ts) >= 1800).unwrap_or(true)
        }
    };
    if !should_run {
        return;
    }
    let app_c = app.clone();
    tauri::async_runtime::spawn(async move {
        let Some(st) = app_c.try_state::<RuntimeState>() else { return };
        let _ = run_ota_check_and_prefetch(&app_c, &st, true).await;
    });
}

fn apply_verified_update_path(app: &tauri::AppHandle, state: &RuntimeState, path: &std::path::Path) -> Result<String, String> {
    state.gatekeeper.push_log("ok", "更新包 SHA-256 校验通过，正在准备安装升级...");
    let should_exit = updater::apply_downloaded_update(path)?;
    if should_exit {
        cleanup_on_exit(state);
        let exit_app = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(260)).await;
            exit_app.exit(0);
        });
        Ok("更新包已校验完成，DuoVect 正在自动替换并重启...".into())
    } else {
        Ok("已校验并调起系统安装器，请在弹窗中点击「更新」完成升级".into())
    }
}

#[tauri::command]
async fn apply_ready_update(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<String, String> {
    let (ready_path, expected_sha) = {
        let ota = state.ota_state.lock().unwrap();
        let p = ota.ready_path.clone().ok_or("暂无已下载就绪的更新包")?;
        let sha = ota.info.as_ref().map(|i| i.sha256.clone()).unwrap_or_default();
        (PathBuf::from(p), sha)
    };
    if !ready_path.is_file() {
        let mut ota = state.ota_state.lock().unwrap();
        ota.ready_path = None;
        ota.status = "available".into();
        return Err("已预下载的更新包已不存在，请重新下载".into());
    }
    let expected = expected_sha.trim().to_ascii_lowercase();
    if !expected.is_empty() {
        let path_c = ready_path.clone();
        let actual = tauri::async_runtime::spawn_blocking(move || updater::compute_file_sha256(&path_c))
            .await
            .map_err(|_| "校验更新包失败")??;
        if actual != expected {
            let _ = std::fs::remove_file(&ready_path);
            let mut ota = state.ota_state.lock().unwrap();
            ota.ready_path = None;
            ota.status = "available".into();
            return Err("更新包 SHA-256 校验未通过，请重新下载".into());
        }
    }
    apply_verified_update_path(&app, &state, &ready_path)
}

#[tauri::command]
async fn download_and_install_update(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    url: String,
    sha256: String,
) -> Result<String, String> {
    // Fast-path: reuse already pre-downloaded & verified package when SHA-256 matches
    let cached_ready = {
        let ota = state.ota_state.lock().unwrap();
        let matches = ota.info.as_ref().map(|i| i.sha256.eq_ignore_ascii_case(sha256.trim())).unwrap_or(false);
        if matches {
            ota.ready_path.clone().map(PathBuf::from).filter(|p| p.is_file())
        } else {
            None
        }
    };
    if let Some(ready_path) = cached_ready {
        let expected = sha256.trim().to_ascii_lowercase();
        let valid = if expected.is_empty() {
            true
        } else {
            let p_c = ready_path.clone();
            tauri::async_runtime::spawn_blocking(move || updater::compute_file_sha256(&p_c))
                .await
                .ok()
                .and_then(Result::ok)
                .map(|actual| actual == expected)
                .unwrap_or(false)
        };
        if valid {
            return apply_verified_update_path(&app, &state, &ready_path);
        }
    }

    let dir = app_data_dir(&app)?;
    let (proxy_port, expected_size) = {
        let cfg = state.config.lock().unwrap();
        let ota = state.ota_state.lock().unwrap();
        (
            state.mihomo.is_running().then_some(cfg.daily_port),
            ota.info.as_ref().map(|i| i.size).unwrap_or(0),
        )
    };
    {
        let mut ota = state.ota_state.lock().unwrap();
        ota.status = "downloading".into();
    }
    emit_overview(&app, &state);
    state.gatekeeper.push_log("info", format!("正在下载 DuoVect OTA 更新包：{url}"));
    let app_ev = app.clone();
    let dl = tauri::async_runtime::spawn_blocking(move || {
        updater::download_and_verify_update_with_progress(
            &url,
            &sha256,
            expected_size,
            &dir,
            proxy_port,
            move |prog| {
                let _ = app_ev.emit("hopway:ota-progress", prog);
            },
        )
    })
    .await
    .map_err(|_| "下载更新任务异常终止")?;
    let downloaded = match dl {
        Ok(p) => p,
        Err(e) => {
            {
                let mut ota = state.ota_state.lock().unwrap();
                ota.status = "available".into();
                ota.last_error = Some(e.clone());
            }
            emit_overview(&app, &state);
            return Err(e);
        }
    };

    apply_verified_update_path(&app, &state, &downloaded)
}

#[tauri::command]
async fn import_portable_seed(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    bytes_base64: String,
) -> Result<AppOverview, String> {
    use base64::Engine;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(bytes_base64.trim())
        .map_err(|_| "配置种子编码无效")?;
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let cfg_clone = {
        let seeded = store::decode_and_apply_portable_seed(&raw, &dir, &path)?;
        let mut cfg = state.config.lock().unwrap();
        *cfg = seeded;
        cfg.clone()
    };
    state.gatekeeper.push_log(
        "ok",
        format!(
            "已导入便携配置种子：{} 个中转节点、{} 个静态出口候选",
            cfg_clone.collect_relay_proxies().len(),
            cfg_clone.collect_exit_candidates().len()
        ),
    );
    if state.mihomo.is_running() {
        let mihomo = Arc::clone(&state.mihomo);
        let c = cfg_clone.clone();
        let d = dir.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &d)).await;
    }
    sync_watchdog(&state, &cfg_clone);
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn launch_android_ai_app(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    package_name: String,
) -> Result<String, String> {
    if !state.mihomo.is_running() {
        let msg = "环境预检未通过：VPN 内核未运行，请先开启护航".to_string();
        state.gatekeeper.push_log("err", &msg);
        emit_overview(&app, &state);
        return Err(msg);
    }
    if !state.gatekeeper.is_open() {
        let msg = "环境预检未通过：出口 IP 尚未锁定放行，严禁打开 AI 应用".to_string();
        state.gatekeeper.push_log("err", &msg);
        emit_overview(&app, &state);
        return Err(msg);
    }
    let pkg = package_name.trim().to_owned();
    let label = android_bridge::default_label_for_package(&pkg).to_owned();
    let pkg_clone = pkg.clone();
    tauri::async_runtime::spawn_blocking(move || android_bridge::launch_android_app(&pkg_clone))
        .await
        .map_err(|_| "打开手机应用失败")??;
    let msg = format!("已确认静态出口锁定，正在打开「{label}」");
    state.gatekeeper.push_log("ok", &msg);
    emit_overview(&app, &state);
    Ok(msg)
}

#[tauri::command]
async fn launch_or_focus_caged_inner(
    app: &tauri::AppHandle,
    state: &RuntimeState,
    app_id: String,
    url: Option<String>,
    force_takeover: Option<bool>,
) -> Result<String, String> {
    // Pre-flight check #1: Core must be running
    if !state.mihomo.is_running() {
        let msg = "环境预检未通过：内置 Mihomo 内核未运行，请先启动核心".to_string();
        state.gatekeeper.push_log("err", &msg);
        emit_overview(app, state);
        return Err(msg);
    }
    let is_single_relay = state.config.lock().unwrap().hop_mode == "single_relay";
    // Pre-flight check #2: In dual / single_exit mode, Net Cage Gatekeeper must be verified & open (pinned static IP).
    if !is_single_relay && !state.gatekeeper.is_open() {
        let msg = "环境预检未通过：Net Cage 当前未处于「出口锁定放行」状态，严禁未校验出口放行！".to_string();
        state.gatekeeper.push_log("err", &msg);
        emit_overview(app, state);
        return Err(msg);
    }
    let dir = app_data_dir(app)?;
    let observed_cc = state.gatekeeper.snapshot().observed_country;
    let (target_app, cage_port) = {
        let cfg = state.config.lock().unwrap();
        let mut target = cfg.caged_apps.iter().find(|a| a.id == app_id).cloned().ok_or("找不到该受保护软件")?;
        let exit_region = cfg.resolve_active_exit().and_then(|(_, _, v)| v.region).or(observed_cc);
        if target.kind == "clean_browser" || target.timezone.trim().is_empty() || target.timezone.eq_ignore_ascii_case("auto") {
            target.timezone = launcher::resolve_effective_timezone(&target.timezone, exit_region.as_deref());
        } else if target.timezone == "Asia/Tokyo" {
            // Backward compatibility: existing default Tokyo aligns automatically if user switched exit region
            if let Some(tz) = exit_region.as_deref().and_then(launcher::timezone_for_region) {
                target.timezone = tz.to_owned();
            }
        }
        let port = if is_single_relay { cfg.daily_port } else { cfg.cage_port };
        (target, port)
    };
    let existing_pid = {
        let mut tracked = state.launched_cage_apps.lock().unwrap();
        if state.exit_cleaned.load(Ordering::SeqCst) {
            return Err("DuoVect 正在退出".into());
        }
        tracked.retain_mut(launcher::TrackedCagedProcess::is_running);
        if target_app.is_ai_app() {
            tracked.iter().find(|item| item.app_id == app_id).map(launcher::TrackedCagedProcess::pid)
        } else {
            None
        }
    };
    if let Some(pid) = existing_pid {
        let app_clone = target_app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            launcher::focus_or_wake_caged_app(&app_clone, pid, cage_port);
        })
        .await;
        emit_overview(app, state);
        return Ok(format!("「{}」已在 AI Cage 保护下运行，已为你唤起窗口", target_app.name));
    }

    let takeover = force_takeover.unwrap_or(false);
    let (mut process, msg) = launcher::launch_caged_app(&target_app, cage_port, &dir, url.as_deref(), takeover)?;
    tokio::time::sleep(std::time::Duration::from_millis(650)).await;
    if !process.is_running() {
        let adopted = {
            let app_clone = target_app.clone();
            tauri::async_runtime::spawn_blocking(move || launcher::adopt_running_ai_process(&app_clone))
                .await
                .ok()
                .flatten()
        };
        if let Some(live) = adopted {
            process = live;
        } else {
            let err_msg = format!("「{}」启动后立即退出，未能打开窗口", target_app.name);
            state.gatekeeper.push_log("err", &err_msg);
            emit_overview(app, state);
            return Err(err_msg);
        }
    }

    {
        let mut tracked = state.launched_cage_apps.lock().unwrap();
        if state.exit_cleaned.load(Ordering::SeqCst) {
            return Err("DuoVect 正在退出".into());
        }
        tracked.retain_mut(launcher::TrackedCagedProcess::is_running);
        tracked.push(process);
    }
    state.gatekeeper.push_log("ok", &msg);
    emit_overview(app, state);
    Ok(msg)
}

#[tauri::command]
async fn launch_caged(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    app_id: String,
    url: Option<String>,
    force_takeover: Option<bool>,
) -> Result<String, String> {
    launch_or_focus_caged_inner(&app, &state, app_id, url, force_takeover).await
}

#[tauri::command]
async fn close_caged_app(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    app_id: String,
) -> Result<String, String> {
    let mut matching = {
        let mut tracked = state.launched_cage_apps.lock().unwrap();
        tracked.retain_mut(launcher::TrackedCagedProcess::is_running);
        let mut out = Vec::new();
        let mut keep = Vec::new();
        for p in tracked.drain(..) {
            if p.app_id == app_id {
                out.push(p);
            } else {
                keep.push(p);
            }
        }
        *tracked = keep;
        out
    };
    if matching.is_empty() {
        emit_overview(&app, &state);
        return Ok("该应用当前未在托管运行".into());
    }
    let name = matching[0].app_name.clone();
    let closed = tauri::async_runtime::spawn_blocking(move || {
        launcher::terminate_caged_processes(&mut matching)
    })
    .await
    .unwrap_or(0);
    let msg = if closed > 0 {
        format!("已优雅关闭托管应用「{name}」")
    } else {
        format!("「{name}」已退出")
    };
    state.gatekeeper.push_log("info", &msg);
    emit_overview(&app, &state);
    Ok(msg)
}

#[tauri::command]
async fn launch_caged_terminal(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<String, String> {
    if !state.mihomo.is_running() {
        return Err("内置 Mihomo 内核未运行，请先启动核心".into());
    }
    let is_single_relay = state.config.lock().unwrap().hop_mode == "single_relay";
    if !is_single_relay && !state.gatekeeper.is_open() {
        return Err("Net Cage 当前未处于「出口锁定放行」状态，严禁打开受保护终端".into());
    }
    let observed_cc = state.gatekeeper.snapshot().observed_country;
    let (cage_port, tz) = {
        let cfg = state.config.lock().unwrap();
        let exit_region = cfg.resolve_active_exit().and_then(|(_, _, v)| v.region).or(observed_cc);
        let tz = launcher::resolve_effective_timezone("auto", exit_region.as_deref());
        let port = if is_single_relay { cfg.daily_port } else { cfg.cage_port };
        (port, tz)
    };
    let msg = tauri::async_runtime::spawn_blocking(move || launcher::launch_caged_terminal(cage_port, &tz))
        .await
        .map_err(|_| "打开终端任务异常")??;
    state.gatekeeper.push_log("ok", &msg);
    emit_overview(&app, &state);
    Ok(msg)
}

// ---------------- Window Controls ----------------

#[cfg(not(target_os = "android"))]
fn create_or_show_main_window(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        return;
    }
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        "main",
        tauri::WebviewUrl::App("index.html".into()),
    )
    .title("DuoVect · Net Cage")
    .inner_size(1140.0, 720.0)
    .min_inner_size(880.0, 580.0)
    .center()
    .decorations(false)
    .transparent(true)
    .shadow(false);
    if let Ok(w) = builder.build() {
        #[cfg(windows)]
        {
            let webview: &tauri::Webview<tauri::Wry> = w.as_ref();
            update_window_region(&webview.window(), None);
            let app_icon_hi = tauri::include_image!("icons/128x128.png");
            let _ = w.set_icon(app_icon_hi);
        }
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn show_main(app: tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    create_or_show_main_window(&app);
    #[cfg(target_os = "android")]
    {
        let _ = &app;
    }
}
#[tauri::command]
fn hide_main(app: tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    if let Some(w) = app.get_webview_window("main") {
        let lightweight = app
            .try_state::<RuntimeState>()
            .map(|st| st.config.lock().unwrap().lightweight_mode)
            .unwrap_or(false);
        if lightweight {
            let _ = w.destroy();
        } else {
            let _ = w.hide();
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = &app;
    }
}
#[tauri::command]
fn minimize_main(app: tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    if let Some(w) = app.get_webview_window("main") { let _ = w.minimize(); }
    #[cfg(target_os = "android")]
    {
        let _ = &app;
    }
}
#[tauri::command]
fn toggle_maximize_main(app: tauri::AppHandle) -> bool {
    #[cfg(not(target_os = "android"))]
    {
        let Some(w) = app.get_webview_window("main") else { return false };
        let next = !w.is_maximized().unwrap_or(false);
        if next { let _ = w.maximize(); } else { let _ = w.unmaximize(); }
        next
    }
    #[cfg(target_os = "android")]
    {
        let _ = &app;
        false
    }
}
#[tauri::command]
fn show_widget(app: tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.show();
        let _ = w.set_focus();
    }
    #[cfg(target_os = "android")]
    {
        let _ = &app;
    }
}
fn hide_quota_pop(app: &tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    if let Some(pop) = app.get_webview_window("quota_pop") {
        let _ = pop.hide();
    }
    #[cfg(target_os = "android")]
    {
        let _ = app;
    }
}

#[tauri::command]
fn hide_widget(app: tauri::AppHandle) {
    #[cfg(not(target_os = "android"))]
    {
        hide_quota_pop(&app);
        if let Some(w) = app.get_webview_window("widget") { let _ = w.hide(); }
    }
    #[cfg(target_os = "android")]
    {
        let _ = &app;
    }
}
fn widget_logical_size(dock: &str, expanded: bool, peek_open: bool, _hover_card: bool) -> (f64, f64) {
    if expanded {
        (368.0, 268.0)
    } else {
        match dock {
            "peek" => if peek_open { (74.0, 348.0) } else { (14.0, 92.0) },
            "right" | "left" => (74.0, 348.0),
            "top" => (380.0, 58.0),
            _ => (380.0, 58.0),
        }
    }
}

#[cfg(not(target_os = "android"))]
fn resolve_snapped_dock<'a>(
    cur_dock: &'a str,
    d_top: i32,
    d_left: i32,
    d_right: i32,
    snap_dist: i32,
    unsnap_dist: i32,
) -> &'a str {
    if d_right <= snap_dist && d_right <= d_top && d_right <= d_left {
        if cur_dock == "peek" { "peek" } else { "right" }
    } else if d_left <= snap_dist && d_left <= d_top {
        "left"
    } else if d_top <= snap_dist {
        "top"
    } else if cur_dock != "float" && d_top > unsnap_dist && d_right > unsnap_dist && d_left > unsnap_dist {
        "float"
    } else {
        cur_dock
    }
}

fn evaluate_widget_snap(app: &tauri::AppHandle) {
    #[cfg(target_os = "android")]
    {
        let _ = app;
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
    let Some(ws) = app.try_state::<WidgetDockState>() else { return };
    let (cur_dock, expanded, peek_open) = {
        let g = ws.0.lock().unwrap();
        (g.dock.clone(), g.expanded, g.peek_open)
    };
    if expanded { return; }
    let Some(w) = app.get_webview_window("widget") else { return };
    let (Ok(pos), Ok(size), Ok(scale)) = (w.outer_position(), w.outer_size(), w.scale_factor()) else { return };
    let Some(mon) = w.current_monitor().ok().flatten().or_else(|| app.primary_monitor().ok().flatten()) else { return };
    let work = mon.work_area();
    let snap_dist = (72.0 * scale).round() as i32;
    let unsnap_dist = (84.0 * scale).round() as i32;

    // Signed distance from edges (negative when dragged past screen bezel — still snaps!)
    let d_top = pos.y - work.position.y;
    let d_left = pos.x - work.position.x;
    let d_right = (work.position.x + work.size.width as i32) - (pos.x + size.width as i32);

    let next_dock = resolve_snapped_dock(&cur_dock, d_top, d_left, d_right, snap_dist, unsnap_dist);

    if next_dock != cur_dock || next_dock != "float" {
        apply_widget_geometry(app, next_dock, false, false, if next_dock == "peek" { peek_open } else { false }, false);
    }
    }
}

fn apply_widget_geometry(app: &tauri::AppHandle, dock: &str, expanded: bool, explicit_snap: bool, peek_open: bool, hover_card: bool) {
    #[cfg(target_os = "android")]
    {
        let _ = (app, dock, expanded, explicit_snap, peek_open, hover_card);
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
    let Some(w) = app.get_webview_window("widget") else { return };
    let scale = w.scale_factor().unwrap_or(1.0);
    let (lw, lh) = widget_logical_size(dock, expanded, peek_open, hover_card);
    let target_pw = (lw * scale).round() as i32;
    let target_ph = (lh * scale).round() as i32;

    if let Some(ws) = app.try_state::<WidgetDockState>() {
        let mut g = ws.0.lock().unwrap();
        g.dock = dock.to_owned();
        g.expanded = expanded;
        g.peek_open = peek_open;
        g.hover_card = hover_card;
        g.ignore_move_until = std::time::Instant::now() + std::time::Duration::from_millis(450);
    }

    let monitor = w.current_monitor().ok().flatten().or_else(|| app.primary_monitor().ok().flatten());
    let cur_pos = w.outer_position().ok();
    let cur_size = w.outer_size().ok();

    let pw = target_pw;
    let ph = target_ph;
    let target_pos = monitor.map(|mon| {
        let work = mon.work_area();
        let left = work.position.x;
        let top = work.position.y;
        let right = left + work.size.width as i32;
        let bottom = top + work.size.height as i32;
        let pad = (10.0 * scale).round() as i32;

        let cur_x = cur_pos.map(|p| p.x).unwrap_or(right - pw - pad);
        let cur_y = cur_pos.map(|p| p.y).unwrap_or(top + (work.size.height as i32 - ph) / 2);
        let cur_w = cur_size.map(|s| s.width as i32).unwrap_or(pw);
        let cur_h = cur_size.map(|s| s.height as i32).unwrap_or(ph);

        let clamp_x = |x: i32| x.clamp(left, (right - pw).max(left));
        let clamp_y = |y: i32| y.clamp(top, (bottom - ph).max(top));

        match dock {
            "top" => {
                let target_x = if explicit_snap && !expanded {
                    left + (work.size.width as i32 - pw) / 2
                } else {
                    cur_x + (cur_w - pw) / 2
                };
                (clamp_x(target_x), if expanded { top + pad } else { top })
            }
            "right" | "peek" => {
                let target_y = if explicit_snap && !expanded {
                    top + (work.size.height as i32 - ph) / 2
                } else {
                    cur_y + (cur_h - ph) / 2
                };
                let target_x = if expanded { (right - pw - pad).max(left) } else { (right - pw).max(left) };
                (target_x, clamp_y(target_y))
            }
            "left" => {
                let target_y = if explicit_snap && !expanded {
                    top + (work.size.height as i32 - ph) / 2
                } else {
                    cur_y + (cur_h - ph) / 2
                };
                (if expanded { left + pad } else { left }, clamp_y(target_y))
            }
            _ => {
                let target_x = if explicit_snap && !expanded {
                    right - pw - pad * 2
                } else {
                    cur_x + (cur_w - pw) / 2
                };
                let target_y = if explicit_snap && !expanded {
                    bottom - ph - pad * 2
                } else if !expanded && cur_w == pw {
                    cur_y
                } else {
                    cur_y + (cur_h - ph) / 2
                };
                (clamp_x(target_x), clamp_y(target_y))
            }
        }
    });

    // Temporarily unlock resizable + low min_size so Windows never clamps narrow peek/dock width
    let _ = w.set_resizable(true);
    let _ = w.set_min_size(Some(tauri::LogicalSize::new(12.0, 30.0)));

    let mut applied_atomic = false;
    #[cfg(windows)]
    if let (Some((nx, ny)), Ok(hwnd)) = (target_pos, w.hwnd()) {
        extern "system" {
            fn SetWindowPos(
                h_wnd: *mut core::ffi::c_void,
                h_wnd_insert_after: *mut core::ffi::c_void,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                u_flags: u32,
            ) -> i32;
        }
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        const SWP_NOOWNERZORDER: u32 = 0x0200;
        let ok = unsafe {
            SetWindowPos(
                hwnd.0 as *mut core::ffi::c_void,
                std::ptr::null_mut(),
                nx,
                ny,
                target_pw,
                target_ph,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
        applied_atomic = ok != 0;
    }

    if !applied_atomic {
        let _ = w.set_size(tauri::LogicalSize::new(lw, lh));
        if let Some((nx, ny)) = target_pos {
            let _ = w.set_position(tauri::PhysicalPosition::new(nx, ny));
        }
    }

    let _ = w.set_resizable(false);
    let _ = app.emit(
        "hopway:widget-dock",
        WidgetDockInfo { dock: dock.to_owned(), expanded, peek_open },
    );
    }
}

#[tauri::command]
fn get_widget_dock(state: State<'_, WidgetDockState>) -> WidgetDockInfo {
    let g = state.0.lock().unwrap();
    WidgetDockInfo { dock: g.dock.clone(), expanded: g.expanded, peek_open: g.peek_open }
}

#[tauri::command]
fn set_widget_dock(app: tauri::AppHandle, dock: String) {
    hide_quota_pop(&app);
    let valid = match dock.as_str() {
        "top" | "right" | "left" | "peek" => dock.as_str(),
        _ => "float",
    };
    apply_widget_geometry(&app, valid, false, true, false, false);
}

#[tauri::command]
fn set_widget_peek_open(app: tauri::AppHandle, state: State<'_, WidgetDockState>, open: bool) {
    let (dock, expanded, cur_open) = {
        let g = state.0.lock().unwrap();
        (g.dock.clone(), g.expanded, g.peek_open)
    };
    if dock != "peek" || expanded || cur_open == open {
        return;
    }
    if !open {
        hide_quota_pop(&app);
    }
    apply_widget_geometry(&app, "peek", false, false, open, false);
}

#[tauri::command]
fn set_widget_quota_pop(
    app: tauri::AppHandle,
    state: State<'_, WidgetDockState>,
    payload: Option<serde_json::Value>,
) {
    #[cfg(target_os = "android")]
    {
        let _ = (app, state, payload);
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let Some(val) = payload else {
            hide_quota_pop(&app);
            return;
        };
        let (dock, expanded, peek_open) = {
            let g = state.0.lock().unwrap();
            (g.dock.clone(), g.expanded, g.peek_open)
        };
        if expanded || (dock == "peek" && !peek_open) {
            hide_quota_pop(&app);
            return;
        }
        let Some(w) = app.get_webview_window("widget") else { return };
        let Some(pop) = app.get_webview_window("quota_pop") else { return };
        let _ = pop.emit("hopway:quota-pop", val);

        let scale = w.scale_factor().unwrap_or(1.0);
        let gap = (8.0 * scale).round() as i32;
        let pop_size = pop.outer_size().ok();
        let pop_w = pop_size.map(|s| s.width as i32).unwrap_or((236.0 * scale).round() as i32);
        let pop_h = pop_size.map(|s| s.height as i32).unwrap_or((236.0 * scale).round() as i32);
        let Ok(w_pos) = w.outer_position() else { return };
        let Ok(w_size) = w.outer_size() else { return };
        let w_w = w_size.width as i32;
        let w_h = w_size.height as i32;

        let (mut px, mut py) = match dock.as_str() {
            "right" | "peek" => (w_pos.x - pop_w - gap, w_pos.y + w_h - pop_h),
            "left" => (w_pos.x + w_w + gap, w_pos.y + w_h - pop_h),
            _ => (w_pos.x + w_w - pop_w, w_pos.y + w_h + gap),
        };

        if let Some(mon) = w.current_monitor().ok().flatten().or_else(|| app.primary_monitor().ok().flatten()) {
            let work = mon.work_area();
            let left = work.position.x;
            let top = work.position.y;
            let right = left + work.size.width as i32;
            let bottom = top + work.size.height as i32;
            if dock != "right" && dock != "peek" && dock != "left" && w_pos.y + w_h + gap + pop_h > bottom {
                py = w_pos.y - pop_h - gap;
            }
            px = px.clamp(left, (right - pop_w).max(left));
            py = py.clamp(top, (bottom - pop_h).max(top));
        }

        let _ = pop.set_position(tauri::PhysicalPosition::new(px, py));
        if !pop.is_visible().unwrap_or(false) {
            let _ = pop.show();
        }
    }
}

#[tauri::command]
async fn quick_recover_relay(app: tauri::AppHandle, state: State<'_, RuntimeState>) -> Result<AppOverview, String> {
    let _ = auto_refresh_and_pick_fastest(&app, &state).await?;
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[cfg(not(target_os = "android"))]
fn copy_text_to_clipboard(text: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(mut child) = Command::new("clip.exe")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(mut child) = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            let _ = child.wait();
        }
    }
}

#[cfg(windows)]
fn is_left_mouse_down() -> bool {
    extern "system" {
        fn GetAsyncKeyState(vKey: i32) -> i16;
    }
    unsafe { (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0 }
}

#[cfg(not(windows))]
fn is_left_mouse_down() -> bool { false }

#[tauri::command]
async fn snap_widget_after_drag(app: tauri::AppHandle) {
    while is_left_mouse_down() {
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    evaluate_widget_snap(&app);
}

#[tauri::command]
fn set_widget_expanded(app: tauri::AppHandle, state: State<'_, WidgetDockState>, expanded: bool) {
    hide_quota_pop(&app);
    let dock = state.0.lock().unwrap().dock.clone();
    apply_widget_geometry(&app, &dock, expanded, false, false, false);
}

fn spawn_elevated_self() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "无法获取当前程序路径")?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        let ps = PathBuf::from(root).join("System32\\WindowsPowerShell\\v1.0\\powershell.exe");
        let exe_quoted = exe.to_string_lossy().replace('\'', "''");
        let cmd = format!("Start-Process -FilePath '{exe_quoted}' -ArgumentList '--no-auto-elevate' -Verb RunAs");
        let status = std::process::Command::new(ps)
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &cmd])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .creation_flags(0x08000000)
            .status()
            .map_err(|_| "无法请求管理员权限（UAC）")?;
        if !status.success() {
            return Err("已取消管理员权限请求".into());
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let exe_escaped = exe.to_string_lossy().replace('\'', "'\\''");
        let home_val = std::env::var("HOME").unwrap_or_default();
        let home_escaped = home_val.replace('\'', "'\\''");
        let sh = if !home_val.trim().is_empty() {
            format!("HOME='{home_escaped}' DUOVECT_USER_HOME='{home_escaped}' '{exe_escaped}' --no-auto-elevate >/dev/null 2>&1 &")
        } else {
            format!("'{exe_escaped}' --no-auto-elevate >/dev/null 2>&1 &")
        };
        let apple = format!("do shell script \"{}\" with administrator privileges", sh.replace('\\', "\\\\").replace('"', "\\\""));
        let status = std::process::Command::new("/usr/bin/osascript")
            .args(["-e", &apple])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|_| "无法请求 macOS 管理员授权")?;
        if !status.success() {
            return Err("已取消 macOS 管理员授权".into());
        }
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = exe;
        Err("当前系统暂不支持自动提权".into())
    }
}

#[tauri::command]
async fn list_active_connections(
    state: State<'_, RuntimeState>,
) -> Result<diagnostics::ConnectionsSnapshot, String> {
    let custom_rules = state.config.lock().unwrap().custom_daily_rules.clone();
    if let Some(raw) = state.mihomo.fetch_connections_raw().await {
        Ok(diagnostics::parse_connections_json(&raw, custom_rules))
    } else {
        Ok(diagnostics::ConnectionsSnapshot {
            upload_total: 0,
            download_total: 0,
            hop2_bytes: 0,
            hop1_bytes: 0,
            direct_bytes: 0,
            connections: Vec::new(),
            custom_rules,
        })
    }
}

#[tauri::command]
async fn add_bypass_rule(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    kind: String,
    value: String,
) -> Result<AppOverview, String> {
    let val = value.trim();
    if val.is_empty() || val.contains(',') || val.contains('\n') {
        return Err("规则值无效".into());
    }
    let rule = match kind.as_str() {
        "process" => format!("PROCESS-NAME,{val},DIRECT"),
        "domain" => {
            let norm = diagnostics::normalize_domain_input(val)?;
            format!("DOMAIN-SUFFIX,{norm},DIRECT")
        }
        _ => return Err("仅支持 process 或 domain 类型的直连白名单".into()),
    };
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let (added, cfg_clone) = {
        let mut cfg = state.config.lock().unwrap();
        let exists = cfg.custom_daily_rules.iter().any(|r| r.eq_ignore_ascii_case(&rule));
        if !exists {
            cfg.custom_daily_rules.push(rule.clone());
            store::save(&path, &cfg)?;
        }
        (!exists, cfg.clone())
    };
    if added {
        state.gatekeeper.push_log("ok", format!("已添加直连白名单规则：{rule}"));
        if state.mihomo.is_running() {
            let mihomo = Arc::clone(&state.mihomo);
            let c = cfg_clone.clone();
            tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
                .await
                .map_err(|_| "重载内核失败")??;
        }
    }
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn remove_bypass_rule(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    rule: String,
) -> Result<AppOverview, String> {
    let target = rule.trim();
    let dir = app_data_dir(&app)?;
    let path = config_file(&app)?;
    let (removed, cfg_clone) = {
        let mut cfg = state.config.lock().unwrap();
        let before = cfg.custom_daily_rules.len();
        cfg.custom_daily_rules.retain(|r| !r.eq_ignore_ascii_case(target));
        let changed = cfg.custom_daily_rules.len() != before;
        if changed {
            store::save(&path, &cfg)?;
        }
        (changed, cfg.clone())
    };
    if removed {
        state.gatekeeper.push_log("info", format!("已移除自定义直连规则：{target}"));
        if state.mihomo.is_running() {
            let mihomo = Arc::clone(&state.mihomo);
            let c = cfg_clone.clone();
            tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
                .await
                .map_err(|_| "重载内核失败")??;
        }
    }
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn trace_domain_route(
    state: State<'_, RuntimeState>,
    domain: String,
) -> Result<diagnostics::DomainTraceResult, String> {
    let cfg = state.config.lock().unwrap().clone();
    let core_running = state.mihomo.is_running();
    let gate_ip = state.gatekeeper.snapshot().observed_ip;
    tauri::async_runtime::spawn_blocking(move || {
        diagnostics::trace_domain_route(&domain, &cfg, core_running, gate_ip)
    })
    .await
    .map_err(|_| "路径探测执行失败")?
}

#[tauri::command]
async fn run_ai_leak_audit(
    state: State<'_, RuntimeState>,
) -> Result<diagnostics::AuditReport, String> {
    let cfg = state.config.lock().unwrap().clone();
    let core_running = state.mihomo.is_running();
    let gate = state.gatekeeper.snapshot();
    let gate_open = gate.state == "open";
    let gate_ip = gate.observed_ip;
    tauri::async_runtime::spawn_blocking(move || {
        diagnostics::run_ai_leak_audit(&cfg, core_running, gate_open, gate_ip)
    })
    .await
    .map_err(|_| "AI 与防泄漏体检执行失败".to_owned())
}

#[tauri::command]
async fn run_bandwidth_test(
    state: State<'_, RuntimeState>,
    channel: String,
) -> Result<diagnostics::BandwidthTestResult, String> {
    let cfg = state.config.lock().unwrap().clone();
    let core_running = state.mihomo.is_running();
    let gate_open = state.gatekeeper.snapshot().state == "open";
    tauri::async_runtime::spawn_blocking(move || {
        diagnostics::run_bandwidth_test(&cfg, core_running, gate_open, &channel)
    })
    .await
    .map_err(|_| "带宽测速任务异常终止".to_owned())?
}

#[tauri::command]
fn get_failover_events(state: State<'_, RuntimeState>) -> Vec<diagnostics::FailoverEvent> {
    state.failover_log.list()
}

#[tauri::command]
fn clear_failover_events(state: State<'_, RuntimeState>) -> Vec<diagnostics::FailoverEvent> {
    state.failover_log.clear();
    Vec::new()
}

#[tauri::command]
async fn set_elevated_service_task(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    enabled: bool,
) -> Result<AppOverview, String> {
    let active = tauri::async_runtime::spawn_blocking(move || sysproxy::set_elevated_service_task(enabled))
        .await
        .map_err(|_| "设置提权计划任务失败")??;
    state.gatekeeper.push_log(
        "ok",
        if active {
            "已启用 Windows 免 UAC 提权自启任务（登录后自动以管理员权限启动，TUN 无需重复弹窗）"
        } else {
            "已关闭 Windows 免 UAC 提权自启任务"
        },
    );
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn webdav_push_sync(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<String, String> {
    let (base_url, username, password, remote_path, proxy_port, cfg_snapshot) = {
        let cfg = state.config.lock().unwrap();
        let p = state.mihomo.is_running().then_some(cfg.daily_port);
        (
            cfg.webdav_url.clone(),
            cfg.webdav_username.clone(),
            cfg.webdav_password.clone(),
            cfg.webdav_path.clone(),
            p,
            cfg.clone(),
        )
    };
    let uploaded_url = tauri::async_runtime::spawn_blocking(move || {
        let mut portable = cfg_snapshot;
        portable.core_binary_override = None;
        portable.webdav_password = String::new();
        portable.reconcile_selections();
        let plain = serde_json::to_vec(&portable).map_err(|_| "无法序列化配置")?;
        let encrypted = store::protect_portable(&plain, true)?;
        webdav::upload_encrypted_seed(&base_url, &username, &password, &remote_path, &encrypted, proxy_port)
    })
    .await
    .map_err(|_| "WebDAV 上传任务异常终止")??;

    state.gatekeeper.push_log("ok", format!("已将加密配置 (HWP1) 同步至 WebDAV：{uploaded_url}"));
    emit_overview(&app, &state);
    Ok(uploaded_url)
}

#[tauri::command]
async fn webdav_pull_sync(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
) -> Result<AppOverview, String> {
    let path = config_file(&app)?;
    let (base_url, username, password, remote_path, proxy_port) = {
        let cfg = state.config.lock().unwrap();
        let p = state.mihomo.is_running().then_some(cfg.daily_port);
        (
            cfg.webdav_url.clone(),
            cfg.webdav_username.clone(),
            cfg.webdav_password.clone(),
            cfg.webdav_path.clone(),
            p,
        )
    };
    let imported: store::HopWayConfig = tauri::async_runtime::spawn_blocking(move || {
        let bytes = webdav::download_encrypted_seed(&base_url, &username, &password, &remote_path, proxy_port)?;
        let plain = store::protect_portable(&bytes, false)?;
        let mut cfg: store::HopWayConfig = serde_json::from_slice(&plain)
            .map_err(|_| "无法解析远端加密同步包内容")?;
        cfg.core_binary_override = None;
        cfg.reconcile_selections();
        Ok::<_, String>(cfg)
    })
    .await
    .map_err(|_| "WebDAV 拉取任务异常终止")??;

    {
        let mut cur = state.config.lock().unwrap();
        let keep_url = cur.webdav_url.clone();
        let keep_user = cur.webdav_username.clone();
        let keep_pass = cur.webdav_password.clone();
        let keep_path = cur.webdav_path.clone();
        let mut next = imported;
        // Preserve local WebDAV credentials on pull
        if !keep_url.trim().is_empty() { next.webdav_url = keep_url; }
        if !keep_user.trim().is_empty() { next.webdav_username = keep_user; }
        if !keep_pass.is_empty() { next.webdav_password = keep_pass; }
        if !keep_path.trim().is_empty() { next.webdav_path = keep_path; }
        store::save(&path, &next)?;
        sync_watchdog(&state, &next);
        *cur = next;
    }

    state.gatekeeper.push_log("ok", "已从 WebDAV 拉取并合并加密配置 (HWP1)，本地 WebDAV 凭据已保留");
    emit_overview(&app, &state);
    build_overview(&app, &state)
}

#[tauri::command]
async fn get_ai_quota(
    state: State<'_, RuntimeState>,
    range: Option<String>,
    force: Option<bool>,
) -> Result<ai_quota::AiQuotaSnapshot, String> {
    let range_key = match range.as_deref() {
        Some("7d") => "7d",
        Some("30d") => "30d",
        Some("all") => "all",
        _ => "today",
    }
    .to_owned();
    let do_force = force.unwrap_or(false);
    let (ak, sk, hop_mode, daily_port, cage_port) = {
        let cfg = state.config.lock().unwrap();
        (
            cfg.volcengine_ak.clone(),
            cfg.volcengine_sk.clone(),
            cfg.hop_mode.clone(),
            cfg.daily_port,
            cfg.cage_port,
        )
    };
    let mihomo_running = state.mihomo.is_running();
    let gate_open = state.gatekeeper.is_open();
    let (agy_proxy_url, allow_agy_remote) = if hop_mode == "single_relay" {
        if mihomo_running {
            (Some(format!("http://127.0.0.1:{daily_port}")), true)
        } else {
            (None, do_force)
        }
    } else if mihomo_running && gate_open {
        (Some(format!("http://127.0.0.1:{cage_port}")), true)
    } else {
        (None, false)
    };
    let cache_key = format!("{range_key}:{}", if allow_agy_remote { "open" } else { "wait" });
    if !do_force {
        if let Some(cached) = state.ai_quota_cache.get_if_fresh(&cache_key, 240) {
            return Ok(cached);
        }
    }
    let cache = Arc::clone(&state.ai_quota_cache);
    let range_c = range_key.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        ai_quota::collect_snapshot(
            &range_c,
            &ak,
            &sk,
            agy_proxy_url.as_deref(),
            allow_agy_remote,
        )
    })
    .await
    .map_err(|_| "采集 AI 额度异常")?;
    cache.set(&cache_key, snap.clone());
    Ok(snap)
}

#[tauri::command]
async fn sync_dev_tool_proxies(
    app: tauri::AppHandle,
    state: State<'_, RuntimeState>,
    enable: bool,
) -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let _ = (app, state, enable);
        return Err("开发工具代理同步仅支持桌面端".into());
    }
    #[cfg(not(target_os = "android"))]
    {
        let port = state.config.lock().unwrap().daily_port;
        let proxy_url = format!("http://127.0.0.1:{port}");
        let proxy_url_c = proxy_url.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let run_git = |args: &[&str]| -> Result<(), String> {
                let mut cmd = std::process::Command::new("git");
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x0800_0000);
                }
                let out = cmd.args(args).output().map_err(|e| format!("无法调用 git：{e}"))?;
                // --unset returns exit code 5 when the key wasn't set; ignore that cleanly
                if !out.status.success() && !(args.contains(&"--unset") && out.status.code() == Some(5)) {
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_owned();
                    return Err(format!("git 配置失败：{err}"));
                }
                Ok(())
            };
            if enable {
                run_git(&["config", "--global", "http.proxy", &proxy_url_c])?;
                run_git(&["config", "--global", "https.proxy", &proxy_url_c])?;
            } else {
                run_git(&["config", "--global", "--unset", "http.proxy"])?;
                run_git(&["config", "--global", "--unset", "https.proxy"])?;
            }
            Ok::<_, String>(())
        })
        .await
        .map_err(|_| "同步 Git 代理任务异常终止")??;

        let msg = if enable {
            format!("已同步 Git 全局代理 → {proxy_url}")
        } else {
            "已清除 Git 全局代理设置".into()
        };
        state.gatekeeper.push_log("ok", &msg);
        emit_overview(&app, &state);
        Ok(msg)
    }
}

#[tauri::command]
fn relaunch_as_admin(app: tauri::AppHandle, state: State<'_, RuntimeState>, enable_tun: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        mihomo_core::install_macos_tun_helper()?;
        let path = config_file(&app)?;
        let dir = app_data_dir(&app)?;
        let cfg = {
            let mut c = state.config.lock().unwrap();
            if enable_tun {
                c.tun_enabled = true;
            }
            store::save(&path, &c)?;
            c.clone()
        };
        diagnostics::invalidate_tun_check_cache();
        let mihomo = Arc::clone(&state.mihomo);
        let c_for_start = cfg.clone();
        let _ = std::thread::spawn(move || {
            let _ = mihomo.start_or_restart(&c_for_start, &dir);
        });
        state.gatekeeper.push_log("ok", "已安装 macOS TUN Helper（GUI 保持普通用户以正常显示菜单栏托盘）");
        emit_overview(&app, &state);
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    {
        if enable_tun {
            let path = config_file(&app)?;
            let mut cfg = state.config.lock().unwrap();
            cfg.tun_enabled = true;
            store::save(&path, &cfg)?;
        }

        // Stop current core & restore sysproxy cleanly BEFORE launching elevated instance so ports are free
        state.mihomo.stop();
        state.sysproxy.restore_on_exit();

        spawn_elevated_self()?;
        app.exit(0);
        Ok(())
    }
}

#[cfg(windows)]
fn update_window_region(window: &tauri::Window, _dock_override: Option<&str>) {
    if window.label() != "main" {
        return;
    }
    use std::sync::OnceLock;
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn};
    static LAST_REGION: OnceLock<Mutex<HashMap<String, (u32, u32, i32, bool)>>> = OnceLock::new();
    let radius = 20.0;
    let (Ok(hwnd), Ok(size), Ok(scale)) = (window.hwnd(), window.outer_size(), window.scale_factor()) else { return };
    let maximized = window.is_maximized().unwrap_or(false);
    let r = (radius * scale).round() as i32;
    let diameter = r * 2;
    let key = (size.width, size.height, diameter, maximized);
    let Ok(mut last) = LAST_REGION.get_or_init(|| Mutex::new(HashMap::new())).lock() else { return };
    if last.get(window.label()) == Some(&key) { return; }
    last.insert(window.label().to_owned(), key);
    drop(last);
    if maximized {
        unsafe { SetWindowRgn(hwnd.0 as _, std::ptr::null_mut(), 1); }
        return;
    }
    let (Ok(width), Ok(height)) = (i32::try_from(size.width), i32::try_from(size.height)) else { return };
    if width <= 0 || height <= 0 { return; }
    unsafe {
        let region = CreateRoundRectRgn(0, 0, width.saturating_add(1), height.saturating_add(1), diameter, diameter);
        if !region.is_null() && SetWindowRgn(hwnd.0 as _, region, 1) == 0 {
            DeleteObject(region);
        }
    }
}

fn default_os_app_data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("com.kuaige.hopway"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support/com.kuaige.hopway"))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share/com.kuaige.hopway"))
    }
}

#[cfg(not(target_os = "android"))]
fn cli_local_api_request(method: &str, path: &str, port: u16) -> Result<String, String> {
    use std::io::{Read, Write};
    let addr: std::net::SocketAddr = format!("127.0.0.1:{port}").parse().map_err(|_| "端口无效")?;
    let mut stream = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(2))
        .map_err(|_| format!("无法连接本地 DuoVect API (127.0.0.1:{port})，请确认应用正在运行"))?;
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
    let req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
    stream.write_all(req.as_bytes()).map_err(|e| format!("发送请求失败：{e}"))?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).map_err(|e| format!("读取响应失败：{e}"))?;
    let raw = String::from_utf8_lossy(&buf);
    if let Some((_, body)) = raw.split_once("\r\n\r\n") {
        Ok(body.to_owned())
    } else {
        Ok(raw.to_string())
    }
}

#[cfg(not(target_os = "android"))]
fn cli_api_port() -> u16 {
    default_os_app_data_dir()
        .map(|d| d.join("hopway-v2.dat"))
        .and_then(|p| store::load(&p).ok())
        .map(|c| c.controller_port.saturating_add(1))
        .unwrap_or(19098)
}

#[cfg(not(target_os = "android"))]
fn spawn_local_agent_api(app: tauri::AppHandle, port: u16) {
    tauri::async_runtime::spawn(async move {
        let Ok(listener) = tokio::net::TcpListener::bind(("127.0.0.1", port)).await else {
            return;
        };
        loop {
            let Ok((mut socket, peer)) = listener.accept().await else {
                continue;
            };
            if !peer.ip().is_loopback() {
                continue;
            }
            let app_c = app.clone();
            tauri::async_runtime::spawn(async move {
                use tokio::io::{AsyncReadExt, AsyncWriteExt};
                let mut buf = vec![0u8; 4096];
                let Ok(n) = socket.read(&mut buf).await else { return };
                if n == 0 { return; }
                let head = String::from_utf8_lossy(&buf[..n]);
                let first = head.lines().next().unwrap_or("");
                let mut parts = first.split_whitespace();
                let method = parts.next().unwrap_or("");
                let target = parts.next().unwrap_or("/");
                let (path, query) = target.split_once('?').unwrap_or((target, ""));

                let (status_line, json_body) = match (method, path) {
                    ("GET", "/status") => {
                        if let Some(st) = app_c.try_state::<RuntimeState>() {
                            let cfg = st.config.lock().unwrap().clone();
                            let gate = st.gatekeeper.snapshot();
                            let payload = serde_json::json!({
                                "version": env!("CARGO_PKG_VERSION"),
                                "coreRunning": st.mihomo.is_running(),
                                "gateState": gate.state,
                                "observedIp": gate.observed_ip,
                                "pinnedIp": cfg.effective_pinned_ip(),
                                "dailyMode": cfg.daily_mode,
                                "tunEnabled": cfg.tun_enabled,
                                "dailyPort": cfg.daily_port,
                                "cagePort": cfg.cage_port,
                                "apiPort": cfg.controller_port.saturating_add(1),
                                "activeRelay": cfg.active_relay,
                                "hasActiveExit": cfg.resolve_active_exit().is_some(),
                                "lightweightMode": cfg.lightweight_mode,
                            });
                            ("200 OK", serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into()))
                        } else {
                            ("503 Service Unavailable", r#"{"error":"runtime_not_ready"}"#.into())
                        }
                    }
                    ("POST", "/probe") => {
                        if let Some(st) = app_c.try_state::<RuntimeState>() {
                            st.gatekeeper.trigger_probe();
                            let gate = st.gatekeeper.snapshot();
                            let payload = serde_json::json!({
                                "ok": true,
                                "gateState": gate.state,
                                "observedIp": gate.observed_ip,
                            });
                            ("200 OK", serde_json::to_string(&payload).unwrap_or_else(|_| "{}".into()))
                        } else {
                            ("503 Service Unavailable", r#"{"error":"runtime_not_ready"}"#.into())
                        }
                    }
                    ("GET", "/trace") => {
                        let domain = query
                            .split('&')
                            .find_map(|kv| kv.strip_prefix("domain="))
                            .unwrap_or("")
                            .replace("%2F", "/")
                            .replace("%2f", "/")
                            .trim()
                            .to_owned();
                        if domain.is_empty() {
                            ("400 Bad Request", r#"{"error":"missing domain query parameter"}"#.into())
                        } else if let Some(st) = app_c.try_state::<RuntimeState>() {
                            let cfg = st.config.lock().unwrap().clone();
                            let core_running = st.mihomo.is_running();
                            let gate_ip = st.gatekeeper.snapshot().observed_ip;
                            let res = tauri::async_runtime::spawn_blocking(move || {
                                diagnostics::trace_domain_route(&domain, &cfg, core_running, gate_ip)
                            })
                            .await;
                            match res {
                                Ok(Ok(trace)) => ("200 OK", serde_json::to_string(&trace).unwrap_or_else(|_| "{}".into())),
                                Ok(Err(e)) => ("400 Bad Request", serde_json::json!({"error": e}).to_string()),
                                Err(_) => ("500 Internal Server Error", r#"{"error":"trace_failed"}"#.into()),
                            }
                        } else {
                            ("503 Service Unavailable", r#"{"error":"runtime_not_ready"}"#.into())
                        }
                    }
                    _ => ("404 Not Found", r#"{"error":"not_found"}"#.into()),
                };

                let resp = format!(
                    "HTTP/1.1 {status_line}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    json_body.len(),
                    json_body
                );
                let _ = socket.write_all(resp.as_bytes()).await;
            });
        }
    });
}

fn try_run_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    let mut export_out: Option<PathBuf> = None;
    let mut export_meta: Option<PathBuf> = None;
    let mut source_cfg: Option<PathBuf> = None;
    let mut do_status = false;
    let mut do_probe = false;
    let mut trace_domain: Option<String> = None;
    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--export-portable-seed" if i + 1 < args.len() => {
                export_out = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--export-meta" if i + 1 < args.len() => {
                export_meta = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--source-config" if i + 1 < args.len() => {
                source_cfg = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--status" => {
                do_status = true;
                i += 1;
            }
            "--probe" => {
                do_probe = true;
                i += 1;
            }
            "--trace" if i + 1 < args.len() => {
                trace_domain = Some(args[i + 1].clone());
                i += 2;
            }
            _ => i += 1,
        }
    }
    #[cfg(not(target_os = "android"))]
    if do_status || do_probe || trace_domain.is_some() {
        let port = cli_api_port();
        let res = if do_status {
            cli_local_api_request("GET", "/status", port)
        } else if do_probe {
            cli_local_api_request("POST", "/probe", port)
        } else {
            let d = trace_domain.unwrap_or_default();
            cli_local_api_request("GET", &format!("/trace?domain={d}"), port)
        };
        return match res {
            Ok(body) => {
                println!("{body}");
                Some(0)
            }
            Err(e) => {
                eprintln!("{e}");
                Some(1)
            }
        };
    }
    let _ = (do_status, do_probe, trace_domain);
    let out_path = export_out?;
    let src_path = match source_cfg.or_else(|| default_os_app_data_dir().map(|d| d.join("hopway-v2.dat"))) {
        Some(p) if p.is_file() => p,
        _ => return Some(2),
    };
    let cfg = match store::load(&src_path) {
        Ok(c) => c,
        Err(_) => return Some(3),
    };
    if store::export_portable_seed(&cfg, &out_path).is_err() {
        return Some(4);
    }
    if let Some(meta_path) = export_meta {
        // Non-sensitive summary counts only (never writes URLs, IPs, node names, or credentials)
        let meta = serde_json::json!({
            "relaySubCount": cfg.relay_subscriptions.len(),
            "relayNodeCount": cfg.collect_relay_proxies().len(),
            "starredCount": cfg.fallback_pool.len(),
            "exitSubCount": cfg.exit_subscriptions.len(),
            "exitNodeCount": cfg.collect_exit_candidates().len(),
            "hasActiveRelay": cfg.active_relay.is_some(),
            "hasActiveExit": cfg.resolve_active_exit().is_some(),
            "hasPinnedIp": cfg.effective_pinned_ip().is_some(),
            "tunEnabled": cfg.tun_enabled,
            "systemProxyEnabled": cfg.system_proxy_enabled,
            "fallbackEnabled": cfg.fallback_enabled,
            "autoRefreshOnFail": cfg.auto_refresh_on_fail,
            "dailyMode": cfg.daily_mode,
            "customRuleCount": cfg.custom_daily_rules.len(),
        });
        if let Some(parent) = meta_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&meta_path, serde_json::to_vec_pretty(&meta).unwrap_or_default());
    }
    Some(0)
}

pub fn run_desktop_or_cli() {
    #[cfg(target_os = "macos")]
    if std::env::args().any(|a| a == "--mac-tun-helper") {
        std::process::exit(mihomo_core::run_macos_tun_helper());
    }
    if let Some(code) = try_run_cli() {
        std::process::exit(code);
    }
    run();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(not(target_os = "android"))]
    let builder = builder.manage(TrayHandles(Mutex::new(None)));

    builder
        .manage(WidgetDockState::default())
        .setup(|app| {
            let data_dir = app_data_dir(app.handle()).expect("data dir");
            migrate_legacy_hopway_data_dir(&data_dir);
            let cfg_path = config_file(app.handle()).expect("data dir");
            #[cfg(target_os = "android")]
            android_bridge::seed_bundled_assets(&data_dir);
            let seeded_from_bundle = store::seed_bundled_config_from_dir(&data_dir, &data_dir, &cfg_path)
                || store::seed_bundled_config(&data_dir, &cfg_path);
            #[cfg(not(target_os = "android"))]
            {
                sysproxy::refresh_launch_at_login_path_if_enabled();
                sysproxy::refresh_elevated_task_path_if_enabled(firewall::is_elevated());
            }
            let initial_cfg = store::load(&cfg_path).unwrap_or_default();

            // On Windows, auto-request elevation on launch when TUN was enabled previously.
            // On macOS, keep the GUI running as the logged-in user so the menu bar tray icon always works;
            // privileged TUN uses the LaunchDaemon helper (`--mac-tun-helper`).
            #[cfg(windows)]
            if initial_cfg.tun_enabled
                && !firewall::is_elevated()
                && !std::env::args().any(|a| a == "--no-auto-elevate")
            {
                if spawn_elevated_self().is_ok() {
                    std::process::exit(0);
                }
            }

            let cage_port = initial_cfg.cage_port;
            let upstream_port = initial_cfg.mihomo_cage_port;

            let persistent_logger = logger::PersistentLogger::open(&data_dir);
            if seeded_from_bundle {
                persistent_logger.append("info", Some("system"), "已自动导入随包附带的便携配置种子（已使用本机账户重新加密保存）");
            }
            persistent_logger.append("info", Some("system"), format!("DuoVect 已启动（管理员权限：{}）", if firewall::is_elevated() { "是" } else { "否" }));

            let mihomo = Arc::new(mihomo_core::MihomoManager::default());
            let gate = gatekeeper::Gatekeeper::new(cage_port, upstream_port);
            gate.attach_logger(Arc::clone(&persistent_logger));

            let runtime = RuntimeState {
                config: Mutex::new(initial_cfg.clone()),
                mihomo: Arc::clone(&mihomo),
                gatekeeper: Arc::clone(&gate),
                logger: Arc::clone(&persistent_logger),
                sysproxy: sysproxy::SystemProxyGuard::default(),
                launched_cage_apps: Mutex::new(Vec::new()),
                exit_cleaned: AtomicBool::new(false),
                relay_failover: Mutex::new(RelayFailoverState::default()),
                failover_log: Arc::new(diagnostics::FailoverRecorder::default()),
                ota_state: Mutex::new(OtaRuntimeSnapshot::default()),
                ota_busy: AtomicBool::new(false),
                ai_quota_cache: Arc::new(ai_quota::AiQuotaCache::default()),
            };
            sync_watchdog(&runtime, &initial_cfg);
            app.manage(runtime);

            // Spawn Fail-Closed Net Cage Gatekeeper proxy + Watchdog + Auto-Start Mihomo on Tokio runtime
            let gate_listener = Arc::clone(&gate);
            let gate_watchdog = Arc::clone(&gate);
            let app_handle = app.handle().clone();
            let auto_app = app.handle().clone();
            let auto_cfg = initial_cfg.clone();
            let auto_dir = app_data_dir(app.handle()).expect("data dir");
            tauri::async_runtime::spawn(async move {
                gatekeeper::spawn_listener(gate_listener, cage_port);
                gatekeeper::spawn_watchdog(gate_watchdog, move |snap| {
                    let _ = app_handle.emit("hopway:gate", snap.clone());
                    if let Some(st) = app_handle.try_state::<RuntimeState>() {
                        let cfg = st.config.lock().unwrap().clone();
                        update_tray(&app_handle, &cfg, &snap);
                    }
                    on_gate_snapshot(&app_handle, &snap);
                });

                // Auto-start built-in Mihomo if user enabled auto-start, configured nodes, and core binary exists
                #[cfg(target_os = "android")]
                tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                let has_nodes = auto_cfg.resolve_active_exit().is_some() || !auto_cfg.collect_relay_proxies().is_empty();
                let has_bin = mihomo_core::find_core_binary(&auto_dir, auto_cfg.core_binary_override.as_deref()).is_some();
                if auto_cfg.auto_start_core && has_nodes && has_bin {
                    if let Some(st) = auto_app.try_state::<RuntimeState>() {
                        let mihomo_ref = Arc::clone(&st.mihomo);
                        let c = auto_cfg.clone();
                        let d = auto_dir.clone();
                        match tauri::async_runtime::spawn_blocking(move || mihomo_ref.start_or_restart(&c, &d)).await {
                            Ok(Ok(_)) => {
                                if auto_cfg.system_proxy_enabled {
                                    let _ = st.sysproxy.set_enabled(true, auto_cfg.daily_port);
                                }
                                let tun_note = if auto_cfg.tun_enabled && firewall::is_elevated() { " + TUN 虚拟网卡" } else { "" };
                                let proxy_note = if auto_cfg.system_proxy_enabled { " + 系统代理" } else { "" };
                                st.gatekeeper.push_log("ok", format!("已自动启动内置 Mihomo{tun_note}{proxy_note}，正在校验出口 IP..."));
                                sync_watchdog(&st, &auto_cfg);
                                emit_overview(&auto_app, &st);

                                // Auto-download / refresh official MRS China direct rulesets if missing or older than 7 days
                                if mihomo_core::geodata_needs_refresh(&auto_dir, 7 * 86400) {
                                    let geo_app = auto_app.clone();
                                    let geo_dir = auto_dir.clone();
                                    let daily_p = auto_cfg.daily_port;
                                    tauri::async_runtime::spawn(async move {
                                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                                        let dir_c = geo_dir.clone();
                                        let dl = tauri::async_runtime::spawn_blocking(move || {
                                            mihomo_core::download_mrs_geodata(&dir_c, Some(daily_p))
                                                .or_else(|_| mihomo_core::download_mrs_geodata(&dir_c, None))
                                        })
                                        .await;
                                        if let Ok(Ok(files)) = dl {
                                            if let Some(st) = geo_app.try_state::<RuntimeState>() {
                                                let c = st.config.lock().unwrap().clone();
                                                let mihomo_r = Arc::clone(&st.mihomo);
                                                let d = geo_dir.clone();
                                                if st.mihomo.is_running() {
                                                    match tauri::async_runtime::spawn_blocking(move || mihomo_r.start_or_restart(&c, &d)).await {
                                                        Ok(Ok(_)) => {
                                                            st.gatekeeper.push_log("ok", format!("已自动更新 {} 个国内直连 MRS 规则集（geosite-cn + geoip-cn），国内网站与微信直连已刷新", files.len()));
                                                        }
                                                        Ok(Err(e)) => {
                                                            st.gatekeeper.push_log("err", format!("MRS 规则集已更新，但重载内核失败：{e}"));
                                                        }
                                                        Err(_) => {}
                                                    }
                                                } else {
                                                    st.gatekeeper.push_log("ok", format!("已自动更新 {} 个国内直连 MRS 规则集（geosite-cn + geoip-cn）", files.len()));
                                                }
                                                emit_overview(&geo_app, &st);
                                            }
                                        }
                                    });
                                }
                            }
                            Ok(Err(e)) => {
                                if cfg!(target_os = "android") && e.contains("VPN 权限") {
                                    st.gatekeeper.push_log("info", "首次启动请点击「启动 VPN 护航」并在系统弹窗中允许 VPN 权限");
                                } else {
                                    st.gatekeeper.push_log("warn", format!("自动启动内核未就绪：{e}"));
                                }
                                emit_overview(&auto_app, &st);
                            }
                            Err(_) => {}
                        }
                    }
                }
            });

            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("main") {
                let webview: &tauri::Webview<tauri::Wry> = window.as_ref();
                update_window_region(&webview.window(), None);
            }

            // Explicitly set freshly embedded HopWay app icon on main window; tray uses state-colored crisp SDF icons
            #[cfg(windows)]
            {
                let app_icon_hi = tauri::include_image!("icons/128x128.png");
                if let Some(main_win) = app.get_webview_window("main") {
                    let _ = main_win.set_icon(app_icon_hi);
                }
            }
            #[cfg(not(target_os = "android"))]
            let initial_tray_style = tray_icon::current_tray_style();
            #[cfg(not(target_os = "android"))]
            let tray_icon_img = tray_icon::icon_for_state_styled(
                tray_icon::TrayVisualState::Stopped,
                initial_tray_style.0,
                initial_tray_style.1,
            );

            // Localhost-only read-only Agent Status API (default 127.0.0.1:19098)
            #[cfg(not(target_os = "android"))]
            spawn_local_agent_api(app.handle().clone(), initial_cfg.controller_port.saturating_add(1));

            // Background sleep/wake watcher: detect wall-clock jumps (>= 25s over a 5s tick)
            #[cfg(not(target_os = "android"))]
            {
                let wake_app = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let mut last_wall = std::time::SystemTime::now();
                    let mut last_mono = std::time::Instant::now();
                    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(5));
                    ticker.tick().await;
                    loop {
                        ticker.tick().await;
                        let now_wall = std::time::SystemTime::now();
                        let now_mono = std::time::Instant::now();
                        let wall_elapsed = now_wall.duration_since(last_wall).unwrap_or_default();
                        let mono_elapsed = now_mono.saturating_duration_since(last_mono);
                        last_wall = now_wall;
                        last_mono = now_mono;
                        if wall_elapsed >= std::time::Duration::from_secs(25)
                            || wall_elapsed > mono_elapsed + std::time::Duration::from_secs(20)
                        {
                            sysproxy::flush_system_dns();
                            diagnostics::invalidate_tun_check_cache();
                            if let Some(st) = wake_app.try_state::<RuntimeState>() {
                                st.failover_log.record(
                                    "sleep_resume",
                                    true,
                                    None,
                                    None,
                                    Some(wall_elapsed.as_millis() as u64),
                                    format!("检测到系统休眠唤醒（跨越 {} 秒），已刷新 DNS 并触发门卫复检", wall_elapsed.as_secs()),
                                );
                                st.gatekeeper.push_log(
                                    "info",
                                    format!("检测到系统唤醒（跨越 {} 秒），已自动刷新 DNS 缓存并重新校验出口", wall_elapsed.as_secs()),
                                );
                                st.gatekeeper.trigger_probe();
                                emit_overview(&wake_app, &st);
                            }
                        }
                    }
                });
            }

            // Background persistent OTA loop: startup check (12s) -> retry on error (60s) -> 2h periodic polling
            let ota_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(12)).await;
                let auto_on = ota_app
                    .try_state::<RuntimeState>()
                    .map(|st| st.config.lock().unwrap().auto_check_update)
                    .unwrap_or(false);
                if auto_on {
                    let failed = if let Some(st) = ota_app.try_state::<RuntimeState>() {
                        run_ota_check_and_prefetch(&ota_app, &st, true).await.is_err()
                    } else {
                        false
                    };
                    if failed {
                        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                        if let Some(st) = ota_app.try_state::<RuntimeState>() {
                            if st.config.lock().unwrap().auto_check_update {
                                let _ = run_ota_check_and_prefetch(&ota_app, &st, true).await;
                            }
                        }
                    }
                }
                let mut ticker = tokio::time::interval(std::time::Duration::from_secs(7200));
                ticker.tick().await; // skip immediate first tick
                loop {
                    ticker.tick().await;
                    let Some(st) = ota_app.try_state::<RuntimeState>() else { continue };
                    if st.config.lock().unwrap().auto_check_update {
                        let _ = run_ota_check_and_prefetch(&ota_app, &st, true).await;
                    }
                }
            });

            // Background 1s real-time Mihomo traffic & connection telemetry emitter for the Dashboard waveform HUD
            let traffic_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut ticker = tokio::time::interval(std::time::Duration::from_secs(1));
                let mut prev_dl: Option<u64> = None;
                let mut prev_ul: Option<u64> = None;
                let mut was_running = false;
                loop {
                    ticker.tick().await;
                    let Some(st) = traffic_app.try_state::<RuntimeState>() else { continue };
                    let mihomo_ref = Arc::clone(&st.mihomo);
                    if !mihomo_ref.is_running() {
                        if was_running {
                            was_running = false;
                            prev_dl = None;
                            prev_ul = None;
                            let _ = traffic_app.emit(
                                "hopway:traffic",
                                serde_json::json!({
                                    "downloadBps": 0u64,
                                    "uploadBps": 0u64,
                                    "totalBytes": 0u64,
                                    "activeConnections": 0u32,
                                }),
                            );
                        }
                        continue;
                    }
                    was_running = true;
                    if let Some((dl, ul, active)) = mihomo_ref.fetch_connections_summary().await {
                        let dl_bps = prev_dl.map(|p| dl.saturating_sub(p)).unwrap_or(0);
                        let ul_bps = prev_ul.map(|p| ul.saturating_sub(p)).unwrap_or(0);
                        prev_dl = Some(dl);
                        prev_ul = Some(ul);
                        let _ = traffic_app.emit(
                            "hopway:traffic",
                            serde_json::json!({
                                "downloadBps": dl_bps,
                                "uploadBps": ul_bps,
                                "totalBytes": dl.saturating_add(ul),
                                "activeConnections": active,
                            }),
                        );
                    }
                }
            });

            // Background FlClash-style scheduled subscription auto-update checker (every 15 min)
            let sub_app = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut ticker = tokio::time::interval(std::time::Duration::from_secs(900));
                ticker.tick().await; // skip immediate first tick at startup
                loop {
                    ticker.tick().await;
                    let due: Vec<(String, String, String, String, bool, Option<String>, Option<u16>)> = {
                        let Some(st) = sub_app.try_state::<RuntimeState>() else { continue };
                        let cfg = st.config.lock().unwrap();
                        let now = store::now_unix();
                        let dp = st.mihomo.is_running().then_some(cfg.daily_port);
                        let mut out = Vec::new();
                        for (hop, list) in [("relay", &cfg.relay_subscriptions), ("exit", &cfg.exit_subscriptions)] {
                            for s in list {
                                if s.enabled && s.auto_update_hours > 0 && !s.url.trim().is_empty() {
                                    let interval_secs = (s.auto_update_hours as u64) * 3600;
                                    if now.saturating_sub(s.updated_at) >= interval_secs {
                                        out.push((hop.to_owned(), s.id.clone(), s.name.clone(), s.url.clone(), s.use_proxy, s.user_agent.clone(), dp));
                                    }
                                }
                            }
                        }
                        out
                    };
                    if due.is_empty() { continue; }
                    let mut any_updated = false;
                    for (hop, id, name, url, use_proxy, ua, dp) in due {
                        if let Ok(Ok(fetched)) = tauri::async_runtime::spawn_blocking(move || {
                            store::fetch_subscription_smart(&url, use_proxy, dp, ua.as_deref())
                        }).await {
                            if let (Some(st), Ok(path)) = (sub_app.try_state::<RuntimeState>(), config_file(&sub_app)) {
                                let count = fetched.proxies.len();
                                let mut cfg = st.config.lock().unwrap();
                                if cfg.upsert_subscription_ex(&hop, Some(id), name.clone(), String::new(), fetched.proxies, None, None, None, None, fetched.sub_info).is_ok() {
                                    cfg.reconcile_selections();
                                    let _ = store::save(&path, &cfg);
                                    st.gatekeeper.push_log("info", format!("定时自动刷新订阅「{name}」成功（{count} 个节点）"));
                                    any_updated = true;
                                }
                            }
                        }
                    }
                    if any_updated {
                        if let (Some(st), Ok(dir)) = (sub_app.try_state::<RuntimeState>(), app_data_dir(&sub_app)) {
                            let cfg_clone = st.config.lock().unwrap().clone();
                            if st.mihomo.is_running() {
                                let mihomo = Arc::clone(&st.mihomo);
                                let c = cfg_clone.clone();
                                let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
                            }
                            sync_watchdog(&st, &cfg_clone);
                            emit_overview(&sub_app, &st);
                        }
                    }
                }
            });

            #[cfg(not(target_os = "android"))]
            if initial_cfg.start_minimized {
                if let Some(main_win) = app.get_webview_window("main") {
                    let _ = main_win.hide();
                }
            }

            #[cfg(not(target_os = "android"))]
            if let (Some(widget), Ok(Some(monitor))) = (app.get_webview_window("widget"), app.primary_monitor()) {
                if let Ok(size) = widget.outer_size() {
                    let work = monitor.work_area();
                    let margin = (24.0 * monitor.scale_factor()).round() as i32;
                    let x = (work.position.x + work.size.width as i32 - size.width as i32 - margin).max(work.position.x);
                    let y = (work.position.y + work.size.height as i32 - size.height as i32 - margin).max(work.position.y);
                    let _ = widget.set_position(tauri::PhysicalPosition::new(x, y));
                }
                if !initial_cfg.show_widget_on_start {
                    let _ = widget.hide();
                }
            }

            #[cfg(not(target_os = "android"))]
            if let Some(pop) = app.get_webview_window("quota_pop") {
                let _ = pop.set_ignore_cursor_events(true);
            }

            #[cfg(not(target_os = "android"))]
            {
                let status_item = MenuItem::with_id(app, "status", "○ 内核已停止", false, None::<&str>)?;
                let route_item = MenuItem::with_id(app, "route", "待配置", false, None::<&str>)?;
                let sep1 = PredefinedMenuItem::separator(app)?;
                let core_item = MenuItem::with_id(app, "toggle_core", "▶  启动双跳护航", true, None::<&str>)?;
                let sysproxy_item = MenuItem::with_id(app, "toggle_sysproxy", "    系统代理", true, None::<&str>)?;
                let tun_item = MenuItem::with_id(app, "toggle_tun", "    TUN 虚拟网卡", true, None::<&str>)?;
                let probe_item = MenuItem::with_id(app, "probe_now", "    立即复检出口 IP", true, None::<&str>)?;
                let sep2 = PredefinedMenuItem::separator(app)?;
                let mode_rule_item = MenuItem::with_id(app, "mode_rule", "●  智能分流（国内直连）", true, None::<&str>)?;
                let mode_global_item = MenuItem::with_id(app, "mode_global", "    全局静态", true, None::<&str>)?;
                let mode_direct_item = MenuItem::with_id(app, "mode_direct", "    直连", true, None::<&str>)?;
                let mode_submenu = Submenu::with_items(app, "    出站模式", true, &[&mode_rule_item, &mode_global_item, &mode_direct_item])?;
                let relay_sep = PredefinedMenuItem::separator(app)?;
                let relay_auto_item = MenuItem::with_id(app, "tray_relay_auto", "⚡  自动测速并切最快", true, None::<&str>)?;
                let relay_submenu = Submenu::with_items(app, "    切换中转节点", true, &[&relay_sep, &relay_auto_item])?;
                let ai_ag_item = MenuItem::with_id(app, "tray_ai_antigravity", "    Antigravity", true, None::<&str>)?;
                let ai_cl_item = MenuItem::with_id(app, "tray_ai_claude-desktop", "    Claude Desktop", true, None::<&str>)?;
                let ai_cx_item = MenuItem::with_id(app, "tray_ai_codex-desktop", "    Codex (OpenAI)", true, None::<&str>)?;
                let ai_dv_item = MenuItem::with_id(app, "tray_ai_devin-desktop", "    Devin", true, None::<&str>)?;
                let ai_sep = PredefinedMenuItem::separator(app)?;
                let ai_term_item = MenuItem::with_id(app, "tray_ai_terminal", "    受保护 AI 终端", true, None::<&str>)?;
                let ai_submenu = Submenu::with_items(
                    app,
                    "    AI Cage 快捷启动",
                    true,
                    &[&ai_ag_item, &ai_cl_item, &ai_cx_item, &ai_dv_item, &ai_sep, &ai_term_item],
                )?;
                let copy_env_item = MenuItem::with_id(app, "copy_proxy_env", "    复制终端代理命令", true, None::<&str>)?;
                let sep3 = PredefinedMenuItem::separator(app)?;
                let main_item = MenuItem::with_id(app, "main", "    打开 DuoVect 主界面", true, None::<&str>)?;
                let widget_item = MenuItem::with_id(app, "toggle_widget", "    显示贴边小组件", true, None::<&str>)?;
                let ota_item = MenuItem::with_id(app, "tray_ota", "    检查更新...", true, None::<&str>)?;
                let quit_item = MenuItem::with_id(app, "quit", "    退出 DuoVect", true, None::<&str>)?;
                let menu = Menu::with_items(
                    app,
                    &[
                        &status_item,
                        &route_item,
                        &sep1,
                        &core_item,
                        &sysproxy_item,
                        &tun_item,
                        &probe_item,
                        &sep2,
                        &mode_submenu,
                        &relay_submenu,
                        &ai_submenu,
                        &copy_env_item,
                        &sep3,
                        &main_item,
                        &widget_item,
                        &ota_item,
                        &quit_item,
                    ],
                )?;

                let tray = TrayIconBuilder::new()
                    .icon(tray_icon_img)
                    .tooltip("DuoVect · Net Cage")
                    .menu(&menu)
                    .show_menu_on_left_click(cfg!(target_os = "macos"))
                    .on_tray_icon_event(|tray, event| {
                        #[cfg(not(target_os = "macos"))]
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            show_main(tray.app_handle().clone());
                        }
                        #[cfg(target_os = "macos")]
                        let _ = (tray, event);
                    })
                    .on_menu_event(|app, event| match event.id().as_ref() {
                        "main" => show_main(app.clone()),
                        "toggle_widget" => {
                            if let Some(w) = app.get_webview_window("widget") {
                                let vis = w.is_visible().unwrap_or(false);
                                if vis {
                                    let _ = w.hide();
                                } else {
                                    let _ = w.show();
                                    let _ = w.set_focus();
                                }
                            }
                            if let Some(st) = app.try_state::<RuntimeState>() {
                                let cfg_now = st.config.lock().unwrap().clone();
                                let snap_now = st.gatekeeper.snapshot();
                                update_tray(app, &cfg_now, &snap_now);
                            }
                        }
                        "probe_now" => {
                            if let Some(st) = app.try_state::<RuntimeState>() {
                                st.gatekeeper.trigger_probe();
                            }
                        }
                        "toggle_core" => {
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let Some(st) = app_c.try_state::<RuntimeState>() else { return };
                                if st.mihomo.is_running() {
                                    let mihomo = Arc::clone(&st.mihomo);
                                    let _ = tauri::async_runtime::spawn_blocking(move || mihomo.stop()).await;
                                    diagnostics::invalidate_tun_check_cache();
                                    let cfg = st.config.lock().unwrap().clone();
                                    st.sysproxy.restore_on_exit();
                                    st.sysproxy.disable_if_pointing_to(cfg.daily_port);
                                    sysproxy::flush_system_dns();
                                    sync_watchdog(&st, &cfg);
                                    st.gatekeeper.push_log("info", "已通过托盘菜单停止内置 Mihomo 内核，已恢复直连并刷新 DNS");
                                    emit_overview(&app_c, &st);
                                } else if let Ok(dir) = app_data_dir(&app_c) {
                                    let cfg = st.config.lock().unwrap().clone();
                                    let mihomo = Arc::clone(&st.mihomo);
                                    let c = cfg.clone();
                                    if tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir))
                                        .await
                                        .map(|r| r.is_ok())
                                        .unwrap_or(false)
                                    {
                                        if cfg.system_proxy_enabled {
                                            let _ = st.sysproxy.set_enabled(true, cfg.daily_port);
                                        }
                                        diagnostics::invalidate_tun_check_cache();
                                        sync_watchdog(&st, &cfg);
                                        st.gatekeeper.push_log("ok", "已通过托盘菜单启动内置 Mihomo 内核");
                                        emit_overview(&app_c, &st);
                                    }
                                }
                            });
                        }
                        "toggle_sysproxy" => {
                            if let (Some(st), Ok(path)) = (app.try_state::<RuntimeState>(), config_file(app)) {
                                let (port, next_on) = {
                                    let cfg = st.config.lock().unwrap();
                                    let cur = sysproxy::read_status(cfg.daily_port).matches_hopway;
                                    (cfg.daily_port, !cur)
                                };
                                if st.sysproxy.set_enabled(next_on, port).is_ok() {
                                    {
                                        let mut cfg = st.config.lock().unwrap();
                                        cfg.system_proxy_enabled = next_on;
                                        let _ = store::save(&path, &cfg);
                                    }
                                    st.gatekeeper.push_log("info", if next_on { "已通过托盘开启系统代理" } else { "已通过托盘关闭系统代理" });
                                    emit_overview(app, &st);
                                }
                            }
                        }
                        mode_id @ ("mode_rule" | "mode_global" | "mode_direct") => {
                            let mode = match mode_id {
                                "mode_global" => "global",
                                "mode_direct" => "direct",
                                _ => "rule",
                            };
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let (Some(st), Ok(path), Ok(dir)) = (app_c.try_state::<RuntimeState>(), config_file(&app_c), app_data_dir(&app_c)) else { return };
                                let cfg = {
                                    let mut c = st.config.lock().unwrap();
                                    if c.daily_mode == mode { return; }
                                    c.daily_mode = mode.to_owned();
                                    let _ = store::save(&path, &c);
                                    c.clone()
                                };
                                diagnostics::invalidate_tun_check_cache();
                                if st.mihomo.is_running() {
                                    let mihomo = Arc::clone(&st.mihomo);
                                    let c = cfg.clone();
                                    let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
                                }
                                sync_watchdog(&st, &cfg);
                                st.gatekeeper.push_log("info", format!("已通过托盘切换出站模式：{mode}"));
                                emit_overview(&app_c, &st);
                            });
                        }
                        "toggle_tun" => {
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let (Some(st), Ok(path), Ok(dir)) = (app_c.try_state::<RuntimeState>(), config_file(&app_c), app_data_dir(&app_c)) else { return };
                                let next_tun = !st.config.lock().unwrap().tun_enabled;
                                if next_tun && !firewall::is_elevated() {
                                    #[cfg(target_os = "macos")]
                                    {
                                        let install_res = tauri::async_runtime::spawn_blocking(mihomo_core::install_macos_tun_helper).await;
                                        if !matches!(install_res, Ok(Ok(()))) {
                                            st.gatekeeper.push_log("warn", "已取消安装 macOS TUN Helper，未开启 TUN");
                                            emit_overview(&app_c, &st);
                                            return;
                                        }
                                    }
                                    #[cfg(not(target_os = "macos"))]
                                    {
                                        {
                                            let mut c = st.config.lock().unwrap();
                                            c.tun_enabled = true;
                                            let _ = store::save(&path, &c);
                                        }
                                        st.mihomo.stop();
                                        st.sysproxy.restore_on_exit();
                                        if spawn_elevated_self().is_ok() {
                                            app_c.exit(0);
                                        }
                                        return;
                                    }
                                }
                                let cfg = {
                                    let mut c = st.config.lock().unwrap();
                                    c.tun_enabled = next_tun;
                                    let _ = store::save(&path, &c);
                                    c.clone()
                                };
                                diagnostics::invalidate_tun_check_cache();
                                if st.mihomo.is_running() {
                                    let mihomo = Arc::clone(&st.mihomo);
                                    let c = cfg.clone();
                                    let _ = tauri::async_runtime::spawn_blocking(move || mihomo.start_or_restart(&c, &dir)).await;
                                }
                                sync_watchdog(&st, &cfg);
                                st.gatekeeper.push_log("info", if next_tun { "已通过托盘开启 TUN 虚拟网卡" } else { "已通过托盘关闭 TUN 虚拟网卡" });
                                emit_overview(&app_c, &st);
                            });
                        }
                        "copy_proxy_env" => {
                            if let Some(st) = app.try_state::<RuntimeState>() {
                                let (dp, cp) = {
                                    let c = st.config.lock().unwrap();
                                    (c.daily_port, c.cage_port)
                                };
                                #[cfg(windows)]
                                let cmd_str = format!("$env:HTTP_PROXY='http://127.0.0.1:{dp}'; $env:HTTPS_PROXY='http://127.0.0.1:{dp}'; # Net Cage: 127.0.0.1:{cp}");
                                #[cfg(not(windows))]
                                let cmd_str = format!("export HTTP_PROXY=http://127.0.0.1:{dp} HTTPS_PROXY=http://127.0.0.1:{dp} # Net Cage: 127.0.0.1:{cp}");
                                copy_text_to_clipboard(&cmd_str);
                                st.gatekeeper.push_log("ok", "已复制终端代理环境变量到剪贴板");
                            }
                        }
                        "tray_relay_auto" => {
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let Some(st) = app_c.try_state::<RuntimeState>() else { return };
                                let _ = auto_refresh_and_pick_fastest(&app_c, &st).await;
                            });
                        }
                        "tray_ai_terminal" => {
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let Some(st) = app_c.try_state::<RuntimeState>() else { return };
                                let cage_port = st.config.lock().unwrap().cage_port;
                                let gate_open = st.gatekeeper.snapshot().state == "open";
                                if gate_open {
                                    let _ = launcher::launch_caged_terminal(cage_port, "Asia/Tokyo");
                                } else {
                                    show_main(app_c);
                                }
                            });
                        }
                        "tray_ota" => {
                            let app_c = app.clone();
                            tauri::async_runtime::spawn(async move {
                                let Some(st) = app_c.try_state::<RuntimeState>() else { return };
                                let (status, ready_path) = {
                                    let ota = st.ota_state.lock().unwrap();
                                    (ota.status.clone(), ota.ready_path.clone())
                                };
                                match status.as_str() {
                                    "ready" => {
                                        if !launched_ids(&st).is_empty() {
                                            show_main(app_c);
                                        } else if let Some(p) = ready_path {
                                            let pb = PathBuf::from(p);
                                            if pb.is_file() {
                                                let _ = apply_verified_update_path(&app_c, &st, &pb);
                                            } else {
                                                show_main(app_c);
                                            }
                                        }
                                    }
                                    "available" | "downloading" => show_main(app_c),
                                    _ => {
                                        if let Ok(res) = run_ota_check_and_prefetch(&app_c, &st, true).await {
                                            if res.has_update {
                                                show_main(app_c);
                                            }
                                        }
                                    }
                                }
                            });
                        }
                        "quit" => {
                            if let Some(st) = app.try_state::<RuntimeState>() {
                                cleanup_on_exit(&st);
                            }
                            app.exit(0);
                        }
                        other => {
                            if let Some(idx_str) = other.strip_prefix("tray_relay_") {
                                if let Ok(idx) = idx_str.parse::<usize>() {
                                    let chosen = app
                                        .try_state::<TrayHandles>()
                                        .and_then(|h| h.0.lock().ok().and_then(|g| g.as_ref().and_then(|t| t.relay_items.get(idx).map(|(_, n)| n.clone()))));
                                    if let Some(relay_name) = chosen {
                                        let app_c = app.clone();
                                        tauri::async_runtime::spawn(async move {
                                            let (Some(st), Ok(path)) = (app_c.try_state::<RuntimeState>(), config_file(&app_c)) else { return };
                                            {
                                                let mut c = st.config.lock().unwrap();
                                                c.active_relay = Some(relay_name.clone());
                                                let _ = store::save(&path, &c);
                                            }
                                            if st.mihomo.is_running() {
                                                let _ = st.mihomo.hot_swap_relay(&relay_name, false).await;
                                            }
                                            st.gatekeeper.push_log("info", format!("已通过托盘热切中转节点 → {relay_name}"));
                                            st.gatekeeper.trigger_probe();
                                            emit_overview(&app_c, &st);
                                        });
                                    }
                                }
                            } else if let Some(app_id) = other.strip_prefix("tray_ai_") {
                                let app_id_owned = app_id.to_owned();
                                let app_c = app.clone();
                                tauri::async_runtime::spawn(async move {
                                    let Some(st) = app_c.try_state::<RuntimeState>() else { return };
                                    if !st.gatekeeper.is_open() {
                                        show_main(app_c);
                                        return;
                                    }
                                    let _ = launch_or_focus_caged_inner(&app_c, &st, app_id_owned, None, None).await;
                                });
                            }
                        }
                    })
                    .build(app)?;

                *app.state::<TrayHandles>().0.lock().unwrap() = Some(TrayInner {
                    tray,
                    status_item,
                    route_item,
                    core_item,
                    sysproxy_item,
                    tun_item,
                    probe_item,
                    mode_submenu,
                    mode_rule_item,
                    mode_global_item,
                    mode_direct_item,
                    relay_submenu,
                    relay_items: Vec::new(),
                    relay_sep,
                    relay_auto_item,
                    ai_submenu,
                    ai_term_item,
                    copy_env_item,
                    main_item,
                    widget_item,
                    ota_item,
                    quit_item,
                    last_visual: Some((
                        tray_icon::TrayVisualState::Stopped,
                        initial_tray_style.0,
                        initial_tray_style.1,
                    )),
                    last_tooltip: "DuoVect · Net Cage".into(),
                    last_relay_names: Vec::new(),
                });
                if let Some(st) = app.try_state::<RuntimeState>() {
                    let cfg_now = st.config.lock().unwrap().clone();
                    let snap_now = st.gatekeeper.snapshot();
                    update_tray(app.handle(), &cfg_now, &snap_now);
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(target_os = "android")]
            {
                let _ = (window, event);
            }
            #[cfg(not(target_os = "android"))]
            {
            #[cfg(windows)]
            if matches!(event, tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }) {
                update_window_region(window, None);
            }
            if matches!(event, tauri::WindowEvent::ThemeChanged(_) | tauri::WindowEvent::ScaleFactorChanged { .. }) {
                if let Some(st) = window.app_handle().try_state::<RuntimeState>() {
                    let cfg_now = st.config.lock().unwrap().clone();
                    let snap_now = st.gatekeeper.snapshot();
                    update_tray(window.app_handle(), &cfg_now, &snap_now);
                }
            }
            if window.label() == "widget" {
                if let tauri::WindowEvent::Moved(_) = event {
                    let app_handle = window.app_handle().clone();
                    if let Some(ws) = app_handle.try_state::<WidgetDockState>() {
                        let seq_opt = {
                            let mut g = ws.0.lock().unwrap();
                            if g.expanded || std::time::Instant::now() < g.ignore_move_until {
                                None
                            } else {
                                g.move_seq = g.move_seq.wrapping_add(1);
                                Some(g.move_seq)
                            }
                        };
                        if let Some(seq) = seq_opt {
                            tauri::async_runtime::spawn(async move {
                                // On Windows wait for mouse release + 70ms; on macOS settle 260ms after last move event
                                let mut waited = 0u32;
                                while is_left_mouse_down() && waited < 600 {
                                    tokio::time::sleep(std::time::Duration::from_millis(40)).await;
                                    waited += 1;
                                }
                                let settle_ms = if cfg!(windows) { 70 } else { 260 };
                                tokio::time::sleep(std::time::Duration::from_millis(settle_ms)).await;
                                let Some(ws) = app_handle.try_state::<WidgetDockState>() else { return };
                                let still_latest = {
                                    let g = ws.0.lock().unwrap();
                                    g.move_seq == seq && !g.expanded
                                };
                                if still_latest && !is_left_mouse_down() {
                                    evaluate_widget_snap(&app_handle);
                                }
                            });
                        }
                    }
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == "main" {
                    let lightweight = window
                        .app_handle()
                        .try_state::<RuntimeState>()
                        .map(|st| st.config.lock().unwrap().lightweight_mode)
                        .unwrap_or(false);
                    if lightweight {
                        let _ = window.destroy();
                    } else {
                        let _ = window.hide();
                    }
                } else {
                    let _ = window.hide();
                }
            }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            import_from_clash_verge,
            save_subscription,
            refresh_subscription,
            refresh_all_subscriptions,
            toggle_subscription_enabled,
            delete_subscription,
            save_custom_proxy,
            delete_custom_proxy,
            select_relay,
            toggle_fallback_star,
            select_exit,
            update_settings,
            start_core,
            stop_core,
            download_core,
            download_geodata,
            test_single_relay_delay,
            test_relay_delays,
            get_logs,
            clear_logs,
            open_logs_folder,
            set_launch_at_login,
            set_system_proxy,
            probe_now,
            drill_trip,
            save_caged_app,
            remove_caged_app,
            apply_firewall_lock,
            list_firewall_rules,
            remove_legacy_ai_locks,
            remove_firewall_lock,
            clear_all_firewall_locks,
            import_portable_seed,
            check_update,
            maybe_background_check_update,
            apply_ready_update,
            download_and_install_update,
            launch_android_ai_app,
            launch_caged,
            close_caged_app,
            launch_caged_terminal,
            show_main,
            hide_main,
            minimize_main,
            toggle_maximize_main,
            show_widget,
            hide_widget,
            get_widget_dock,
            set_widget_dock,
            set_widget_peek_open,
            set_widget_quota_pop,
            quick_recover_relay,
            snap_widget_after_drag,
            set_widget_expanded,
            relaunch_as_admin,
            list_active_connections,
            add_bypass_rule,
            remove_bypass_rule,
            trace_domain_route,
            run_ai_leak_audit,
            run_bandwidth_test,
            get_failover_events,
            clear_failover_events,
            set_elevated_service_task,
            webdav_push_sync,
            webdav_pull_sync,
            sync_dev_tool_proxies,
            get_ai_quota,
        ])
        .build(tauri::generate_context!())
        .expect("DuoVect failed to build")
        .run(|app_handle, event| {
            match event {
                tauri::RunEvent::ExitRequested { api, .. } => {
                    // Keep tray + Mihomo + Gatekeeper alive when lightweight mode destroys the main window
                    if let Some(st) = app_handle.try_state::<RuntimeState>() {
                        if !st.exit_cleaned.load(Ordering::SeqCst) {
                            api.prevent_exit();
                        }
                    }
                }
                tauri::RunEvent::Exit => {
                    if let Some(st) = app_handle.try_state::<RuntimeState>() {
                        cleanup_on_exit(&st);
                    }
                }
                _ => {}
            }
        });
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::resolve_snapped_dock;

    #[test]
    fn resolve_snapped_dock_preserves_peek_mode() {
        // Stays in peek when snapped to right edge
        assert_eq!(resolve_snapped_dock("peek", 200, 800, 0, 72, 84), "peek");
        // Switches to right normally when not in peek
        assert_eq!(resolve_snapped_dock("float", 200, 800, 0, 72, 84), "right");
        // Switches to left or top if dragged to those edges
        assert_eq!(resolve_snapped_dock("peek", 200, 10, 800, 72, 84), "left");
        assert_eq!(resolve_snapped_dock("peek", 12, 400, 400, 72, 84), "top");
        // Unsnaps to float when pulled past unsnap distance
        assert_eq!(resolve_snapped_dock("peek", 200, 300, 300, 72, 84), "float");
        // Keeps current dock in deadzone between snap and unsnap
        assert_eq!(resolve_snapped_dock("peek", 200, 300, 78, 72, 84), "peek");
    }

    #[test]
    fn migrates_legacy_hopway_data_dir_once() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("com.kuaige.hopway");
        let new_dir = root.path().join("com.kuaige.duovect");
        std::fs::create_dir_all(legacy.join("runtime")).unwrap();
        std::fs::write(legacy.join("hopway-v2.dat"), b"vault-data").unwrap();
        std::fs::write(legacy.join(".hopway-vault.key"), b"key-data").unwrap();
        std::fs::write(legacy.join("runtime/config.yaml"), b"port: 7897").unwrap();
        std::fs::write(legacy.join("runtime/mihomo.log"), b"old-log").unwrap();

        super::migrate_legacy_hopway_data_dir(&new_dir);
        assert_eq!(std::fs::read(new_dir.join("hopway-v2.dat")).unwrap(), b"vault-data");
        assert_eq!(std::fs::read(new_dir.join(".hopway-vault.key")).unwrap(), b"key-data");
        assert!(new_dir.join("runtime/config.yaml").is_file());
        assert!(!new_dir.join("runtime/mihomo.log").exists());
        assert!(legacy.join("hopway-v2.dat").is_file());
    }
}
