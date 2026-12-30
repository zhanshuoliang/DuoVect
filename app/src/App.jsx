import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  IconAdjustmentsHorizontal, IconAlertTriangleFilled, IconArrowRight, IconArrowsShuffle,
  IconBoltFilled, IconBrandOpenai, IconCheck, IconChevronRight, IconCompass, IconCopy, IconCpu,
  IconDeviceDesktop, IconExternalLink, IconFileText, IconFolder, IconFolderOpen, IconGauge,
  IconLoader2, IconLock, IconMinus, IconMoon, IconMoonFilled, IconPencil,
  IconPlayerPauseFilled, IconPlayerPlayFilled, IconPlus, IconRefresh, IconSearch, IconSettings,
  IconShieldCheck, IconSquare, IconStar, IconStarFilled, IconSun, IconSunFilled, IconTerminal2, IconTrash,
  IconWorld, IconX,
} from "@tabler/icons-react";
import "flag-icons/css/flag-icons.min.css";
import flagCountries from "flag-icons/country.json";
import { CagedAppModal, CustomProxyModal, SubscriptionModal } from "./Modals.jsx";
import { ObsidianDashboard } from "./ObsidianDashboard.jsx";
import { ProcessHopTopology } from "./ProcessHopTopology.jsx";
import { AiQuotaPage } from "./AiQuotaPage.jsx";
import titleLight from "./assets/duovect/title-on-light.svg";
import titleDark from "./assets/duovect/title-on-dark.svg";
import { LANG_KEY, makeT, resolveLang } from "./i18n.js";
import {
  AddProfileMenuDialog, CoreLogsSheet, FirewallSheet,
  RulesSheet,
} from "./SideSheets.jsx";

const native = isTauri();
const widgetView = new URLSearchParams(window.location.search).get("view") === "widget";
const knownFlags = new Set(flagCountries.map((c) => c.code));

const THEME_MODE_KEY = "hopway:m3-theme-mode";
const SEED_KEY = "hopway:m3-seed";

const DEMO_OVERVIEW = {
  store: {
    relaySubscriptions: [{ id: "rsub-demo", name: "良心云主力订阅", nodeCount: 8, updatedAt: 1763694000, enabled: true, urlHint: "https://sub.example.com/•••" }],
    relayNodes: [
      { name: "香港高速 01", protocol: "vless", region: "hk", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "香港高速 01", starred: false, hostHint: "•••.example.com" },
      { name: "香港高速 03", protocol: "vless", region: "hk", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "香港高速 03", starred: true, hostHint: "•••.example.com" },
      { name: "香港 IPLC 05", protocol: "trojan", region: "hk", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "香港 IPLC 05", starred: true, hostHint: "•••.example.com" },
      { name: "日本东京 01", protocol: "vless", region: "jp", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "日本东京 01", starred: true, hostHint: "•••.example.com" },
      { name: "新加坡 BGP 02", protocol: "vmess", region: "sg", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "新加坡 BGP 02", starred: false, hostHint: "•••.example.com" },
      { name: "台湾原生 01", protocol: "vless", region: "tw", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "台湾原生 01", starred: false, hostHint: "•••.example.com" },
      { name: "美国洛杉矶 01", protocol: "hysteria2", region: "us", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "美国洛杉矶 01", starred: false, hostHint: "•••.example.com" },
      { name: "香港备用 08", protocol: "ss", region: "hk", sourceId: "rsub-demo", sourceName: "良心云主力订阅", sourceKind: "subscription", refKey: "香港备用 08", starred: false, hostHint: "•••.example.com" },
    ],
    activeRelay: "香港高速 03",
    fallbackEnabled: true,
    autoRefreshOnFail: true,
    fallbackPool: ["香港高速 03", "香港 IPLC 05", "日本东京 01"],
    exitSubscriptions: [],
    exitNodes: [{ name: "Static-ISP-01", protocol: "socks5", region: "jp", sourceId: "enode-demo", sourceName: "静态/自定义出口", sourceKind: "custom", refKey: "custom:enode-demo", starred: false, hostHint: "203.0.113.10:••••" }],
    activeExitRef: "custom:enode-demo",
    activeExitName: "Static-ISP-01",
    activeExitProtocol: "socks5",
    activeExitRegion: "jp",
    effectivePinnedIp: "203.0.113.10",
    manualPinnedIp: null,
    cagePort: 17899,
    mihomoCagePort: 17891,
    dailyPort: 7897,
    controllerPort: 19097,
    dailyMode: "rule",
    tunEnabled: true,
    probeIntervalSecs: 15,
    recoveryThreshold: 2,
    customDailyRules: [],
    coreBinaryOverride: null,
    theme: "light",
    autoStartCore: true,
    startMinimized: false,
    showWidgetOnStart: true,
    androidVpnMode: "ai_only",
    androidAiPackages: [
      "com.anthropic.claude",
      "com.openai.chatgpt",
      "com.google.android.apps.bard",
      "ai.perplexity.app.android",
      "ai.x.grok",
      "com.quora.poe",
      "com.microsoft.copilot",
    ],
    androidBypassPackages: [],
    cagedApps: [
      { id: "antigravity", name: "Antigravity", kind: "antigravity", exePath: "%LOCALAPPDATA%\\Programs\\Antigravity\\Antigravity.exe", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
      { id: "claude-desktop", name: "Claude Desktop", kind: "claude_desktop", exePath: "%LOCALAPPDATA%\\AnthropicClaude\\claude.exe", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
      { id: "codex-desktop", name: "Codex (OpenAI)", kind: "codex_desktop", exePath: "", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
      { id: "devin-desktop", name: "Devin", kind: "devin_desktop", exePath: "", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
      { id: "orca-desktop", name: "Orca", kind: "orca_desktop", exePath: "", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
      { id: "clean-browser", name: "纯净检测浏览器", kind: "clean_browser", exePath: "", injectChromiumFlags: true, lang: "en-US", timezone: "Asia/Tokyo" },
    ],
  },
  core: { running: true, binaryPath: "core\\mihomo.exe", binarySource: "DuoVect 独立内置内核", geodataReady: true, geodataFiles: ["geosite-private.mrs", "geosite-cn.mrs", "geoip-cn.mrs"], controllerPort: 19097, dailyPort: 7897, mihomoCagePort: 17891, lastError: null, configReady: true },
  gate: {
    state: "open", cagePort: 17899, upstreamPort: 17891, pinnedIp: "203.0.113.10", observedIp: "203.0.113.10", observedCountry: "jp", activeConnections: 3, recoveryHits: 2, recoveryThreshold: 2, lastCheckedAt: Math.floor(Date.now() / 1000), tripReason: null,
    auditLogs: [
      { id: 2, timestamp: Math.floor(Date.now() / 1000), level: "ok", message: "出口校验通过：203.0.113.10 == 锁定静态 IP，Net Cage 放行中" },
      { id: 1, timestamp: Math.floor(Date.now() / 1000) - 30, level: "ok", message: "内置 Mihomo 启动成功（日常 :7897 / Net Cage 上游 :17891）" },
    ],
  },
  systemProxy: { enabled: true, server: "127.0.0.1:7897", matchesHopway: true },
  detected: {
    antigravityFound: true, antigravityExes: [],
    claudeDesktopFound: true, claudeDesktopExes: [],
    codexDesktopFound: true, codexDesktopExes: [],
    devinDesktopFound: true, devinDesktopExes: [],
    orcaDesktopFound: true, orcaDesktopExes: [],
    appIcons: {},
    cleanBrowserPath: "msedge.exe", cleanBrowserName: "Microsoft Edge",
  },
  platform: "windows",
  androidAiApps: [],
  launchedCageAppIds: [],
  vergeImportAvailable: true,
  isElevated: true,
  launchAtLogin: false,
};

function AiAppIcon({ kind, name, iconSrc, accent }) {
  if (iconSrc) {
    return <img className="fc-ai-icon-img" src={iconSrc} alt={name} draggable={false} />;
  }
  switch (kind) {
    case "antigravity":
      return (
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M12 3.2L19.2 19.6C19.5 20.3 18.8 21 18.1 20.6L12 17.2L5.9 20.6C5.2 21 4.5 20.3 4.8 19.6L12 3.2Z" fill={accent} fillOpacity="0.18" stroke={accent} strokeWidth="1.9" strokeLinejoin="round" />
          <circle cx="12" cy="12.2" r="2.2" fill={accent} />
        </svg>
      );
    case "claude_desktop":
      return (
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <path d="M12 3.5V20.5M4.6 7.8L19.4 16.2M19.4 7.8L4.6 16.2" stroke={accent} strokeWidth="2.3" strokeLinecap="round" />
          <circle cx="12" cy="12" r="2.6" fill={accent} />
        </svg>
      );
    case "codex_desktop":
      return <IconBrandOpenai size={22} stroke={1.85} style={{ color: accent }} />;
    case "devin_desktop":
      return (
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <rect x="4" y="4" width="16" height="16" rx="4.5" fill={accent} fillOpacity="0.16" stroke={accent} strokeWidth="1.9" />
          <path d="M8.5 9.2L11.6 12L8.5 14.8M13 14.8H16" stroke={accent} strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      );
    case "orca_desktop":
      return (
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <circle cx="12" cy="12" r="8.2" fill={accent} fillOpacity="0.16" stroke={accent} strokeWidth="1.9" />
          <path d="M7.8 13.5C9.2 9.4 13.2 8.2 16.4 10.5C14.1 11.1 12.6 12.7 12.2 15.2C10.5 15.1 8.9 14.5 7.8 13.5Z" fill={accent} />
        </svg>
      );
    default:
      return <IconCpu size={22} stroke={1.8} style={{ color: accent }} />;
  }
}

function fmtDateTime(ts) {
  if (!ts) return "—";
  const d = new Date(ts * 1000);
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const dd = String(d.getDate()).padStart(2, "0");
  const hh = String(d.getHours()).padStart(2, "0");
  const mi = String(d.getMinutes()).padStart(2, "0");
  const ss = String(d.getSeconds()).padStart(2, "0");
  return `${mm}-${dd} ${hh}:${mi}:${ss}`;
}

function Flag({ code }) {
  if (!code || !knownFlags.has(code)) return <IconWorld size={16} stroke={1.8} />;
  return <span className={`hw-flag fi fi-${code}`} />;
}

function fmtTime(ts) {
  if (!ts) return "尚未检测";
  return new Date(ts * 1000).toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
}

function fmtUptime(secs) {
  const h = String(Math.floor(secs / 3600)).padStart(2, "0");
  const m = String(Math.floor((secs % 3600) / 60)).padStart(2, "0");
  const s = String(secs % 60).padStart(2, "0");
  return `${h}:${m}:${s}`;
}

function fmtBytes(bytes) {
  if (!bytes || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i += 1;
  }
  return `${v >= 100 ? v.toFixed(0) : v >= 10 ? v.toFixed(1) : v.toFixed(2)} ${units[i]}`;
}

function fmtDate(ts) {
  if (!ts) return "长期有效";
  try {
    const d = new Date(ts * 1000);
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  } catch {
    return "—";
  }
}

function fmtRelativeTime(ts) {
  if (!ts) return "未更新";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diff < 60) return "刚刚";
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`;
  return `${Math.floor(diff / 86400)} 天前`;
}

function stateVisual(gateState) {
  switch (gateState) {
    case "open": return { cls: "ok", label: "出口已锁定", short: "已锁定" };
    case "tripped": return { cls: "err", label: "已熔断拦截", short: "已熔断" };
    case "recovering": return { cls: "warn", label: "自动恢复复检中", short: "复检中" };
    case "verifying": return { cls: "warn", label: "正在校验出口", short: "校验中" };
    case "unconfigured": return { cls: "neutral", label: "待配置静态出口", short: "待配置" };
    default: return { cls: "err", label: "内核未启动", short: "已停止" };
  }
}

function dragWindow(event) {
  if (native && event.button === 0 && !event.target.closest("button, select, input, textarea, label")) {
    getCurrentWindow().startDragging();
  }
}

function resolveTheme(mode) {
  if (mode === "dark" || mode === "light") return mode;
  return window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

const SEED_OPTIONS = [
  { id: "blue", label: "海蓝", color: "#1a73e8" },
  { id: "rose", label: "柔粉玫瑰", color: "#c93b6b" },
  { id: "terracotta", label: "暖陶土", color: "#c2542b" },
  { id: "emerald", label: "翡翠绿", color: "#0b7a54" },
  { id: "violet", label: "靛紫", color: "#5b46d6" },
];

const RAIL_ITEMS = [
  { id: "dashboard", label: "仪表盘", icon: IconGauge },
  { id: "proxies", label: "代理", icon: IconWorld },
  { id: "ai-cage", label: "AI Cage", icon: IconCpu },
  { id: "quota", label: "额度", icon: IconBoltFilled },
  { id: "profiles", label: "配置", icon: IconFolder },
  { id: "logs", label: "日志", icon: IconFileText },
  { id: "settings", label: "设置", icon: IconSettings },
];

function WidgetParticleCanvas({ orientation, state, speedBps, theme }) {
  const canvasRef = useRef(null);
  const propsRef = useRef({ orientation, state, speedBps, theme });
  propsRef.current = { orientation, state, speedBps, theme };

  useEffect(() => {
    const cv = canvasRef.current;
    if (!cv) return;
    if (typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    const isV = orientation === "v";
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    let w = cv.clientWidth || (isV ? 48 : 204);
    let h = cv.clientHeight || (isV ? 320 : 36);
    const ctx = cv.getContext("2d");
    if (!ctx) return;

    const particles = Array.from({ length: isV ? 18 : 14 }, () => ({
      x: Math.random() * w,
      y: Math.random() * h,
      r: 0.7 + Math.random() * 0.9,
      vy: 0.08 + Math.random() * 0.14,
      vx: 0.32 + Math.random() * 0.42,
      phase: Math.random() * Math.PI * 2,
    }));

    const syncSize = () => {
      const nextW = Math.max(1, Math.round(cv.clientWidth || (isV ? 48 : 204)));
      const nextH = Math.max(1, Math.round(cv.clientHeight || (isV ? 320 : 36)));
      if (nextW === w && nextH === h && cv.width === nextW * dpr && cv.height === nextH * dpr) {
        return;
      }
      const scaleX = w > 0 ? nextW / w : 1;
      const scaleY = h > 0 ? nextH / h : 1;
      w = nextW;
      h = nextH;
      cv.width = Math.round(w * dpr);
      cv.height = Math.round(h * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      for (const p of particles) {
        p.x = Math.min(w - 2, Math.max(2, p.x * scaleX));
        p.y = Math.min(h - 2, Math.max(2, p.y * scaleY));
      }
    };

    cv.width = Math.round(w * dpr);
    cv.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const ro = typeof ResizeObserver !== "undefined" ? new ResizeObserver(syncSize) : null;
    ro?.observe(cv);

    let rafId = 0;
    let t = 0;
    const tick = () => {
      t += 0.016;
      const cur = propsRef.current;
      ctx.clearRect(0, 0, w, h);
      if (cur.state !== "off") {
        const bps = cur.speedBps || 0;
        const speedMult = cur.state === "tripped" ? 1.55 : bps >= 1024 * 1024 ? 1.9 : bps >= 100 * 1024 ? 1.25 : 0.9;
        const rgb = cur.state === "tripped"
          ? "244, 63, 94"
          : cur.state === "warn"
            ? "245, 158, 11"
            : cur.theme === "light"
              ? "16, 185, 129"
              : "46, 229, 157";

        for (const p of particles) {
          if (isV) {
            p.y -= p.vy * speedMult;
            p.x += Math.sin(t * 0.9 + p.phase) * 0.16;
            if (p.y < -4) {
              p.y = h + 4;
              p.x = 6 + Math.random() * Math.max(8, w - 12);
            }
            if (p.x < -2) p.x = w + 2;
            if (p.x > w + 2) p.x = -2;
          } else {
            p.x += p.vx * speedMult;
            p.y += Math.sin(t * 1.1 + p.phase) * 0.1;
            if (p.x > w + 4) {
              p.x = -4;
              p.y = 6 + Math.random() * Math.max(8, h - 12);
            }
            if (p.y < -2) p.y = h + 2;
            if (p.y > h + 2) p.y = -2;
          }
          const twinkle = Math.sin(t * 1.7 + p.phase) ** 2;
          const alpha = 0.15 + 0.47 * twinkle * (bps >= 1024 * 1024 ? 1 : 0.88);
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
          ctx.fillStyle = `rgba(${rgb}, ${alpha.toFixed(3)})`;
          ctx.fill();
        }
      }
      rafId = requestAnimationFrame(tick);
    };
    rafId = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(rafId);
      ro?.disconnect();
    };
  }, [orientation]);

  return <canvas ref={canvasRef} className="dv-fx-canvas" />;
}

export function App() {
  const [overview, setOverview] = useState(DEMO_OVERVIEW);
  const [firewallRules, setFirewallRules] = useState([]);
  const [firewallRevision, setFirewallRevision] = useState(0);
  const [page, setPage] = useState("dashboard");
  const [navGroupsOpen, setNavGroupsOpen] = useState({ core: true, system: true });
  const [proxyTab, setProxyTab] = useState("relay"); // "relay" | "exit" | "fallback"
  const [cageTab, setCageTab] = useState("apps"); // "apps" | "env" | "verify"
  const [profilesTab, setProfilesTab] = useState("relay"); // "relay" | "exit" | "import"
  const [busy, setBusy] = useState(false);
  const [toast, setToast] = useState("");
  const [maximized, setMaximized] = useState(false);

  // Midnight Emerald theme mode (default Dark) & dynamic seed (default Emerald)
  const [themeMode, setThemeMode] = useState(() => localStorage.getItem(THEME_MODE_KEY) || "dark");
  const [seed, setSeed] = useState(() => localStorage.getItem(SEED_KEY) || "emerald");
  const [resolvedTheme, setResolvedTheme] = useState(() => resolveTheme(localStorage.getItem(THEME_MODE_KEY) || "dark"));

  // Live Mihomo traffic telemetry & 56-point mirrored waveform history
  const [traffic, setTraffic] = useState({ downloadBps: 0, uploadBps: 0, totalBytes: 0, activeConnections: 0 });
  const [waveform, setWaveform] = useState(() => Array.from({ length: 56 }, () => ({ dl: 0, ul: 0 })));

  // Cross-platform OTA updater state
  const [otaInfo, setOtaInfo] = useState(null);
  const [otaChecking, setOtaChecking] = useState(false);
  const [otaInstalling, setOtaInstalling] = useState(false);
  const [otaUrlInput, setOtaUrlInput] = useState("");
  const [otaProgress, setOtaProgress] = useState(null);
  const [dismissedOtaVersion, setDismissedOtaVersion] = useState("");
  const [webdavUrlInput, setWebdavUrlInput] = useState("");
  const [webdavUserInput, setWebdavUserInput] = useState("");
  const [webdavPassInput, setWebdavPassInput] = useState("");
  const [webdavPathInput, setWebdavPathInput] = useState("duovect-sync.dat");

  // Proxies search/filter & latency
  const [searchText, setSearchText] = useState("");
  const [regionFilter, setRegionFilter] = useState("all");
  const [delays, setDelays] = useState({});
  const [testingDelays, setTestingDelays] = useState(false);
  const [testingNode, setTestingNode] = useState(null);
  const [pendingDelayNodes, setPendingDelayNodes] = useState(() => new Set());
  const [refreshingSubId, setRefreshingSubId] = useState(null);
  const [manualPinInput, setManualPinInput] = useState("");
  const [dailyPortInput, setDailyPortInput] = useState("7897");
  const wasDraggedRef = useRef(false);

  // Persistent Logs & Insights tab state
  const [logsSubTab, setLogsSubTab] = useState("logs"); // "logs" | "connections" | "diagnostics" | "failover"
  const [logsSnap, setLogsSnap] = useState({ entries: [], filePath: "", fileBytes: 0, maxBytes: 1024 * 1024 });
  const [logLevelFilter, setLogLevelFilter] = useState("all");
  const [logSearch, setLogSearch] = useState("");
  const [connSnap, setConnSnap] = useState({ uploadTotal: 0, downloadTotal: 0, connections: [], customRules: [] });
  const [connSearch, setConnSearch] = useState("");
  const [connRouteFilter, setConnRouteFilter] = useState("all");
  const [connViewMode, setConnViewMode] = useState("topo"); // "topo" | "cards" | "list"
  const [traceDomain, setTraceDomain] = useState("claude.ai");
  const [traceLoading, setTraceLoading] = useState(false);
  const [traceResult, setTraceResult] = useState(null);
  const [auditLoading, setAuditLoading] = useState(false);
  const [auditReport, setAuditReport] = useState(null);
  const [speedTesting, setSpeedTesting] = useState(false);
  const [speedResult, setSpeedResult] = useState(null);
  const [failoverEvents, setFailoverEvents] = useState([]);
  const [androidPkgInput, setAndroidPkgInput] = useState("");
  const [settingsTab, setSettingsTab] = useState("general");
  const [quotaRange, setQuotaRange] = useState("today");
  const [quotaSnap, setQuotaSnap] = useState(null);
  const [quotaLoading, setQuotaLoading] = useState(false);
  const [langMode, setLangMode] = useState(() => localStorage.getItem(LANG_KEY) || "auto");
  const resolvedLang = useMemo(() => resolveLang(langMode), [langMode]);
  const t = useMemo(() => makeT(resolvedLang), [resolvedLang]);
  const seedFileRef = useRef(null);
  const isAndroid = overview.platform === "android";

  // Session uptime timer for FlClash Extended FAB
  const [startedAt, setStartedAt] = useState(() => Math.floor(Date.now() / 1000));
  const [uptimeSecs, setUptimeSecs] = useState(0);

  // Side Sheets & Dialogs
  const [activeSheet, setActiveSheet] = useState(null); // "theme" | "checkup" | "rules" | "firewall" | "core" | null
  const [addProfileMenu, setAddProfileMenu] = useState(false);
  const [subModal, setSubModal] = useState(null);
  const [proxyModal, setProxyModal] = useState(null);
  const [appModal, setAppModal] = useState(null);
  const [takeoverPrompt, setTakeoverPrompt] = useState(null);

  // Floating widget dock & expand state ("float" | "top" | "right" | "left")
  const [widgetDock, setWidgetDock] = useState("float");
  const [widgetExpanded, setWidgetExpanded] = useState(false);
  const [widgetPeekOpen, setWidgetPeekOpen] = useState(false);
  const [widgetIpCopied, setWidgetIpCopied] = useState(false);
  const [widgetRecovering, setWidgetRecovering] = useState(false);
  const [hoveredQuotaId, setHoveredQuotaId] = useState(null);
  const peekLeaveTimerRef = useRef(null);
  const quotaHoverTimerRef = useRef(null);
  const quotaHoverOpenRef = useRef(false);
  const hoverSeqRef = useRef(0);

  useEffect(() => () => {
    if (quotaHoverTimerRef.current) clearTimeout(quotaHoverTimerRef.current);
  }, []);

  const showToast = useCallback((msg) => {
    setToast(msg);
    window.clearTimeout(window.__hwToastTimer);
    window.__hwToastTimer = window.setTimeout(() => setToast(""), 3000);
  }, []);

  // Apply Material You theme & seed to documentElement + sync across windows via storage event
  useEffect(() => {
    const apply = () => {
      const next = resolveTheme(themeMode);
      setResolvedTheme(next);
      document.documentElement.dataset.theme = next;
      document.documentElement.dataset.seed = seed;
    };
    apply();
    const mq = window.matchMedia ? window.matchMedia("(prefers-color-scheme: dark)") : null;
    if (mq) mq.addEventListener("change", apply);
    const onStorage = (e) => {
      if (e.key === THEME_MODE_KEY && e.newValue) setThemeMode(e.newValue);
      if (e.key === SEED_KEY && e.newValue) setSeed(e.newValue);
      if (e.key === LANG_KEY && e.newValue) setLangMode(e.newValue);
    };
    window.addEventListener("storage", onStorage);
    return () => {
      if (mq) mq.removeEventListener("change", apply);
      window.removeEventListener("storage", onStorage);
    };
  }, [themeMode, seed]);

  // Live ticking session timer when Mihomo is running
  useEffect(() => {
    if (!overview.core.running) {
      setUptimeSecs(0);
      return;
    }
    const tick = () => setUptimeSecs(Math.max(0, Math.floor(Date.now() / 1000) - startedAt));
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [overview.core.running, startedAt]);

  const refresh = useCallback(async () => {
    if (!native) return;
    try {
      const data = await invoke("get_overview");
      setOverview(data);
      setManualPinInput(data.store.manualPinnedIp || "");
      setDailyPortInput(String(data.store.dailyPort || 7897));
      setOtaUrlInput(data.store.updateManifestUrl || "");
      setWebdavUrlInput(data.store.webdavUrl || "");
      setWebdavUserInput(data.store.webdavUsername || "");
      setWebdavPathInput(data.store.webdavPath || "duovect-sync.dat");
      if (data.store.uiLanguage) {
        setLangMode(data.store.uiLanguage);
        localStorage.setItem(LANG_KEY, data.store.uiLanguage);
      }
    } catch (err) {
      showToast(String(err));
    }
  }, [showToast]);

  useEffect(() => {
    if (!native || widgetView || !["settings", "ai-cage"].includes(page)) return;
    let active = true;
    // Audit legacy and optional process rules outside the normal launch path.
    invoke("list_firewall_rules").then((rules) => {
      if (active) setFirewallRules(rules);
    }).catch((err) => {
      if (active && activeSheet === "firewall") showToast(String(err));
    });
    return () => { active = false; };
  }, [page, activeSheet, firewallRevision, showToast]);

  function changeFirewall(command, args, message) {
    if (!native) return;
    void runAction(async () => {
      try {
        await invoke(command, args);
      } finally {
        setFirewallRevision((v) => v + 1);
      }
    }, message).catch(() => {});
  }

  const refreshLogs = useCallback(async () => {
    if (!native) {
      setLogsSnap({
        entries: (overview.gate.auditLogs || []).map((ev) => ({ ...ev, category: "system" })),
        filePath: "%APPDATA%\\com.kuaige.hopway\\logs\\hopway.log",
        fileBytes: 2048,
        maxBytes: 1024 * 1024,
      });
      return;
    }
    try {
      const snap = await invoke("get_logs");
      setLogsSnap(snap);
    } catch {
      // ignore
    }
  }, [overview.gate.auditLogs]);

  const refreshConnections = useCallback(async () => {
    if (!native) {
      setConnSnap({
        uploadTotal: 12 * 1024 * 1024,
        downloadTotal: 148 * 1024 * 1024,
        customRules: overview.store.customDailyRules || [],
        connections: [
          { id: "d1", host: "claude.ai", dstPort: "443", network: "tcp", process: "claude.exe", rule: "DOMAIN-SUFFIX(claude.ai)", chains: ["HopWay-Static", "HopWay-Exit-Node"], routeKind: "hop2", upload: 42000, download: 580000, start: "" },
          { id: "d2", host: "developer.huawei.com", dstPort: "443", network: "tcp", process: "chrome.exe", rule: "RULE-SET(geosite-cn)", chains: ["DIRECT"], routeKind: "direct", upload: 12000, download: 240000, start: "" },
          { id: "d3", host: "api.github.com", dstPort: "443", network: "tcp", process: "git.exe", rule: "MATCH", chains: ["HopWay-Daily", "HK-01"], routeKind: "hop1", upload: 8400, download: 96000, start: "" },
        ],
      });
      return;
    }
    try {
      const snap = await invoke("list_active_connections");
      setConnSnap(snap);
    } catch {
      // ignore
    }
  }, [overview.store.customDailyRules]);

  const refreshFailoverEvents = useCallback(async () => {
    if (!native) {
      setFailoverEvents([
        { id: 1, timestamp: Math.floor(Date.now() / 1000) - 320, kind: "relay_switch", ok: true, fromNode: "HK-01", toNode: "HK-02", durationMs: 1420, summary: "出口链路中断，自动热切至备选中转（第 1 次尝试）" },
        { id: 2, timestamp: Math.floor(Date.now() / 1000) - 315, kind: "gatekeeper_recover", ok: true, fromNode: null, toNode: "HK-02", durationMs: 380, summary: "门卫复验通过，静态出口已恢复锁定 (203.0.113.10)" },
      ]);
      return;
    }
    try {
      const list = await invoke("get_failover_events");
      setFailoverEvents(list || []);
    } catch {
      // ignore
    }
  }, []);

  const handleTraceDomain = useCallback(async (overrideDomain) => {
    const target = (overrideDomain ?? traceDomain).trim();
    if (!target) return;
    if (overrideDomain) setTraceDomain(overrideDomain);
    setTraceLoading(true);
    try {
      if (!native) {
        const isCn = target.includes("huawei") || target.endsWith(".cn") || target.includes("baidu");
        setTraceResult({
          domain: target.replace(/^https?:\/\//, "").split("/")[0],
          matchedRule: isCn ? "RULE-SET,geosite-cn" : "DOMAIN-SUFFIX,claude.ai",
          routeKind: isCn ? "direct" : "hop2",
          targetGroup: isCn ? "DIRECT" : "HopWay-Static",
          relayName: overview.store.activeRelay,
          exitName: overview.store.activeExitName,
          exitIp: isCn ? null : overview.gate.observedIp,
          pinnedMatch: isCn ? null : true,
          httpStatus: 200,
          totalMs: isCn ? 48 : 312,
          hops: [
            { stage: "local", label: "本机入站", status: "ok", latencyMs: 0, detail: "系统代理 :7897" },
            { stage: "rule", label: "规则匹配", status: "ok", latencyMs: 1, detail: isCn ? "geosite-cn → DIRECT" : "claude.ai → HopWay-Static" },
            ...(isCn ? [] : [
              { stage: "hop1", label: "Hop 1 中转", status: "ok", latencyMs: 42, detail: overview.store.activeRelay || "HK-01" },
              { stage: "hop2", label: "Hop 2 静态锁死", status: "ok", latencyMs: 120, detail: overview.store.activeExitName || "Static Exit" },
            ]),
            { stage: "target", label: "目标响应", status: "ok", latencyMs: isCn ? 47 : 310, detail: `HTTPS 200 · ${isCn ? 47 : 310} ms` },
          ],
        });
        return;
      }
      const res = await invoke("trace_domain_route", { domain: target });
      setTraceResult(res);
    } catch (err) {
      showToast(String(err));
    } finally {
      setTraceLoading(false);
    }
  }, [traceDomain, overview.store.activeRelay, overview.store.activeExitName, overview.gate.observedIp, showToast]);

  const handleRunAudit = useCallback(async () => {
    setAuditLoading(true);
    try {
      if (!native) {
        setAuditReport({
          timestamp: Math.floor(Date.now() / 1000),
          score: 96,
          verdict: "ok",
          targets: [
            { id: "claude", name: "Claude", host: "claude.ai", ok: true, httpStatus: 200, latencyMs: 286, detail: "HTTP 200 · 286 ms" },
            { id: "chatgpt", name: "ChatGPT", host: "chatgpt.com", ok: true, httpStatus: 200, latencyMs: 245, detail: "HTTP 200 · 245 ms" },
            { id: "gemini", name: "Gemini", host: "gemini.google.com", ok: true, httpStatus: 200, latencyMs: 210, detail: "HTTP 200 · 210 ms" },
            { id: "github", name: "GitHub", host: "github.com", ok: true, httpStatus: 200, latencyMs: 195, detail: "HTTP 200 · 195 ms" },
            { id: "cn_direct", name: "国内直连", host: "connect.rom.miui.com", ok: true, httpStatus: 204, latencyMs: 28, detail: "HTTP 204 · 28 ms" },
          ],
          checks: [
            { id: "exit_lock", title: "静态出口锁死", status: "ok", value: overview.gate.observedIp || "203.0.113.10", detail: "AI 门卫实际出口 IP 与锁定静态 IP 完全一致" },
            { id: "daily_exit", title: "日常代理出口", status: "ok", value: "203.0.113.10 (168 ms)", detail: "日常代理端口 :7897 连通正常" },
            { id: "dns_split", title: "DNS 防泄漏 (DoH / Split-DNS)", status: "ok", value: "Fake-IP + DoH 已启用", detail: "海外域名强制远端加密解析，国内直连规则集独立分流" },
            { id: "webrtc_guard", title: "WebRTC / STUN 防泄漏", status: "ok", value: "UDP STUN 已拦截", detail: "Mihomo 规则层已内置 STUN/TURN 端口拦截与 AI Cage 门卫 UDP 禁通" },
            { id: "tun_effective", title: "TUN 虚拟网卡实效校验", status: "ok", value: "已关闭（系统代理模式）", detail: "系统代理模式运行正常" },
          ],
          tun: { enabledInConfig: false, effective: false, adapterName: null, detail: "TUN 未开启" },
        });
        return;
      }
      const res = await invoke("run_ai_leak_audit");
      setAuditReport(res);
    } catch (err) {
      showToast(String(err));
    } finally {
      setAuditLoading(false);
    }
  }, [overview.gate.observedIp, showToast]);

  const handleBandwidthTest = useCallback(async (channel) => {
    setSpeedTesting(true);
    try {
      if (!native) {
        setSpeedResult({
          channel,
          bytesDownloaded: 4194304,
          durationMs: channel === "cage" ? 1120 : 480,
          mbps: channel === "cage" ? 29.96 : 69.91,
          targetUrl: "https://speed.cloudflare.com/__down?bytes=4194304",
          detail: channel === "cage" ? "29.96 Mbps · 1120 ms" : "69.91 Mbps · 480 ms",
        });
        return;
      }
      const res = await invoke("run_bandwidth_test", { channel });
      setSpeedResult(res);
    } catch (err) {
      showToast(String(err));
    } finally {
      setSpeedTesting(false);
    }
  }, [showToast]);

  const refreshQuota = useCallback(async (force = false, rangeOverride) => {
    if (!native || isAndroid) return;
    const rng = rangeOverride || quotaRange;
    setQuotaLoading(true);
    try {
      const snap = await invoke("get_ai_quota", { range: rng, force });
      setQuotaSnap(snap);
    } catch {
      // Keep previous snapshot silently
    } finally {
      setQuotaLoading(false);
    }
  }, [isAndroid, quotaRange]);

  useEffect(() => {
    if (!native || isAndroid) return;
    void refreshQuota(false, quotaRange);
    const timer = setInterval(() => void refreshQuota(false, quotaRange), 300000);
    return () => clearInterval(timer);
  }, [isAndroid, quotaRange, refreshQuota]);

  useEffect(() => {
    if (!native || isAndroid) return;
    const isSingleRelay = (overview.store.hopMode || "dual") === "single_relay";
    if (overview.gate.state === "open" || (overview.core.running && isSingleRelay)) {
      void refreshQuota(false, quotaRange);
    }
  }, [isAndroid, overview.core.running, overview.gate.state, overview.store.hopMode, quotaRange, refreshQuota]);

  useEffect(() => {
    if (page !== "logs") return;
    if (logsSubTab === "logs") void refreshLogs();
    if (logsSubTab === "failover") void refreshFailoverEvents();
    if (logsSubTab === "connections") {
      void refreshConnections();
      const timer = setInterval(() => void refreshConnections(), 3000);
      return () => clearInterval(timer);
    }
  }, [page, logsSubTab, refreshLogs, refreshConnections, refreshFailoverEvents]);

  // Keyboard shortcuts: Esc closes overlays, / focuses search, Ctrl/Cmd + 1..6 switches pages
  useEffect(() => {
    if (widgetView) return;
    const onKey = (e) => {
      if (e.key === "Escape") {
        setAppModal(null);
        setSubModal(null);
        setNodeModal(null);
        setAddProfileMenu(false);
        setActiveSheet(null);
        return;
      }
      const tag = (document.activeElement?.tagName || "").toLowerCase();
      const isEditable =
        tag === "input" ||
        tag === "textarea" ||
        tag === "select" ||
        Boolean(document.activeElement?.isContentEditable);
      if (e.key === "/" && !e.ctrlKey && !e.metaKey && !e.altKey && !isEditable) {
        const searchInput = document.querySelector(".fc-stage .fc-search input");
        if (searchInput instanceof HTMLInputElement) {
          e.preventDefault();
          searchInput.focus();
          searchInput.select();
        }
        return;
      }
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || isEditable) return;
      const idx = Number(e.key) - 1;
      if (idx >= 0 && idx < RAIL_ITEMS.length) {
        e.preventDefault();
        setPage(RAIL_ITEMS[idx].id);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (!native) return;
    refresh();
    let disposed = false;
    const unsubs = [];
    listen("hopway:overview", (e) => {
      if (!disposed) {
        setOverview((prev) => {
          if (!prev.core.running && e.payload.core.running) setStartedAt(Math.floor(Date.now() / 1000));
          return e.payload;
        });
        invoke("get_logs").then((snap) => { if (!disposed) setLogsSnap(snap); }).catch(() => {});
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    listen("hopway:gate", (e) => {
      if (!disposed) {
        setOverview((prev) => ({ ...prev, gate: e.payload }));
        invoke("get_logs").then((snap) => { if (!disposed) setLogsSnap(snap); }).catch(() => {});
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    listen("hopway:traffic", (e) => {
      if (!disposed && e.payload) {
        const dl = Number(e.payload.downloadBps) || 0;
        const ul = Number(e.payload.uploadBps) || 0;
        setTraffic({
          downloadBps: dl,
          uploadBps: ul,
          totalBytes: Number(e.payload.totalBytes) || 0,
          activeConnections: Number(e.payload.activeConnections) || 0,
        });
        setWaveform((prev) => {
          const next = prev.length >= 56 ? prev.slice(prev.length - 55) : prev.slice();
          next.push({ dl, ul });
          return next;
        });
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    listen("hopway:ota-available", (e) => {
      if (!disposed && e.payload) {
        setOtaInfo(e.payload);
        if (e.payload.hasUpdate) {
          showToast(`发现 DuoVect 新版本 v${e.payload.latestVersion}，可在「设置」中一键升级`);
        }
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    listen("hopway:ota-progress", (e) => {
      if (!disposed && e.payload) {
        if (e.payload.stage === "done") {
          setOtaProgress(null);
        } else {
          setOtaProgress(e.payload);
        }
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    listen("hopway:relay-delay", (e) => {
      if (!disposed && e.payload?.name) {
        const { name, delay } = e.payload;
        setDelays((prev) => ({ ...prev, [name]: delay }));
        setPendingDelayNodes((prev) => {
          if (!prev.has(name)) return prev;
          const next = new Set(prev);
          next.delete(name);
          return next;
        });
      }
    }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    if (widgetView) {
      invoke("get_widget_dock").then((info) => {
        if (!disposed && info) {
          setWidgetDock(info.dock || "float");
          setWidgetExpanded(Boolean(info.expanded));
          setWidgetPeekOpen(Boolean(info.peekOpen));
        }
      }).catch(() => {});
      listen("hopway:widget-dock", (e) => {
        if (!disposed && e.payload) {
          setWidgetDock(e.payload.dock || "float");
          setWidgetExpanded(Boolean(e.payload.expanded));
          setWidgetPeekOpen(Boolean(e.payload.peekOpen));
        }
      }).then((u) => { if (disposed) u(); else unsubs.push(u); });
    }
    const onWindowFocus = () => {
      refresh();
      if (!widgetView) {
        invoke("maybe_background_check_update").catch(() => {});
      }
    };
    window.addEventListener("focus", onWindowFocus);
    return () => {
      disposed = true;
      window.removeEventListener("focus", onWindowFocus);
      unsubs.forEach((u) => u());
    };
  }, [refresh]);

  async function runAction(fn, okMsg) {
    setBusy(true);
    try {
      const res = await fn();
      if (res && res.store) setOverview(res);
      if (okMsg) showToast(okMsg);
      return res;
    } catch (err) {
      showToast(String(err));
      throw err;
    } finally {
      setBusy(false);
    }
  }

  const changeThemeMode = (mode) => {
    setThemeMode(mode);
    localStorage.setItem(THEME_MODE_KEY, mode);
    const actual = resolveTheme(mode);
    if (native) void invoke("update_settings", { patch: { theme: actual } }).catch(() => {});
  };

  const changeSeed = (nextSeed) => {
    setSeed(nextSeed);
    localStorage.setItem(SEED_KEY, nextSeed);
  };

  const handleSelectRelay = (name) => {
    if (!native) {
      setOverview((p) => ({ ...p, store: { ...p.store, activeRelay: name } }));
      showToast(`已秒切中转：${name}`);
      return;
    }
    void runAction(() => invoke("select_relay", { relayName: name }), `已秒切中转：${name}（出口 IP 不变）`);
  };

  const handleSelectExit = (refKey) => {
    if (!native) {
      const found = overview.store.exitNodes.find((n) => n.refKey === refKey);
      setOverview((p) => ({ ...p, store: { ...p.store, activeExitRef: refKey, activeExitName: found?.name || null } }));
      showToast(`已切换静态出口：${found?.name || refKey}`);
      return;
    }
    void runAction(() => invoke("select_exit", { exitRef: refKey }), "已切换静态出口并开始验对");
  };

  const handleDailyMode = (mode) => {
    if (!native) {
      setOverview((p) => ({ ...p, store: { ...p.store, dailyMode: mode } }));
      return;
    }
    void runAction(() => invoke("update_settings", { patch: { dailyMode: mode } }), "已切换日常出站模式（Net Cage 独立不变）");
  };

  const handleHopMode = (mode) => {
    if (!native) {
      setOverview((p) => ({ ...p, store: { ...p.store, hopMode: mode } }));
      return;
    }
    const label = mode === "single_exit" ? t("hop.singleExit") : mode === "single_relay" ? t("hop.singleRelay") : t("hop.dual");
    void runAction(() => invoke("update_settings", { patch: { hopMode: mode } }), `${label}`);
  };

  const handleCopyIp = async (ip) => {
    if (!ip) return;
    try {
      await navigator.clipboard.writeText(ip);
      showToast(`${t("dash.copiedIp")}: ${ip}`);
    } catch {
      showToast(ip);
    }
  };

  const handleSmartClipboardImport = async () => {
    try {
      const raw = (await navigator.clipboard.readText()).trim();
      if (!raw) {
        showToast(t("import.empty"));
        return;
      }
      if (/^https?:\/\//i.test(raw)) {
        if (!native) { showToast(`Demo sub: ${raw}`); return; }
        await runAction(async () => {
          await invoke("add_subscription", {
            kind: "relay",
            name: "Imported Sub",
            url: raw,
            rawText: null,
          });
          await invoke("refresh_all_subscriptions");
        }, t("import.subOk"));
        return;
      }
      if (/^(socks5|http|https|vless|vmess|trojan|ss|hysteria2|hy2):\/\//i.test(raw) || /^\d+\.\d+\.\d+\.\d+:\d+/.test(raw)) {
        if (!native) { showToast(`Demo node: ${raw.slice(0, 32)}`); return; }
        await runAction(async () => {
          await invoke("add_custom_node", {
            kind: "exit",
            raw,
            name: null,
            region: null,
            pinnedIp: null,
          });
        }, t("import.nodeOk"));
        return;
      }
      showToast(t("import.unknown"));
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleToggleSysProxy = () => {
    const next = !overview.systemProxy.matchesHopway;
    if (!native) {
      setOverview((p) => ({ ...p, systemProxy: { ...p.systemProxy, enabled: next, matchesHopway: next } }));
      return;
    }
    void runAction(() => invoke("set_system_proxy", { enabled: next }), next ? "系统代理已开启" : "系统代理已关闭");
  };

  const handleToggleTun = () => {
    const next = !overview.store.tunEnabled;
    if (!native) {
      setOverview((p) => ({ ...p, store: { ...p.store, tunEnabled: next } }));
      return;
    }
    if (next && !overview.isElevated) {
      void runAction(() => invoke("relaunch_as_admin", { enableTun: true }), "正在请求管理员权限重启并开启 TUN...");
      return;
    }
    void runAction(
      () => invoke("update_settings", { patch: { tunEnabled: next } }),
      next ? "TUN 虚拟网卡已开启（Antigravity / 终端已接管）" : "TUN 虚拟网卡已关闭",
    );
  };

  const handleToggleCore = () => {
    if (!native) {
      setOverview((p) => ({ ...p, core: { ...p.core, running: !p.core.running } }));
      return;
    }
    if (overview.core.running) {
      void runAction(() => invoke("stop_core"), "内核已停止，门卫已暂停转发");
    } else {
      setStartedAt(Math.floor(Date.now() / 1000));
      void runAction(() => invoke("start_core"), "内置 Mihomo 已启动");
    }
  };

  const handleImportSeedFile = async (e) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file) return;
    if (!native) {
      showToast("预览模式：已导入配置种子");
      return;
    }
    try {
      const buf = await file.arrayBuffer();
      const bytes = new Uint8Array(buf);
      let bin = "";
      for (let i = 0; i < bytes.length; i += 0x8000) {
        bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
      }
      const b64 = btoa(bin);
      await runAction(() => invoke("import_portable_seed", { bytesBase64: b64 }), "已导入便携配置种子（已使用本机密钥加密保存）");
    } catch (err) {
      showToast(String(err));
    }
  };

  const handleLaunchAndroidApp = (packageName) => {
    if (!native) {
      showToast(`预览模式：已安全打开 ${packageName}`);
      return;
    }
    void runAction(async () => {
      const msg = await invoke("launch_android_ai_app", { packageName });
      showToast(msg);
      return await invoke("get_overview");
    }).catch(() => {});
  };

  const handleLaunchApp = (appId, url = null, forceTakeover = false) => {
    if (!native) {
      showToast("预览模式：已安全启动受保护程序");
      return;
    }
    setBusy(true);
    invoke("launch_caged", { appId, url, forceTakeover })
      .then(async (msg) => {
        showToast(msg);
        const next = await invoke("get_overview");
        if (next && typeof next === "object" && next.store) setOverview(next);
      })
      .catch((err) => {
        const text = String(err || "");
        if (text.startsWith("ALREADY_RUNNING:")) {
          setTakeoverPrompt({
            appId,
            url,
            message: text.slice("ALREADY_RUNNING:".length),
          });
        } else {
          showToast(text);
        }
      })
      .finally(() => setBusy(false));
  };

  const handleCloseCagedApp = (appId) => {
    if (!native) return;
    void runAction(async () => {
      const msg = await invoke("close_caged_app", { appId });
      showToast(msg);
      return await invoke("get_overview");
    });
  };

  const handleLaunchCagedTerminal = () => {
    if (!native) {
      showToast("预览模式：已打开受保护 CLI 终端");
      return;
    }
    void runAction(async () => {
      const msg = await invoke("launch_caged_terminal");
      showToast(msg);
      return await invoke("get_overview");
    });
  };

  const handleCopyCliEnv = () => {
    const port = overview.store.cagePort || 17899;
    const isMac = overview.platform === "macos";
    const cmd = isMac
      ? `export HTTP_PROXY=http://127.0.0.1:${port} HTTPS_PROXY=http://127.0.0.1:${port} ALL_PROXY=http://127.0.0.1:${port} NO_PROXY=127.0.0.1,localhost,::1 NODE_USE_ENV_PROXY=1`
      : `$env:HTTP_PROXY="http://127.0.0.1:${port}"; $env:HTTPS_PROXY="http://127.0.0.1:${port}"; $env:ALL_PROXY="http://127.0.0.1:${port}"; $env:NO_PROXY="127.0.0.1,localhost,::1"; $env:NODE_USE_ENV_PROXY="1"`;
    navigator.clipboard?.writeText(cmd).then(
      () => showToast(`已复制 CLI 门卫代理命令（:${port}）`),
      () => showToast("复制失败，请手动复制端口 127.0.0.1:" + port)
    );
  };

  const handleTestAllDelays = async () => {
    const allNames = overview.store.relayNodes.map((n) => n.name);
    if (!native) {
      setTestingDelays(true);
      setPendingDelayNodes(new Set(allNames));
      allNames.forEach((name, idx) => {
        window.setTimeout(() => {
          setDelays((prev) => ({ ...prev, [name]: 35 + idx * 14 }));
          setPendingDelayNodes((prev) => {
            const next = new Set(prev);
            next.delete(name);
            return next;
          });
          if (idx === allNames.length - 1) {
            setTestingDelays(false);
            showToast("节点测速完成");
          }
        }, 120 + idx * 140);
      });
      return;
    }
    if (!overview.core.running) {
      showToast("请先启动内置 Mihomo 内核再测速");
      return;
    }
    setTestingDelays(true);
    setPendingDelayNodes(new Set(allNames));
    try {
      const res = await invoke("test_relay_delays");
      // Final reconciliation (streaming events already updated each node as it finished)
      const normalized = {};
      Object.entries(res || {}).forEach(([k, v]) => { normalized[k] = v == null ? -1 : v; });
      setDelays((prev) => ({ ...prev, ...normalized }));
      const okCount = Object.values(normalized).filter((v) => v > 0).length;
      showToast(`测速完成：${okCount}/${Object.keys(normalized).length} 个节点可达`);
    } catch (err) {
      showToast(String(err));
    } finally {
      setPendingDelayNodes(new Set());
      setTestingDelays(false);
    }
  };

  const handleTestSingleDelay = async (relayName) => {
    if (!native || !overview.core.running) return;
    setTestingNode(relayName);
    try {
      const ms = await invoke("test_single_relay_delay", { relayName });
      setDelays((prev) => ({ ...prev, [relayName]: ms == null ? -1 : ms }));
    } catch {
      setDelays((prev) => ({ ...prev, [relayName]: -1 }));
    } finally {
      setTestingNode(null);
    }
  };

  // Smooth drag-anywhere on widget with 4px drag threshold; snaps to top/left/right edge on drop!
  const handleWidgetMouseDown = (event) => {
    if (!native || event.button !== 0) return;
    if (event.target.closest("select, input, textarea, .no-drag")) return;
    const startX = event.screenX;
    const startY = event.screenY;
    wasDraggedRef.current = false;

    const onMove = (moveEvt) => {
      const dx = Math.abs(moveEvt.screenX - startX);
      const dy = Math.abs(moveEvt.screenY - startY);
      if (dx > 4 || dy > 4) {
        cleanup();
        wasDraggedRef.current = true;
        getCurrentWindow()
          .startDragging()
          .catch(() => {});
        window.setTimeout(() => { wasDraggedRef.current = false; }, 350);
      }
    };
    const cleanup = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", cleanup);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", cleanup);
  };

  const guardClick = (fn) => (e) => {
    if (wasDraggedRef.current) {
      e.preventDefault();
      e.stopPropagation();
      return;
    }
    fn();
  };

  const openQuotaHover = (id) => {
    if (quotaHoverTimerRef.current) {
      clearTimeout(quotaHoverTimerRef.current);
      quotaHoverTimerRef.current = null;
    }
    const seq = ++hoverSeqRef.current;
    if (quotaHoverOpenRef.current) {
      setHoveredQuotaId(id);
      return;
    }
    quotaHoverOpenRef.current = true;
    if (!native) {
      setHoveredQuotaId(id);
      return;
    }
    void invoke("set_widget_quota_hover", { open: true })
      .catch(() => {})
      .finally(() => {
        requestAnimationFrame(() => {
          if (hoverSeqRef.current === seq) {
            setHoveredQuotaId(id);
          }
        });
      });
  };

  const scheduleCloseQuotaHover = () => {
    if (quotaHoverTimerRef.current) clearTimeout(quotaHoverTimerRef.current);
    quotaHoverTimerRef.current = setTimeout(() => {
      const seq = ++hoverSeqRef.current;
      setHoveredQuotaId(null);
      if (quotaHoverOpenRef.current) {
        quotaHoverOpenRef.current = false;
        if (native) {
          requestAnimationFrame(() => {
            if (hoverSeqRef.current === seq) {
              void invoke("set_widget_quota_hover", { open: false });
            }
          });
        }
      }
    }, 160);
  };

  const clearQuotaHoverImmediate = () => {
    hoverSeqRef.current += 1;
    if (quotaHoverTimerRef.current) {
      clearTimeout(quotaHoverTimerRef.current);
      quotaHoverTimerRef.current = null;
    }
    setHoveredQuotaId(null);
    quotaHoverOpenRef.current = false;
  };

  const handleToggleWidgetExpanded = () => {
    clearQuotaHoverImmediate();
    const next = !widgetExpanded;
    setWidgetExpanded(next);
    if (native) void invoke("set_widget_expanded", { expanded: next });
  };

  const handleSetWidgetDock = (dock) => {
    setWidgetDock(dock);
    setWidgetExpanded(false);
    setWidgetPeekOpen(false);
    if (native) void invoke("set_widget_dock", { dock });
  };

  const handleWidgetPeekEnter = () => {
    if (widgetDock !== "peek" || widgetExpanded) return;
    if (peekLeaveTimerRef.current) {
      clearTimeout(peekLeaveTimerRef.current);
      peekLeaveTimerRef.current = null;
    }
    if (!widgetPeekOpen) {
      setWidgetPeekOpen(true);
      if (native) void invoke("set_widget_peek_open", { open: true });
    }
  };

  const handleWidgetPeekLeave = (isTrippedNow) => {
    if (widgetDock !== "peek" || widgetExpanded || isTrippedNow) return;
    if (peekLeaveTimerRef.current) clearTimeout(peekLeaveTimerRef.current);
    peekLeaveTimerRef.current = setTimeout(() => {
      clearQuotaHoverImmediate();
      setWidgetPeekOpen(false);
      if (native) void invoke("set_widget_peek_open", { open: false });
    }, 260);
  };

  // Force OS widget window to expand from 16px peek strip to 82px side pill on trip
  useEffect(() => {
    if (!widgetView || widgetDock !== "peek" || widgetExpanded) return;
    if (overview.gate.state === "tripped" && !widgetPeekOpen) {
      setWidgetPeekOpen(true);
      if (native) void invoke("set_widget_peek_open", { open: true });
    }
  }, [widgetDock, widgetExpanded, overview.gate.state, widgetPeekOpen]);

  const handleCopyWidgetIp = (ipText) => {
    if (!ipText || ipText === "未锁定" || ipText === t("widget.unlocked")) return;
    navigator.clipboard?.writeText(ipText).then(() => {
      setWidgetIpCopied(true);
      setTimeout(() => setWidgetIpCopied(false), 1600);
    }).catch(() => {});
  };

  const handleQuickRecover = async () => {
    if (!native || widgetRecovering) return;
    setWidgetRecovering(true);
    try {
      const res = await invoke("quick_recover_relay");
      if (res && res.store) setOverview(res);
    } catch {
      // ignore
    } finally {
      setWidgetRecovering(false);
    }
  };

  const activeRelayNode = useMemo(
    () => overview.store.relayNodes.find((r) => r.name === overview.store.activeRelay) || overview.store.relayNodes[0],
    [overview.store.relayNodes, overview.store.activeRelay],
  );

  const filteredRelays = useMemo(() => {
    const q = searchText.trim().toLowerCase();
    return overview.store.relayNodes.filter((r) => {
      if (regionFilter !== "all" && r.region !== regionFilter) return false;
      if (q && !r.name.toLowerCase().includes(q) && !r.protocol.toLowerCase().includes(q)) return false;
      return true;
    });
  }, [overview.store.relayNodes, regionFilter, searchText]);

  const starredRelays = useMemo(
    () => overview.store.relayNodes.filter((r) => r.starred),
    [overview.store.relayNodes],
  );

  const gateVis = stateVisual(overview.gate.state);
  const pinnedDisplay = overview.store.effectivePinnedIp || overview.gate.observedIp || t("widget.unlocked");
  const exitFlagCode = overview.gate.observedCountry || overview.store.activeExitRegion;
  const fwCount = firewallRules.filter((r) => r.enabled).length;
  const activeDelay = activeRelayNode ? delays[activeRelayNode.name] : null;
  const claudeLaunched = overview.launchedCageAppIds.includes("claude-desktop");

  // ===================== MIDNIGHT EMERALD ZERO-NESTING EDGE-DOCKED WIDGET =====================
  if (widgetView) {
    const isPeek = widgetDock === "peek";
    const isRight = widgetDock === "right" || isPeek;
    const isLeft = widgetDock === "left";
    const isTop = widgetDock === "top";
    const isOpen = overview.gate.state === "open";
    const isTripped = overview.gate.state === "tripped";
    const isPeekStrip = !widgetExpanded && isPeek && !widgetPeekOpen && !isTripped;
    const isSideDock = !widgetExpanded && !isPeekStrip && (isRight || isLeft);
    const isTopDock = !widgetExpanded && isTop;
    const fmtMiniSpeed = (bps) => {
      const n = Number(bps) || 0;
      if (n < 1024) return "";
      if (n < 1024 * 1024) return `${(n / 1024).toFixed(0)}K`;
      return `${(n / (1024 * 1024)).toFixed(1)}M`;
    };
    const liveSpeedShort = isOpen && overview.core.running ? fmtMiniSpeed(traffic.downloadBps) : "";
    const statusText = !isOpen
      ? (isTripped ? t("widget.trippedShort") : t("widget.verifyingShort"))
      : liveSpeedShort
        ? `↓${liveSpeedShort}`
        : activeDelay > 0
          ? `${activeDelay}ms`
          : (overview.store.tunEnabled && overview.isElevated ? "TUN" : "LOCK");

    const aiDots = [
      { id: "antigravity", tag: "AG", label: "Antigravity" },
      { id: "claude-desktop", tag: "CL", label: "Claude" },
      { id: "codex-desktop", tag: "CX", label: "Codex" },
      { id: "devin-desktop", tag: "DV", label: "Devin" },
      { id: "orca-desktop", tag: "OR", label: "Orca" },
    ].map((it) => ({
      ...it,
      lit: overview.launchedCageAppIds.includes(it.id),
    }));
    const litAiCount = aiDots.filter((d) => d.lit).length;
    const aiTooltip = aiDots.map((d) => `${d.label}: ${d.lit ? "本次已启动" : "待启动"}`).join("\n");

    const ipHoverTitle = isTripped
      ? t("widget.trippedTip")
      : `静态出口 IP：${pinnedDisplay}（${overview.store.activeExitName || t("widget.noExit")}）\n第一跳中转：${activeRelayNode?.name || "未选"}\n拖动靠近屏幕左 / 右 / 顶边缘自动吸附 · 右键展开/收起`;

    const onWidgetContext = (e) => {
      e.preventDefault();
      handleToggleWidgetExpanded();
    };

    const ShieldGlyph = ({ size = 21 }) => {
      const gradId = `hw-sh-${overview.gate.state}`;
      const [c1, c2] = isOpen
        ? ["#2ee59d", "#10b981"]
        : isTripped
          ? ["#ff6b72", "#e11d48"]
          : ["#f5a524", "#d97706"];
      return (
        <svg width={size} height={size} viewBox="0 0 24 24" fill="none" className={`obs-shield-svg ${gateVis.cls}`}>
          <defs>
            <linearGradient id={gradId} x1="4" y1="2" x2="20" y2="22" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stopColor={c1} />
              <stop offset="100%" stopColor={c2} />
            </linearGradient>
          </defs>
          <path
            d="M12 2.4L4.6 5.3C4.24 5.44 4 5.79 4 6.18V11.2C4 16.05 7.32 20.14 11.72 21.52C11.9 21.58 12.1 21.58 12.28 21.52C16.68 20.14 20 16.05 20 11.2V6.18C20 5.79 19.76 5.44 19.4 5.3L12 2.4Z"
            fill={`url(#${gradId})`}
          />
          {isOpen ? (
            <path d="M8.7 12.2L10.9 14.4L15.4 9.7" stroke="#07130e" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" />
          ) : (
            <path d="M12 8.2V12.6M12 15.6H12.01" stroke="#18080b" strokeWidth="2.2" strokeLinecap="round" />
          )}
        </svg>
      );
    };

    const h1Code = (activeRelayNode?.region || "H1").toUpperCase().slice(0, 2);
    const h2Code = (exitFlagCode || "H2").toUpperCase().slice(0, 2);
    const totalBps = (traffic.downloadBps || 0) + (traffic.uploadBps || 0);
    const fxState = !overview.core.running
      ? "off"
      : isTripped
        ? "tripped"
        : isOpen
          ? "open"
          : "warn";
    const eqCls = fxState === "off"
      ? "eq-off"
      : fxState === "tripped"
        ? "eq-err"
        : totalBps >= 1024 * 1024
          ? "eq-high"
          : totalBps >= 100 * 1024
            ? "eq-mid"
            : "eq-low";
    const flowDur = !overview.core.running
      ? "0s"
      : totalBps >= 1024 * 1024
        ? "0.7s"
        : totalBps >= 100 * 1024
          ? "1.1s"
          : totalBps > 0
            ? "1.6s"
            : "2.4s";
    const capsuleReadout = isTripped
      ? "CUT"
      : !overview.core.running
        ? "OFF"
        : liveSpeedShort
          ? `↓${liveSpeedShort}`
          : statusText;

    const fmtWidgetReset = (iso) => {
      if (!iso) return "—";
      const target = Date.parse(iso);
      if (!Number.isFinite(target)) return "—";
      const diffSec = Math.max(0, Math.floor((target - Date.now()) / 1000));
      if (diffSec === 0) return "即将重置";
      const d = Math.floor(diffSec / 86400);
      const h = Math.floor((diffSec % 86400) / 3600);
      const m = Math.floor((diffSec % 3600) / 60);
      if (d > 0) return `${d}d ${h}h`;
      if (h > 0) return `${h}h ${m}m`;
      return `${Math.max(1, m)}m`;
    };
    const fmtWidgetTokens = (n) => {
      const num = Number(n) || 0;
      if (num >= 100_000_000) return `${(num / 100_000_000).toFixed(2)}亿`;
      if (num >= 10_000) return `${(num / 10_000).toFixed(num >= 1_000_000 ? 1 : 2)}万`;
      return num.toLocaleString();
    };
    const quotaDefs = [
      { id: "codex", label: "Codex", color: "#2dd4bf", fallback: 100 },
      { id: "volcengine", label: "火山引擎", color: "#2563eb", fallback: null },
      { id: "antigravity", label: "Antigravity", color: "#3b82f6", fallback: null },
    ];
    const hoveredDef = hoveredQuotaId ? quotaDefs.find((d) => d.id === hoveredQuotaId) : null;
    const hoveredProv = hoveredDef ? (quotaSnap?.providers || []).find((x) => x.id === hoveredDef.id) : null;
    const renderProviderGlyph = (id, sz = 13) => {
      if (id === "codex") return <IconBrandOpenai size={sz + 1} stroke={1.9} />;
      if (id === "volcengine") {
        return (
          <svg width={sz} height={sz} viewBox="0 0 24 24" fill="currentColor">
            <path d="M3.5 18.5L9.4 6.8l3.5 6.9 2.3-4.1 5.3 8.9h-17z" />
          </svg>
        );
      }
      return (
        <svg width={sz} height={sz} viewBox="0 0 24 24" fill="currentColor">
          <path d="M12 3.4c1.8 0 3.2 1.6 4.4 4.7l3.2 8.9c.3.9-.4 1.8-1.3 1.6l-1.7-.4c-1-.3-1.7-1.2-2.2-2.4-.5-1.5-1.3-2.7-2.4-2.7s-1.9 1.2-2.4 2.7c-.5 1.2-1.2 2.1-2.2 2.4l-1.7.4c-.9.2-1.6-.7-1.3-1.6l3.2-8.9C8.8 5 10.2 3.4 12 3.4z" />
        </svg>
      );
    };
    const renderQuotaPopover = () => {
      if (!hoveredDef) return null;
      return (
        <div
          className="dv-cap-quota-pop no-drag"
          onMouseEnter={() => openQuotaHover(hoveredDef.id)}
          onMouseLeave={scheduleCloseQuotaHover}
          onClick={guardClick(() => native && invoke("show_main"))}
        >
          <div className="dv-cqp-head">
            <span className="dv-cqp-icon" style={{ color: hoveredDef.color }}>
              {renderProviderGlyph(hoveredDef.id, 14)}
            </span>
            <div className="dv-cqp-title-wrap">
              <div className="dv-cqp-title">{hoveredProv?.name || hoveredDef.label}</div>
              <div className="dv-cqp-plan">{hoveredProv?.plan || "—"}</div>
            </div>
          </div>
          <div className="dv-cqp-body">
            {hoveredProv?.windows && hoveredProv.windows.length > 0 ? (
              hoveredProv.windows.map((w) => (
                <div key={w.label} className="dv-cqp-row">
                  <div className="dv-cqp-meta">
                    <span className="dv-cqp-label">{w.label}</span>
                    <span className="dv-cqp-reset mono">{fmtWidgetReset(w.resetsAt)}</span>
                    <span className={`dv-cqp-pct mono ${w.low ? "err" : ""}`}>{w.remainingPct}%</span>
                  </div>
                  <div className="dv-cqp-track">
                    <div
                      className="dv-cqp-fill"
                      style={{
                        width: `${Math.max(2, w.remainingPct)}%`,
                        background: w.low ? "#fb7185" : hoveredDef.color,
                      }}
                    />
                  </div>
                </div>
              ))
            ) : (
              <div className="dv-cqp-empty">
                {hoveredProv?.error || hoveredProv?.plan || "暂无额度数据"}
              </div>
            )}
          </div>
          {hoveredProv?.todayTokens > 0 && (
            <div className="dv-cqp-foot mono">
              今日消耗 · {fmtWidgetTokens(hoveredProv.todayTokens)} tokens
            </div>
          )}
        </div>
      );
    };

    return (
      <div
        className={`obs-stage dock-${widgetDock} ${widgetExpanded ? "expanded" : ""}`}
        data-theme={resolvedTheme}
        data-seed={seed}
        style={{ "--dv-flow-dur": flowDur }}
        onContextMenu={onWidgetContext}
        onMouseEnter={handleWidgetPeekEnter}
        onMouseLeave={() => handleWidgetPeekLeave(isTripped)}
      >
        {isPeekStrip ? (
          <div
            className={`dv-peek-wrap ${gateVis.cls}`}
            onClick={handleWidgetPeekEnter}
            title={ipHoverTitle}
          >
            <span className={`dv-peek-bar ${gateVis.cls} ${overview.core.running ? "alive" : ""}`} />
          </div>
        ) : isSideDock ? (
          <div className="dv-side-dock-shell">
            {renderQuotaPopover()}
            <div
              className={`dv-shimmer-ring ${fxState}`}
              onMouseDown={handleWidgetMouseDown}
              title={ipHoverTitle}
            >
              <div className={`dv-capsule-side ${gateVis.cls} ${overview.core.running ? "alive" : ""} ${isTripped ? "tripped" : ""}`}>
                <WidgetParticleCanvas orientation="v" state={fxState} speedBps={totalBps} theme={resolvedTheme} />
                <button
                  className="dv-fg dv-orb-btn"
                  onClick={guardClick(() => native && invoke("show_main"))}
                  title={`${t("widget.openMainTip")}\n${ipHoverTitle}`}
                >
                  <span className={`dv-orb ${gateVis.cls} ${overview.core.running ? "alive" : ""}`} />
                </button>

                <div className="dv-fg dv-ab-route-v" onClick={guardClick(handleToggleWidgetExpanded)} title={ipHoverTitle}>
                  <span className={`dv-hop-txt muted mono ${isTripped ? "err" : ""}`} title={`H1: ${activeRelayNode?.name || "-"}`}>
                    {h1Code}
                  </span>
                  <div className={`dv-eq ${eqCls}`}>
                    <span /><span /><span /><span />
                  </div>
                  <span className={`dv-hop-txt mono ${isTripped ? "err" : ""}`} title={isTripped ? "BLOCKED" : `H2: ${pinnedDisplay}`}>
                    {isTripped ? "CUT" : h2Code}
                  </span>
                </div>

                <div className={`dv-fg dv-capsule-stat mono ${gateVis.cls}`} onClick={guardClick(handleToggleWidgetExpanded)} title={ipHoverTitle}>
                  {capsuleReadout}
                </div>

                <div className="dv-fg dv-cap-rings-stack" onClick={guardClick(() => native && invoke("show_main"))}>
                  <span className="dv-cap-rings-div" />
                  {quotaDefs.map((item) => {
                    const p = (quotaSnap?.providers || []).find((x) => x.id === item.id);
                    const pct = p?.primaryPct != null ? p.primaryPct : item.fallback;
                    const circ = 88;
                    const dashOffset = pct != null ? circ * (1 - pct / 100) : circ;
                    const isLow = Boolean(p?.lowAlert);
                    const tipLines = p?.windows?.length
                      ? [
                          `${p.name} (${p.plan})`,
                          ...p.windows.map((w) => `${w.label}: ${w.remainingPct}% (${fmtWidgetReset(w.resetsAt)})`),
                        ].join("\n")
                      : `${p?.name || item.label}: ${p?.error || p?.plan || "暂无数据"}`;
                    return (
                      <div
                        key={item.id}
                        className={`dv-cap-ring-item ${hoveredQuotaId === item.id ? "active" : ""}`}
                        onMouseEnter={() => openQuotaHover(item.id)}
                        onMouseLeave={scheduleCloseQuotaHover}
                        title={tipLines}
                      >
                        <div className="dv-cap-ring-wrap">
                          <svg className="dv-cap-ring-svg" viewBox="0 0 34 34">
                            <circle className="dv-cap-ring-track" cx="17" cy="17" r="14" />
                            <circle
                              className="dv-cap-ring-prog"
                              cx="17"
                              cy="17"
                              r="14"
                              stroke={item.color}
                              strokeDasharray={circ}
                              strokeDashoffset={dashOffset}
                            />
                          </svg>
                          <span className="dv-cap-ring-icon">
                            {renderProviderGlyph(item.id, 13)}
                          </span>
                        </div>
                        <span className={`dv-cap-ring-pct mono ${isLow ? "err" : ""}`}>
                          {pct != null ? `${pct}%` : "—"}
                        </span>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          </div>
        ) : !widgetExpanded ? (
          <div className="dv-top-dock-shell">
            <div
              className={`dv-shimmer-ring ${fxState}`}
              onMouseDown={handleWidgetMouseDown}
              title={ipHoverTitle}
            >
              <div className={`dv-capsule-bar ${gateVis.cls} ${overview.core.running ? "alive" : ""} ${isTripped ? "tripped" : ""}`}>
                <WidgetParticleCanvas orientation="h" state={fxState} speedBps={totalBps} theme={resolvedTheme} />
                <div className="dv-fg" style={{ gap: 7 }}>
                  <button
                    className="dv-orb-btn sm"
                    onClick={guardClick(() => native && invoke("show_main"))}
                    title={`${t("widget.openMainTip")}\n${ipHoverTitle}`}
                  >
                    <span className={`dv-orb sm ${gateVis.cls} ${overview.core.running ? "alive" : ""}`} />
                  </button>
                  <div className="dv-ab-route-h" onClick={guardClick(handleToggleWidgetExpanded)}>
                    <span className={`dv-hop-txt muted mono ${isTripped ? "err" : ""}`}>{h1Code}</span>
                    <span className="dv-hop-sep">·</span>
                    <span className={`dv-hop-txt mono ${isTripped ? "err" : ""}`}>{isTripped ? "CUT" : h2Code}</span>
                  </div>
                </div>

                <div className="dv-fg" style={{ gap: 7 }} onClick={guardClick(handleToggleWidgetExpanded)}>
                  <div className={`dv-eq ${eqCls}`}>
                    <span /><span /><span /><span />
                  </div>
                  <span className={`dv-capsule-stat mono ${gateVis.cls}`}>
                    {capsuleReadout}
                  </span>
                </div>

                <div className="dv-fg dv-cap-rings-h" onClick={guardClick(() => native && invoke("show_main"))}>
                  <span className="dv-cap-rings-vdiv" />
                  {quotaDefs.map((item) => {
                    const p = (quotaSnap?.providers || []).find((x) => x.id === item.id);
                    const pct = p?.primaryPct != null ? p.primaryPct : item.fallback;
                    const circ = 63;
                    const dashOffset = pct != null ? circ * (1 - pct / 100) : circ;
                    const isLow = Boolean(p?.lowAlert);
                    const tipLines = p?.windows?.length
                      ? [
                          `${p.name} (${p.plan})`,
                          ...p.windows.map((w) => `${w.label}: ${w.remainingPct}% (${fmtWidgetReset(w.resetsAt)})`),
                        ].join("\n")
                      : `${p?.name || item.label}: ${p?.error || p?.plan || "暂无数据"}`;
                    return (
                      <div
                        key={item.id}
                        className={`dv-cap-ring-item-h ${hoveredQuotaId === item.id ? "active" : ""}`}
                        onMouseEnter={() => openQuotaHover(item.id)}
                        onMouseLeave={scheduleCloseQuotaHover}
                        title={tipLines}
                      >
                        <div className="dv-cap-ring-wrap sm">
                          <svg className="dv-cap-ring-svg sm" viewBox="0 0 26 26">
                            <circle className="dv-cap-ring-track" cx="13" cy="13" r="10" />
                            <circle
                              className="dv-cap-ring-prog"
                              cx="13"
                              cy="13"
                              r="10"
                              stroke={item.color}
                              strokeDasharray={circ}
                              strokeDashoffset={dashOffset}
                            />
                          </svg>
                          <span className="dv-cap-ring-icon">
                            {renderProviderGlyph(item.id, 10)}
                          </span>
                        </div>
                        <span className={`dv-cap-ring-pct mono ${isLow ? "err" : ""}`}>
                          {pct != null ? `${pct}%` : "—"}
                        </span>
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
            {renderQuotaPopover()}
          </div>
        ) : (
          <div className={`obs-expanded-card ${isTripped ? "tripped" : ""}`} onMouseDown={handleWidgetMouseDown}>
            <div className="obs-exp-head">
              <div style={{ display: "flex", alignItems: "center", gap: 7, minWidth: 0 }}>
                <span className={`hw-dot ${isTripped ? "err" : isOpen ? "ok" : "amber"}`} />
                <span className={`obs-exp-status ${gateVis.cls}`}>{gateVis.label}</span>
                {activeDelay > 0 && <span className="mono obs-exp-meta">{activeDelay}ms</span>}
                {liveSpeedShort && <span className="mono obs-exp-speed">↓{liveSpeedShort}</span>}
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <button className="obs-text-btn no-drag" onClick={() => native && invoke("probe_now")} title={t("widget.probe")}>{t("widget.probe")}</button>
                <button className="obs-text-btn no-drag" onClick={() => native && invoke("show_main")} title={t("widget.main")}>{t("widget.main")}</button>
                <button className="obs-text-btn no-drag" onClick={handleToggleWidgetExpanded} title={t("widget.collapse")}>{t("widget.collapse")}</button>
              </div>
            </div>

            <div className="obs-exp-ip-row">
              <div style={{ minWidth: 0 }}>
                <div
                  className={`mono obs-exp-ip no-drag ${isTripped ? "err" : ""}`}
                  style={{ cursor: isTripped ? "default" : "pointer", display: "inline-flex", alignItems: "center", gap: 7 }}
                  onClick={() => !isTripped && handleCopyWidgetIp(pinnedDisplay)}
                >
                  <span>{isTripped ? "BLOCKED" : pinnedDisplay}</span>
                  {!isTripped && pinnedDisplay !== "未锁定" && pinnedDisplay !== t("widget.unlocked") && (
                    <span className="obs-copy-badge">{widgetIpCopied ? t("widget.copied") : t("widget.copyIp")}</span>
                  )}
                </div>
                <div className="obs-exp-exit-sub">{overview.store.activeExitName || t("widget.noExit")}</div>
              </div>
              {isTripped ? (
                <button className="obs-recover-btn no-drag" disabled={widgetRecovering} onClick={() => void handleQuickRecover()}>
                  {widgetRecovering ? t("widget.recovering") : t("widget.recoverNow")}
                </button>
              ) : (
                <span className={`obs-flag-circle exit ${isTripped ? "err" : ""}`} title={overview.store.activeExitName || t("widget.noExit")}>
                  <Flag code={exitFlagCode} />
                </span>
              )}
            </div>

            <div className="dv-exp-rail">
              <span className="dv-rail-node mono">Local</span>
              <span className={`dv-rail-track ${overview.core.running ? "alive" : ""}`}>
                {overview.core.running && <span className="dv-rail-packet" />}
              </span>
              <span className="dv-hop-pill sm h1">{h1Code}</span>
              <span className={`dv-rail-track exit ${isTripped ? "err" : overview.core.running && isOpen ? "alive" : ""}`}>
                {overview.core.running && isOpen && !isTripped && <span className="dv-rail-packet ok" />}
              </span>
              <span className={`dv-hop-pill sm h2 ${isTripped ? "err" : ""}`}>{isTripped ? "CUT" : h2Code}</span>
            </div>

            <div className="obs-quick-bar no-drag">
              <div className="obs-seg-mode">
                {[
                  ["rule", t("widget.modeRule")],
                  ["global", t("widget.modeGlobal")],
                  ["direct", t("widget.modeDirect")],
                ].map(([m, label]) => (
                  <button
                    key={m}
                    className={overview.store.dailyMode === m ? "active" : ""}
                    disabled={busy}
                    onClick={() => native && runAction(() => invoke("update_settings", { patch: { dailyMode: m } }))}
                  >
                    {label}
                  </button>
                ))}
              </div>
              <button
                className={`obs-tun-pill ${overview.store.tunEnabled ? "on" : ""}`}
                disabled={busy}
                onClick={() => {
                  if (!native) return;
                  if (!overview.store.tunEnabled && !overview.isElevated) {
                    void invoke("relaunch_as_admin", { enableTun: true });
                  } else {
                    void runAction(() => invoke("update_settings", { patch: { tunEnabled: !overview.store.tunEnabled } }));
                  }
                }}
              >
                {overview.store.tunEnabled ? t("widget.tunOn") : t("widget.tunOff")}
              </button>
              <button
                className={`obs-pwr-pill ${overview.core.running ? "stop" : "start"}`}
                disabled={busy}
                onClick={() => native && runAction(() => invoke(overview.core.running ? "stop_core" : "start_core"))}
              >
                {overview.core.running ? t("widget.stop") : t("widget.start")}
              </button>
            </div>

            <div className="obs-exp-route no-drag">
              <span className="hw-hop-tag h1">H1</span>
              <span className="obs-flag-circle sm hop1"><Flag code={activeRelayNode?.region} /></span>
              <select value={overview.store.activeRelay || ""} onChange={(e) => handleSelectRelay(e.target.value)}>
                {overview.store.relayNodes.length === 0 && <option value="">{t("widget.noRelay")}</option>}
                {overview.store.relayNodes.map((r) => <option key={r.name} value={r.name}>{r.name}</option>)}
              </select>
            </div>

            <div className="obs-exp-foot">
              <div style={{ display: "flex", alignItems: "center", gap: 4 }} className="no-drag">
                {aiDots.map((d) => (
                  <button
                    key={d.id}
                    className={`obs-ai-chip ${d.lit ? "lit" : ""}`}
                    disabled={busy || !isOpen}
                    title={isOpen ? `AI Cage · ${d.label}` : gateVis.label}
                    onClick={() => handleLaunchApp(d.id)}
                  >
                    <span className="obs-chip-dot" />
                    <span>{d.tag}</span>
                  </button>
                ))}
              </div>
              <div className="obs-dock-mini no-drag">
                {[
                  ["peek", t("widget.dockPeek")],
                  ["float", t("widget.dockFloat")],
                  ["top", t("widget.dockTop")],
                  ["left", t("widget.dockLeft")],
                  ["right", t("widget.dockRight")],
                ].map(([d, label]) => (
                  <button key={d} className={widgetDock === d ? "active" : ""} onClick={() => handleSetWidgetDock(d)}>{label}</button>
                ))}
              </div>
            </div>
          </div>
        )}
      </div>
    );
  }

  const otaState = overview.ota || { status: "idle", info: null, readyPath: null, lastCheckedAt: null, lastError: null };
  const effectiveOtaInfo = otaState.info || otaInfo;
  const otaHasUpdate = Boolean(effectiveOtaInfo?.hasUpdate);
  const otaVer = effectiveOtaInfo?.latestVersion || "";
  const otaReady = otaState.status === "ready" && otaHasUpdate;
  const otaDownloading = otaState.status === "downloading" && otaHasUpdate;
  const otaAvailable = (otaState.status === "available" || otaHasUpdate) && !otaReady && !otaDownloading;
  const onSettingsOtaTab = page === "settings" && settingsTab === "updates";
  const showOtaFloatCard = !widgetView && !onSettingsOtaTab && (otaReady || otaAvailable || otaDownloading || otaInstalling) && otaHasUpdate && otaVer && dismissedOtaVersion !== otaVer;

  const fmtOtaSpeed = (bps) => {
    if (!bps || bps <= 0) return "";
    if (bps >= 1024 * 1024) return `${(bps / 1024 / 1024).toFixed(2)} MB/s`;
    if (bps >= 1024) return `${(bps / 1024).toFixed(0)} KB/s`;
    return `${bps} B/s`;
  };

  const renderOtaProgressBar = () => {
    if (!otaDownloading && !otaInstalling) return null;
    const isVerifying = otaProgress?.stage === "verifying";
    const pct = otaProgress?.percent ?? 0;
    const hasTotal = (otaProgress?.total || 0) > 0;
    const speedText = fmtOtaSpeed(otaProgress?.speedBps || 0);
    return (
      <div className="dv-ota-progress">
        <div className="dv-ota-progress-meta">
          <span>{isVerifying ? t("ota.verifying") : t("ota.progressLabel")}</span>
          <span className="mono">
            {hasTotal
              ? `${pct}% · ${fmtBytes(otaProgress.downloaded || 0)} / ${fmtBytes(otaProgress.total)}${speedText ? ` · ${speedText}` : ""}`
              : otaProgress?.downloaded
                ? `${fmtBytes(otaProgress.downloaded)}${speedText ? ` · ${speedText}` : ""}`
                : "0%"}
          </span>
        </div>
        <div className="dv-ota-progress-track">
          <div
            className={`dv-ota-progress-fill ${isVerifying ? "verifying" : !hasTotal ? "indeterminate" : ""}`}
            style={{ width: isVerifying ? "100%" : hasTotal ? `${Math.max(4, pct)}%` : "35%" }}
          />
        </div>
      </div>
    );
  };

  const handleApplyOrInstallOta = async () => {
    if (!native || otaInstalling) return;
    setOtaInstalling(true);
    try {
      if (otaReady) {
        const msg = await invoke("apply_ready_update");
        showToast(msg);
      } else if (effectiveOtaInfo?.downloadUrl) {
        const msg = await invoke("download_and_install_update", {
          url: effectiveOtaInfo.downloadUrl,
          sha256: effectiveOtaInfo.sha256 || "",
        });
        showToast(msg);
      }
    } catch (err) {
      setOtaProgress(null);
      showToast(String(err));
    } finally {
      setOtaInstalling(false);
    }
  };

  // ===================== MAIN FLCLASH-STYLE MATERIAL 3 WINDOW =====================
  return (
    <div className={`fc-window ${maximized ? "maximized" : ""} ${isAndroid ? "is-mobile" : ""}`} data-theme={resolvedTheme} data-seed={seed}>
      {/* Frameless Title Bar */}
      <header className="fc-titlebar" onMouseDown={isAndroid ? undefined : dragWindow}>
        <div className="fc-title-brand">
          <img
            className="fc-title-lockup"
            src={resolvedTheme === "dark" ? titleDark : titleLight}
            width={96}
            height={24}
            alt="DuoVect"
            draggable={false}
          />
          {!isAndroid && overview.isElevated && <span className="fc-admin-tag">{t("title.admin")}</span>}
          {isAndroid && <span className="fc-admin-tag">{overview.store.androidVpnMode === "ai_only" ? t("dash.modeAiOnly") : t("dash.globalSplit")}</span>}
        </div>
        <div className="fc-win-controls">
          {otaHasUpdate && (
            <button
              className={`hw-ghost-pill active dv-ota-pill ${otaReady ? "ready" : otaDownloading ? "downloading" : ""}`}
              style={{ height: 24, padding: "0 10px", fontSize: 11, marginRight: 4 }}
              onClick={() => {
                if (otaReady || otaAvailable) {
                  setDismissedOtaVersion("");
                } else {
                  setPage("settings");
                  setSettingsTab("updates");
                }
              }}
              title={`v${otaVer}`}
            >
              {otaReady
                ? t("ota.pillReady", { v: otaVer })
                : otaDownloading
                  ? otaProgress?.total > 0
                    ? `v${otaVer} · ${otaProgress.percent}%`
                    : t("ota.pillDownloading", { v: otaVer })
                  : t("ota.pillAvailable", { v: otaVer })}
            </button>
          )}
          {!isAndroid && (
            <>
              <button className="fc-win-btn" onClick={() => native && invoke("minimize_main")} title="最小化"><IconMinus size={15} stroke={1.85} /></button>
              <button className="fc-win-btn" onClick={() => native && invoke("toggle_maximize_main").then(setMaximized)} title="最大化"><IconSquare size={13} stroke={1.85} /></button>
              <button className="fc-win-btn close" onClick={() => native && invoke("hide_main")} title="隐藏到托盘"><IconX size={15} stroke={1.85} /></button>
            </>
          )}
        </div>
      </header>

      <div className="fc-body">
        {/* Collapsible Grouped Left NavigationRail */}
        <nav className="fc-rail">
          {[
            { key: "core", label: t("nav.groupCore"), ids: isAndroid ? ["dashboard", "proxies", "ai-cage"] : ["dashboard", "proxies", "ai-cage", "quota"] },
            { key: "system", label: t("nav.groupSystem"), ids: ["profiles", "logs", "settings"] },
          ].map((grp) => {
            const open = isAndroid ? true : navGroupsOpen[grp.key] !== false;
            const items = grp.ids.map((id) => RAIL_ITEMS.find((it) => it.id === id)).filter(Boolean);
            return (
              <div key={grp.key} className={`fc-rail-group ${open ? "open" : "collapsed"}`}>
                {!isAndroid && (
                  <button
                    type="button"
                    className="fc-rail-group-btn"
                    onClick={() => setNavGroupsOpen((prev) => ({ ...prev, [grp.key]: !prev[grp.key] }))}
                  >
                    <span>{grp.label}</span>
                    <span className={`fc-rail-chev ${open ? "open" : ""}`}>▾</span>
                  </button>
                )}
                {open && (
                  <div className="fc-rail-group-items">
                    {items.map((item) => {
                      const Icon = item.icon;
                      const active = page === item.id;
                      const navKey = { dashboard: "nav.dashboard", proxies: "nav.proxies", "ai-cage": "nav.aiCage", quota: "nav.quota", profiles: "nav.profiles", logs: "nav.logs", settings: "nav.settings" }[item.id];
                      const hasQuotaAlert = item.id === "quota" && (quotaSnap?.providers || []).some((p) => p.lowAlert);
                      return (
                        <button key={item.id} className={`fc-rail-item ${active ? "active" : ""}`} onClick={() => setPage(item.id)}>
                          <span className="fc-rail-pill" style={{ position: "relative" }}>
                            <Icon size={20} stroke={active ? 2.15 : 1.75} />
                            {item.id === "settings" && (otaReady || otaAvailable) && (
                              <span className="dv-rail-dot" />
                            )}
                            {hasQuotaAlert && (
                              <span className="dv-rail-dot" style={{ background: "#fb7185" }} />
                            )}
                          </span>
                          <span>{navKey ? t(navKey) : item.label}</span>
                        </button>
                      );
                    })}
                  </div>
                )}
              </div>
            );
          })}
        </nav>

        {/* Main Content Stage */}
        <main className={`fc-stage ${page === "dashboard" ? "page-dashboard" : ""}`}>
          <div key={page} className={`dv-stage-enter ${page === "dashboard" ? "dv-stage-fill" : ""}`}>
          {/* ==================== PAGE 1: DASHBOARD (OBSIDIAN RADAR HUD) ==================== */}
          {page === "dashboard" && (
            <>
              <input
                ref={seedFileRef}
                type="file"
                accept=".dat"
                style={{ display: "none" }}
                onChange={handleImportSeedFile}
              />
              <ObsidianDashboard
                overview={overview}
                isAndroid={isAndroid}
                busy={busy}
                pinnedDisplay={pinnedDisplay}
                exitFlagCode={exitFlagCode}
                activeRelayNode={activeRelayNode}
                activeDelay={activeDelay}
                delays={delays}
                uptimeSecs={uptimeSecs}
                fmtUptime={fmtUptime}
                traffic={traffic}
                waveform={waveform}
                claudeLaunched={claudeLaunched}
                Flag={Flag}
                t={t}
                onSelectRelay={handleSelectRelay}
                onDailyMode={handleDailyMode}
                onHopMode={handleHopMode}
                onCopyIp={handleCopyIp}
                onToggleTun={handleToggleTun}
                onToggleCore={handleToggleCore}
                onProbeNow={() => native && runAction(() => invoke("probe_now"), "已触发立即验对")}
                onDrillTrip={() => native && runAction(() => invoke("drill_trip"), "已触发 Fail-Closed 熔断演练")}
                onRefreshSubs={() =>
                  native &&
                  runAction(async () => {
                    await invoke("refresh_all_subscriptions");
                    if (overview.core.running) {
                      await invoke("probe_now");
                    }
                  }, "已同步订阅并复检出口")
                }
                onNavigate={(nextPage, nextProxyTab, nextLogsSubTab) => {
                  setPage(nextPage);
                  if (nextProxyTab) setProxyTab(nextProxyTab);
                  if (nextLogsSubTab) setLogsSubTab(nextLogsSubTab);
                }}
                onLaunchApp={handleLaunchApp}
                onLaunchAndroidApp={handleLaunchAndroidApp}
                onImportSeedClick={() => seedFileRef.current?.click()}
                onImportVerge={() => native && runAction(() => invoke("import_from_clash_verge"), "已从 Clash Verge 导入配置")}
                onRelaunchAdmin={() => native && invoke("relaunch_as_admin", { enableTun: true }).catch((e) => showToast(String(e)))}
                onToggleAndroidVpnMode={() => {
                  const next = (overview.store.androidVpnMode || "ai_only") === "ai_only" ? "global" : "ai_only";
                  void runAction(
                    () => invoke("update_settings", { patch: { androidVpnMode: next } }),
                    next === "ai_only" ? "已切换为「AI 专属护航」" : "已切换为「全局智能分流」"
                  );
                }}
              />
            </>
          )}

          {/* ==================== PAGE 2: PROXIES (MOCKUP 2 1:1) ==================== */}
          {page === "proxies" && (() => {
            const proxyCategories = [
              {
                id: "relay",
                label: t("proxies.tabRelay", { n: overview.store.relayNodes.length }),
                sub: overview.store.activeRelay || "未选择",
                icon: IconWorld,
              },
              {
                id: "exit",
                label: t("proxies.tabExit", { n: overview.store.exitNodes.length }),
                sub: overview.store.activeExit || "未选择",
                icon: IconLock,
              },
              {
                id: "fallback",
                label: t("proxies.tabFallback", { n: starredRelays.length }),
                sub: overview.store.fallbackEnabled ? "故障自动转移已开启" : "手动固定中转",
                icon: IconStar,
              },
            ];
            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">{t("proxies.title")}</h1>
                  <div style={{ display: "flex", gap: 8 }}>
                    <button className="fc-btn tonal sm" disabled={busy} onClick={() => void handleSmartClipboardImport()}>
                      <IconCopy size={14} stroke={1.9} />
                      <span>{t("import.clipboard")}</span>
                    </button>
                    {proxyTab === "relay" && (
                      <button className="fc-btn tonal sm" disabled={testingDelays || !overview.core.running} onClick={handleTestAllDelays}>
                        {testingDelays ? <IconLoader2 size={15} stroke={2.1} className="spin" /> : <IconBoltFilled size={15} />}
                        <span>{testingDelays ? t("proxies.testing") : t("proxies.testAll")}</span>
                      </button>
                    )}
                    {proxyTab === "exit" && (
                      <button className="fc-btn filled sm" onClick={() => setProxyModal({ hop: "exit", initial: null })}>
                        <IconPlus size={15} stroke={2.3} />
                        <span>添加静态出口</span>
                      </button>
                    )}
                  </div>
                </div>

                <div className="dv-settings-ld">
                  <nav className="dv-settings-nav" role="tablist" aria-label={t("proxies.title")}>
                    {proxyCategories.map((cat) => {
                      const CatIcon = cat.icon;
                      const active = proxyTab === cat.id;
                      return (
                        <button
                          key={cat.id}
                          type="button"
                          role="tab"
                          aria-selected={active}
                          className={`dv-settings-nav-item ${active ? "active" : ""}`}
                          onClick={() => setProxyTab(cat.id)}
                        >
                          <span className="dv-settings-nav-icon">
                            <CatIcon size={17} stroke={1.9} />
                          </span>
                          <span className="dv-settings-nav-text">
                            <span className="dv-settings-nav-title">{cat.label}</span>
                            <span className="dv-settings-nav-sub">{cat.sub}</span>
                          </span>
                        </button>
                      );
                    })}
                  </nav>

                  <div className="dv-settings-detail wide">
                    <div key={proxyTab} className="dv-sub-enter">
              {proxyTab === "relay" && (
                <>
                  <div className="fc-filter-bar">
                    <div className="fc-search">
                      <IconSearch size={15} stroke={1.9} />
                      <input value={searchText} onChange={(e) => setSearchText(e.target.value)} placeholder={t("proxies.search")} />
                    </div>
                    {[
                      ["all", t("proxies.regionAll")],
                      ["hk", t("proxies.regionHk")],
                      ["jp", t("proxies.regionJp")],
                      ["sg", t("proxies.regionSg")],
                      ["tw", t("proxies.regionTw")],
                      ["us", t("proxies.regionUs")],
                    ].map(([code, label]) => (
                      <button key={code} className={`fc-chip ${regionFilter === code ? "active" : ""}`} onClick={() => setRegionFilter(code)}>
                        {regionFilter === code && <IconCheck size={13} stroke={2.4} />}
                        <span>{label}</span>
                      </button>
                    ))}
                  </div>

                  {filteredRelays.length === 0 ? (
                    <div className="fc-card tonal" style={{ padding: 24, alignItems: "flex-start" }}>
                      <div style={{ fontSize: 15, fontWeight: 700 }}>{t("proxies.emptyTitle")}</div>
                      <p className="m3-muted">{t("proxies.emptySub")}</p>
                      <button className="fc-btn filled sm" onClick={() => setPage("profiles")}>{t("proxies.goProfiles")}</button>
                    </div>
                  ) : (
                    <div className="fc-node-grid">
                      {filteredRelays.map((node) => {
                        const selected = node.name === overview.store.activeRelay;
                        const ms = delays[node.name];
                        const isPending = testingNode === node.name || pendingDelayNodes.has(node.name);
                        return (
                          <div
                            key={node.name}
                            className={`fc-node-card ${selected ? "selected" : ""}`}
                            onClick={() => handleSelectRelay(node.name)}
                          >
                            {selected && <span className="fc-node-check"><IconCheck size={13} stroke={2.5} /></span>}
                            <div>
                              <div className="fc-node-title" style={{ display: "flex", alignItems: "center", gap: 7 }}>
                                <Flag code={node.region} />
                                <span>{node.name}</span>
                              </div>
                              <div className="fc-node-sub">
                                {node.protocol.toUpperCase()}{selected ? t("proxies.currentRelay") : ""}
                              </div>
                            </div>
                            <div className="fc-node-foot">
                              <button
                                className={`mono ${isPending ? "fc-delay-muted" : ms > 0 ? (ms < 120 ? "fc-delay-ok" : "fc-delay-warn") : "fc-delay-muted"}`}
                                style={{ display: "inline-flex", alignItems: "center", gap: 4, padding: "2px 4px", borderRadius: 6 }}
                                title={t("proxies.testOneTitle")}
                                onClick={(e) => {
                                  e.stopPropagation();
                                  void handleTestSingleDelay(node.name);
                                }}
                              >
                                {isPending ? <IconLoader2 size={13} stroke={2.2} className="spin" /> : <IconBoltFilled size={13} />}
                                <span>
                                  {isPending ? t("proxies.testing") : ms > 0 ? `${ms} ms` : ms === -1 ? t("proxies.timeout") : t("proxies.testOne")}
                                </span>
                              </button>
                              <button
                                className="fc-icon-btn"
                                style={{ width: 28, height: 28, color: node.starred ? "var(--m3-warn)" : "var(--m3-outline)" }}
                                title={node.starred ? t("proxies.starRemove") : t("proxies.starAdd")}
                                onClick={(e) => {
                                  e.stopPropagation();
                                  if (native) void runAction(() => invoke("toggle_fallback_star", { relayName: node.name }));
                                }}
                              >
                                {node.starred ? <IconStarFilled size={16} /> : <IconStar size={16} stroke={1.85} />}
                              </button>
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  )}

                  {/* Iconic FlClash Bottom-Right Lightning Latency Test FAB */}
                  <button
                    className="fc-fab-square primary"
                    disabled={testingDelays || !overview.core.running}
                    onClick={handleTestAllDelays}
                    title="并发测试全部中转节点延迟（逐个实时回显）"
                  >
                    {testingDelays ? <IconLoader2 size={24} stroke={2.2} className="spin" /> : <IconBoltFilled size={24} />}
                  </button>
                </>
              )}

              {proxyTab === "exit" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 16, paddingBottom: 78 }}>
                  <div className="fc-node-grid" style={{ paddingBottom: 0 }}>
                    {overview.store.exitNodes.map((node) => {
                      const selected = node.refKey === overview.store.activeExitRef;
                      return (
                        <div
                          key={node.refKey}
                          className={`fc-node-card ${selected ? "selected-exit" : ""}`}
                          onClick={() => handleSelectExit(node.refKey)}
                        >
                          {selected && <span className="fc-node-check"><IconCheck size={13} stroke={2.5} /></span>}
                          <div>
                            <div className="fc-node-title" style={{ display: "flex", alignItems: "center", gap: 7 }}>
                              <Flag code={selected ? (exitFlagCode || node.region) : node.region} />
                              <span>{node.name}</span>
                            </div>
                            <div className="fc-node-sub mono">
                              {node.protocol.toUpperCase()} · {node.hostHint}
                            </div>
                          </div>
                          <div className="fc-node-foot">
                            <span style={{ color: selected ? "var(--m3-ok)" : "var(--m3-on-surface-variant)", fontSize: 12 }}>
                              {selected ? "当前锁定出口" : "点击设为出口"}
                            </span>
                            {node.sourceKind === "custom" && (
                              <button
                                className="fc-icon-btn"
                                style={{ width: 28, height: 28 }}
                                title="编辑静态出口"
                                onClick={(e) => { e.stopPropagation(); setProxyModal({ hop: "exit", initial: node }); }}
                              >
                                <IconPencil size={15} stroke={1.85} />
                              </button>
                            )}
                          </div>
                        </div>
                      );
                    })}
                  </div>

                  {/* Pinned IP Card */}
                  <div className="fc-card" style={{ maxWidth: 580 }}>
                    <div className="fc-card-heading">
                      <IconLock size={18} stroke={1.85} />
                      <span>出口 IP 锁死目标（IP Pinning）</span>
                    </div>
                    <p className="m3-muted">出口服务器本身为 IP 时会自动锁定；若使用域名出口，请在此手填期望的静态公网 IP，波动即熔断。</p>
                    <div style={{ display: "flex", gap: 10 }}>
                      <input
                        className="m3-input mono"
                        value={manualPinInput}
                        onChange={(e) => setManualPinInput(e.target.value)}
                        placeholder={overview.store.effectivePinnedIp || "自动从静态出口提取 IP"}
                      />
                      <button
                        className="fc-btn filled"
                        disabled={busy}
                        onClick={() => native && runAction(() => invoke("update_settings", { patch: { pinnedExitIp: manualPinInput.trim(), clearPinnedExitIp: manualPinInput.trim() === "" } }), "已更新锁定出口 IP")}
                      >
                        保存锁定
                      </button>
                    </div>
                  </div>
                </div>
              )}

              {proxyTab === "fallback" && (
                <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
                  <div className="fc-list-group">
                    <div className="fc-list-tile">
                      <div>
                        <div className="fc-tile-title">启用中转故障自动转移（Fallback）</div>
                        <div className="fc-tile-sub">当前中转节点超时或掉线时，自动切换至下方星标备选或历史可用节点，第二跳静态出口 IP 保持不变。</div>
                      </div>
                      <button
                        className={`fc-switch ${overview.store.fallbackEnabled ? "on" : ""}`}
                        onClick={() => native && runAction(() => invoke("update_settings", { patch: { fallbackEnabled: !overview.store.fallbackEnabled } }), !overview.store.fallbackEnabled ? "已开启中转故障自动转移" : "已切为手动固定中转")}
                      >
                        <span className="fc-switch-thumb">{overview.store.fallbackEnabled ? "✓" : ""}</span>
                      </button>
                    </div>

                    <div className="fc-list-tile">
                      <div>
                        <div className="fc-tile-title">断连自动刷新订阅并测速优选</div>
                        <div className="fc-tile-sub">连续换线仍无法连通时，自动拉取最新远程订阅、并发测速全部节点，并切入延迟最低的可达线路（10 分钟冷却）。</div>
                      </div>
                      <button
                        className={`fc-switch ${overview.store.autoRefreshOnFail ? "on" : ""}`}
                        onClick={() => {
                          const next = !overview.store.autoRefreshOnFail;
                          if (!native) {
                            setOverview((p) => ({ ...p, store: { ...p.store, autoRefreshOnFail: next } }));
                            return;
                          }
                          void runAction(() => invoke("update_settings", { patch: { autoRefreshOnFail: next } }), next ? "已开启断连自动刷新订阅并测速优选" : "已关闭断连自动刷新订阅并测速优选");
                        }}
                      >
                        <span className="fc-switch-thumb">{overview.store.autoRefreshOnFail ? "✓" : ""}</span>
                      </button>
                    </div>
                  </div>

                  {starredRelays.length === 0 ? (
                    <div className="fc-card tonal" style={{ padding: 20 }}>
                      <div style={{ fontSize: 14, fontWeight: 700 }}>当前未单独收藏星标节点</div>
                      <p className="m3-muted">故障转移默认按订阅顺序在所有可用中转节点间切换。你也可以在「第一跳 · 中转节点」里点亮常用高速节点的星标，组成专属优先池。</p>
                    </div>
                  ) : (
                    <div className="fc-node-grid">
                      {starredRelays.map((node) => (
                        <div key={node.name} className="fc-node-card" onClick={() => handleSelectRelay(node.name)}>
                          <div>
                            <div className="fc-node-title" style={{ display: "flex", alignItems: "center", gap: 7 }}>
                              <Flag code={node.region} />
                              <span>{node.name}</span>
                            </div>
                            <div className="fc-node-sub">{node.protocol.toUpperCase()}</div>
                          </div>
                          <div className="fc-node-foot">
                            <span className="fc-delay-ok">★ 优先备选</span>
                            <button
                              className="fc-icon-btn"
                              style={{ width: 28, height: 28, color: "var(--m3-warn)" }}
                              onClick={(e) => {
                                e.stopPropagation();
                                if (native) void runAction(() => invoke("toggle_fallback_star", { relayName: node.name }));
                              }}
                            >
                              <IconStarFilled size={16} />
                            </button>
                          </div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              )}
                    </div>
                  </div>
                </div>
              </>
            );
          })()}

          {/* ==================== PAGE 2.5: AI CAGE (ANTIGRAVITY / CLAUDE / CODEX) ==================== */}
          {page === "ai-cage" && isAndroid && (() => {
            const mode = overview.store.androidVpnMode || "ai_only";
            const isSingleRelayMode = (overview.store.hopMode || "dual") === "single_relay";
            const blocked = isSingleRelayMode ? !overview.core.running : (!overview.core.running || overview.gate.state !== "open");
            const aiAppsList = overview.androidAiApps || [];
            const enabledPkgs = overview.store.androidAiPackages || [];
            const togglePkg = (pkg) => {
              const next = enabledPkgs.includes(pkg)
                ? enabledPkgs.filter((p) => p !== pkg)
                : [...enabledPkgs, pkg];
              if (!native) return;
              void runAction(() => invoke("update_settings", { patch: { androidAiPackages: next } }), "已更新分应用 AI 护航列表");
            };
            const addCustomPkg = () => {
              const trimmed = androidPkgInput.trim();
              if (!trimmed || !trimmed.includes(".")) {
                showToast("请输入有效的 Android 应用包名，例如 com.anthropic.claude");
                return;
              }
              if (enabledPkgs.includes(trimmed)) {
                setAndroidPkgInput("");
                return;
              }
              const next = [...enabledPkgs, trimmed];
              setAndroidPkgInput("");
              if (native) {
                void runAction(() => invoke("update_settings", { patch: { androidAiPackages: next } }), `已加入 ${trimmed}`);
              }
            };

            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">AI Cage</h1>
                  <button
                    className="fc-btn outlined sm"
                    disabled={busy || !overview.core.running}
                    onClick={() => native && runAction(() => invoke("drill_trip"), "已触发熔断演练：TUN 闸门已切回 REJECT 并断开现存连接")}
                  >
                    演练熔断
                  </button>
                </div>

                <div className="fc-card tonal" style={{ padding: "14px 16px", marginBottom: 14, gap: 10 }}>
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
                    <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                      <Flag code={exitFlagCode} />
                      <span style={{ fontSize: 14, fontWeight: 700 }}>
                        静态出口：<span className="mono">{overview.gate.state === "tripped" ? "BLOCKED" : pinnedDisplay}</span>
                      </span>
                      <span className={`fc-badge sm ${gateVis.cls}`}>{gateVis.label}</span>
                    </div>
                  </div>
                  <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                    <button
                      className={`fc-btn sm ${mode === "ai_only" ? "filled" : "outlined"}`}
                      disabled={busy}
                      onClick={() => native && runAction(() => invoke("update_settings", { patch: { androidVpnMode: "ai_only" } }), "已切为 AI 专属护航（微信/银行原生直连）")}
                    >
                      🎯 AI 专属护航
                    </button>
                    <button
                      className={`fc-btn sm ${mode === "global" ? "filled" : "outlined"}`}
                      disabled={busy}
                      onClick={() => native && runAction(() => invoke("update_settings", { patch: { androidVpnMode: "global" } }), "已切为全局智能分流（国内直连）")}
                    >
                      🌐 全局智能分流
                    </button>
                  </div>
                  <p className="m3-muted" style={{ margin: 0, fontSize: 12 }}>
                    {mode === "ai_only"
                      ? "仅以下已勾选的 AI 应用进入 VPN 并锁死静态出口，微信/支付宝/银行/摄像头完全绕过 VPN，省电且零风控弹窗。"
                      : "全机海外流量走 DuoVect，国内流量走直连，AI 应用与域名依然强制锁死静态出口并受门卫 REJECT 硬熔断保护。"}
                  </p>
                </div>

                <div className="fc-ai-grid" style={{ marginBottom: 16 }}>
                  {aiAppsList.map((app) => (
                    <div key={app.packageName} className={`fc-ai-card ${app.enabled && app.installed && !blocked ? "managed" : ""}`}>
                      <div className="fc-ai-head" style={{ justifyContent: "space-between" }}>
                        <div style={{ minWidth: 0 }}>
                          <div className="fc-ai-name">{app.label}</div>
                          <div className="fc-ai-sub mono" style={{ fontSize: 11 }}>{app.packageName}</div>
                        </div>
                        <button
                          className={`fc-switch ${app.enabled ? "on" : ""}`}
                          disabled={busy}
                          onClick={() => togglePkg(app.packageName)}
                        >
                          <span className="fc-switch-thumb">{app.enabled ? "✓" : ""}</span>
                        </button>
                      </div>
                      <div className="fc-ai-badges">
                        <span className={`fc-badge sm ${app.installed ? "ok" : "neutral"}`}>
                          {app.installed ? "已安装" : "未安装"}
                        </span>
                        {app.enabled && (
                          <span className="fc-badge sm ok">已纳入铁笼</span>
                        )}
                      </div>
                      <div className="fc-ai-foot">
                        <button
                          className={`fc-btn sm ${blocked ? "tonal" : "filled"}`}
                          disabled={busy || blocked || !app.installed}
                          onClick={() => handleLaunchAndroidApp(app.packageName)}
                        >
                          <IconExternalLink size={15} stroke={2} />
                          <span>{blocked ? gateVis.label : app.installed ? "安全打开 App" : "未安装"}</span>
                        </button>
                      </div>
                    </div>
                  ))}
                </div>

                <div className="fc-card" style={{ padding: 14, gap: 8, marginBottom: 20 }}>
                  <div style={{ fontSize: 13, fontWeight: 700 }}>添加自定义应用包名</div>
                  <div style={{ display: "flex", gap: 8 }}>
                    <input
                      className="m3-input mono"
                      style={{ flex: 1, minWidth: 0 }}
                      value={androidPkgInput}
                      onChange={(e) => setAndroidPkgInput(e.target.value)}
                      placeholder="如 com.android.chrome"
                    />
                    <button className="fc-btn filled sm" disabled={busy} onClick={addCustomPkg}>添加</button>
                  </div>
                </div>
              </>
            );
          })()}

          {page === "ai-cage" && !isAndroid && (() => {
            const AI_META = {
              antigravity: {
                tag: "AG",
                accent: "#1a73e8",
                subtitle: "Google DeepMind Agent IDE",
                desc: "从此处启动时，桌面客户端和语言服务继承门卫代理。本机服务可通过回环地址通信。",
                found: overview.detected.antigravityFound,
                exeCount: (overview.detected.antigravityExes || []).length,
                checkUrl: null,
              },
              claude_desktop: {
                tag: "CL",
                accent: "#c2542b",
                subtitle: "Anthropic Claude Desktop",
                desc: "自动查找 Claude Desktop，启动时使用门卫代理和所选语言、时区。",
                found: overview.detected.claudeDesktopFound,
                exeCount: (overview.detected.claudeDesktopExes || []).length,
                checkUrl: "https://ip.net.coffee/claude/",
              },
              codex_desktop: {
                tag: "CX",
                accent: "#0b7a54",
                subtitle: "OpenAI Codex Desktop",
                desc: "为 Codex 桌面客户端和继承代理设置的子进程指定静态出口通道。",
                found: overview.detected.codexDesktopFound,
                exeCount: (overview.detected.codexDesktopExes || []).length,
                checkUrl: "https://ip.net.coffee/gpt/codex.html",
              },
              devin_desktop: {
                tag: "DV",
                accent: "#5b46d6",
                subtitle: "Cognition AI Devin",
                desc: "自动查找 Devin 的安装位置，启动时指定门卫代理并保留本机通信。",
                found: overview.detected.devinDesktopFound,
                exeCount: (overview.detected.devinDesktopExes || []).length,
                checkUrl: null,
              },
              orca_desktop: {
                tag: "OR",
                accent: "#0284c7",
                subtitle: "Orca Multi-Agent & CLI Workspace",
                desc: "自动查找 Orca 安装位置；从此处启动时，Orca 及内部拉起的全部 CLI（Claude Code / Codex / Node 等）均继承门卫代理。",
                found: overview.detected.orcaDesktopFound,
                exeCount: (overview.detected.orcaDesktopExes || []).length,
                checkUrl: null,
              },
            };

            const aiOrder = ["antigravity", "claude_desktop", "codex_desktop", "devin_desktop", "orca_desktop"];
            const aiApps = aiOrder
              .map((kind) => overview.store.cagedApps.find((a) => a.kind === kind))
              .filter(Boolean)
              .concat(overview.store.cagedApps.filter((a) => a.kind === "ai_custom" || a.kind === "custom"));
            const isSingleRelayMode = (overview.store.hopMode || "dual") === "single_relay";
            const blocked = isSingleRelayMode ? !overview.core.running : (!overview.core.running || overview.gate.state !== "open");
            const hasLegacyRules = firewallRules.some((rule) =>
              /^HopWay-NetCage-(antigravity|claude-desktop|codex-desktop|devin-desktop|orca-desktop)-((Ext|LoopTcp|LoopUdp)-[0-9]+|pf)$/.test(rule.name));

            const cageCategories = [
              {
                id: "apps",
                label: "受保护应用",
                sub: `${aiApps.length} 个应用 · ${gateVis.label}`,
                icon: IconCpu,
                badge: overview.gate.state === "open",
              },
              {
                id: "env",
                label: "终端与出口",
                sub: `${overview.gate.state === "tripped" ? "BLOCKED" : pinnedDisplay} · :${overview.store.cagePort}`,
                icon: IconTerminal2,
              },
              {
                id: "verify",
                label: "纯净度体检",
                sub: "Claude · ChatGPT / Codex 专项复测",
                icon: IconCompass,
              },
            ];

            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">AI Cage</h1>
                  <div style={{ display: "flex", gap: 8 }}>
                    <button
                      className="fc-btn tonal sm"
                      disabled={busy || !overview.core.running}
                      onClick={() => native && runAction(() => invoke("recheck_exit"), t("dash.recheck"))}
                    >
                      <IconRefresh size={14} stroke={2} />
                      <span>{t("dash.recheck")}</span>
                    </button>
                    <button className="fc-btn filled sm" onClick={() => setAppModal({ initial: null, kind: "ai_custom" })}>
                      <IconPlus size={15} stroke={2.3} />
                      <span>{t("cage.addApp")}</span>
                    </button>
                  </div>
                </div>

                <div className="dv-settings-ld">
                  <nav className="dv-settings-nav" role="tablist" aria-label="AI Cage">
                    {cageCategories.map((cat) => {
                      const CatIcon = cat.icon;
                      const active = cageTab === cat.id;
                      return (
                        <button
                          key={cat.id}
                          type="button"
                          role="tab"
                          aria-selected={active}
                          className={`dv-settings-nav-item ${active ? "active" : ""}`}
                          onClick={() => setCageTab(cat.id)}
                        >
                          <span className="dv-settings-nav-icon">
                            <CatIcon size={17} stroke={1.9} />
                          </span>
                          <span className="dv-settings-nav-text">
                            <span className="dv-settings-nav-title">
                              {cat.label}
                              {cat.badge && <span className="fc-dot ok" style={{ width: 6, height: 6 }} />}
                            </span>
                            <span className="dv-settings-nav-sub">{cat.sub}</span>
                          </span>
                        </button>
                      );
                    })}
                  </nav>

                  <div className="dv-settings-detail ai-grid-detail">
                    <div key={cageTab} className="dv-sub-enter">
                {cageTab === "apps" && (
                  <>
                {hasLegacyRules && (
                  <div className="fc-card tonal" style={{ marginBottom: 16, padding: 16 }}>
                    <span>检测到旧版 AI Cage 的常驻拦截规则，直接打开应用时可能无法联网。</span>
                    <button className="fc-btn tonal sm" disabled={busy}
                      onClick={() => changeFirewall("remove_legacy_ai_locks", {}, "旧版 AI Cage 规则已还原")}>
                      还原旧规则
                    </button>
                  </div>
                )}

                {isSingleRelayMode && (
                  <div className="fc-card tonal" style={{ marginBottom: 16, padding: "14px 18px", background: "var(--m3-warn-container)", color: "var(--m3-on-warn-container)" }}>
                    <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 10 }}>
                      <span style={{ fontSize: 13, fontWeight: 500 }}>{t("cage.singleRelayBanner")}</span>
                      <span className="fc-badge sm warn">{t("cage.singleRelayBadge")}</span>
                    </div>
                  </div>
                )}

                {/* Unified AI Cage Cards (Built-in + User-Added Custom Apps) */}
                <div className="fc-ai-grid">
                  {aiApps.map((app) => {
                    const isCustom = app.kind === "ai_custom" || app.kind === "custom";
                    const meta = AI_META[app.kind] || { tag: "AI", accent: "var(--m3-primary)", subtitle: "自定义受保护应用", desc: "", found: true, exeCount: 1 };
                    const managedRunning = (overview.launchedCageAppIds || []).includes(app.id);
                    const appIconUrl = overview.detected.appIcons?.[app.id];
                    const tzLabel = !app.timezone || app.timezone.toLowerCase() === "auto" ? t("cage.tzAuto") : app.timezone;
                    return (
                      <div key={app.id} className={`fc-ai-card ${managedRunning && !blocked ? "managed" : ""}`}>
                        <div className="fc-ai-head">
                          <div style={{ display: "flex", alignItems: "center", gap: 12, minWidth: 0 }}>
                            <div className={`fc-ai-avatar app-icon ${managedRunning && !blocked ? "lit" : ""}`}>
                              <AiAppIcon kind={app.kind} name={app.name} iconSrc={appIconUrl} accent={meta.accent} />
                            </div>
                            <div style={{ minWidth: 0 }}>
                              <div className="fc-ai-name">{app.name}</div>
                              <div className="fc-ai-sub">{meta.subtitle}</div>
                            </div>
                          </div>
                        </div>

                        {meta.desc && <p className="fc-ai-desc">{meta.desc}</p>}

                        <div className="fc-ai-meta-line mono">
                          <span className={meta.found ? "ok" : "warn"}>
                            {isCustom ? "已指定路径" : meta.found ? `${meta.exeCount} 个程序` : "需指定路径"}
                          </span>
                          <span className="sep">·</span>
                          <span>{tzLabel}</span>
                          <span className="sep">·</span>
                          <span>{app.lang}</span>
                          {managedRunning && (
                            <>
                              <span className="sep">·</span>
                              <span className="fc-ai-live-tag" title="退出 DuoVect 时将优雅同步关闭该应用">
                                <span className="fc-dot ok" />
                                已托管
                              </span>
                            </>
                          )}
                        </div>
                        {(() => {
                          const qid = app.kind === "antigravity" ? "antigravity" : app.kind === "codex_desktop" ? "codex" : null;
                          const qp = qid ? (quotaSnap?.providers || []).find((x) => x.id === qid) : null;
                          if (!qp || qp.primaryPct == null) return null;
                          return (
                            <div className="dv-ai-quota-inline">
                              <div className="dv-ai-quota-line">
                                <span>{qid === "antigravity" ? "Gemini 5h" : "5-hour"}</span>
                                <span className={`mono ${qp.lowAlert ? "err" : ""}`}>{qp.primaryPct}%</span>
                              </div>
                              <div className="dv-q-track">
                                <div
                                  className={`dv-q-fill ${qp.lowAlert ? "err" : qid === "antigravity" ? "ag" : "cx"}`}
                                  style={{ width: `${Math.max(2, qp.primaryPct)}%` }}
                                />
                              </div>
                            </div>
                          );
                        })()}

                        <div className="fc-ai-foot">
                          <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
                            <button
                              className="fc-icon-btn"
                              title="编辑路径 / 时区 / 语言"
                              onClick={() => setAppModal({ initial: app })}
                            >
                              <IconPencil size={16} stroke={1.85} />
                            </button>
                            {isCustom && (
                              <button
                                className="fc-icon-btn"
                                title="移出 AI Cage"
                                disabled={busy}
                                onClick={() => native && runAction(() => invoke("remove_caged_app", { appId: app.id }), `已移出「${app.name}」`)}
                              >
                                <IconTrash size={15} stroke={1.85} />
                              </button>
                            )}
                          </div>

                          <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                            {managedRunning && (
                              <button
                                className="fc-icon-btn"
                                title="优雅关闭该托管应用"
                                disabled={busy}
                                onClick={() => handleCloseCagedApp(app.id)}
                              >
                                <IconX size={15} stroke={2} />
                              </button>
                            )}
                            <button
                              className={`fc-btn sm ${blocked ? "tonal" : "filled"}`}
                              disabled={busy || blocked}
                              title={blocked ? gateVis.label : managedRunning ? "切换到已运行窗口" : "使用门卫代理启动"}
                              onClick={() => handleLaunchApp(app.id)}
                            >
                              <IconExternalLink size={15} stroke={2} />
                              <span>{blocked ? gateVis.label : managedRunning ? t("cage.switchWindow") : t("cage.openViaCage")}</span>
                            </button>
                          </div>
                        </div>
                      </div>
                    );
                  })}
                </div>
                  </>
                )}

                {cageTab === "env" && (
                  <div className="fc-card tonal" style={{ padding: "18px 20px", gap: 14 }}>
                    <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 10 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                        <Flag code={exitFlagCode} />
                        <span style={{ fontSize: 15, fontWeight: 700 }}>
                          {t("cage.cleanExit")}<span className="mono">{overview.gate.state === "tripped" ? "BLOCKED" : pinnedDisplay}</span>
                        </span>
                        <span className={`fc-badge sm ${gateVis.cls}`}>{gateVis.label}</span>
                      </div>
                      <div className="mono" style={{ fontSize: 12, color: "var(--m3-on-surface-variant)" }}>
                        {t("cage.gateInfo", { port: overview.store.cagePort, count: overview.gate.activeConnections })}
                      </div>
                    </div>
                    <p className="m3-muted" style={{ margin: 0 }}>{t("cage.desc")}</p>
                    <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                      <button
                        className="fc-btn filled sm"
                        disabled={busy || blocked}
                        title={blocked ? gateVis.label : t("cage.openTerminal")}
                        onClick={handleLaunchCagedTerminal}
                      >
                        <IconTerminal2 size={15} stroke={1.9} />
                        <span>{t("cage.openTerminal")}</span>
                      </button>
                      <button
                        className="fc-btn tonal sm"
                        title={t("cage.copyCli")}
                        onClick={handleCopyCliEnv}
                      >
                        <IconCopy size={14} stroke={1.9} />
                        <span>{t("cage.copyCli")}</span>
                      </button>
                    </div>
                  </div>
                )}

                {cageTab === "verify" && (
                  <>
                    <div className="fc-section-label">干净环境一键复测（通过 Net Cage 隔离纯净浏览器）</div>
                    <div className="fc-list-group">
                      <div className="fc-list-tile">
                        <div style={{ minWidth: 0 }}>
                          <div className="fc-tile-title">Claude 出口与防泄露体检</div>
                          <div className="fc-tile-sub mono">ip.net.coffee/claude/</div>
                        </div>
                        <button
                          className="fc-btn tonal sm"
                          disabled={busy}
                          onClick={() => handleLaunchApp("clean-browser", "https://ip.net.coffee/claude/")}
                        >
                          <IconCompass size={15} stroke={1.85} />
                          <span>立即复测</span>
                        </button>
                      </div>
                      <div className="fc-list-tile">
                        <div style={{ minWidth: 0 }}>
                          <div className="fc-tile-title">ChatGPT · Codex TCP/UDP/DNS 体检</div>
                          <div className="fc-tile-sub mono">ip.net.coffee/gpt/codex.html</div>
                        </div>
                        <button
                          className="fc-btn tonal sm"
                          disabled={busy}
                          onClick={() => handleLaunchApp("clean-browser", "https://ip.net.coffee/gpt/codex.html")}
                        >
                          <IconCompass size={15} stroke={1.85} />
                          <span>立即复测</span>
                        </button>
                      </div>
                    </div>
                  </>
                )}
                    </div>
                  </div>
                </div>
              </>
            );
          })()}

          {/* ==================== PAGE 3.5: AI TOKEN & QUOTA ==================== */}
          {page === "quota" && !isAndroid && (
            <AiQuotaPage
              quotaSnap={quotaSnap}
              range={quotaRange}
              onRangeChange={(r) => setQuotaRange(r)}
              loading={quotaLoading}
              onRefresh={(force) => void refreshQuota(force, quotaRange)}
              volcengineConfigured={Boolean(overview.store.volcengineConfigured)}
              volcengineAkHint={overview.store.volcengineAkHint || ""}
              onSaveVolcengine={async (ak, sk) => {
                if (!native) return;
                await runAction(
                  () => invoke("update_settings", { patch: { volcengineAk: ak, volcengineSk: sk } }),
                  t("quota.veSaved"),
                );
                void refreshQuota(true, quotaRange);
              }}
              busy={busy}
              t={t}
            />
          )}

          {/* ==================== PAGE 4: PROFILES (FLCLASH-STYLE SUBSCRIPTIONS & EXITS) ==================== */}
          {page === "profiles" && (() => {
            const hasUrlSub = [...overview.store.relaySubscriptions, ...overview.store.exitSubscriptions].some((s) => s.enabled && s.sourceKind === "url");
            const renderSubCard = (sub, hop) => {
              const info = sub.subInfo;
              const used = info ? (info.upload || 0) + (info.download || 0) : 0;
              const total = info?.total || 0;
              const pct = total > 0 ? Math.min(100, Math.round((used / total) * 100)) : 0;
              const barCls = pct >= 95 ? "err" : pct >= 85 ? "warn" : "ok";
              const isRefreshing = refreshingSubId === sub.id || refreshingSubId === "all";
              const sourceLabel = sub.sourceKind === "file" ? "本地文件" : sub.sourceKind === "text" ? "文本导入" : "URL 订阅";
              return (
                <div key={sub.id} className={`fc-profile-card ${sub.enabled ? "active" : "disabled"}`}>
                  <div className="fc-profile-head">
                    <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
                      <div className="fc-tile-icon" style={{ color: hop === "exit" ? "var(--m3-ok)" : "var(--m3-primary)" }}>
                        {hop === "exit" ? <IconFolder size={20} stroke={1.8} /> : <IconWorld size={20} stroke={1.8} />}
                      </div>
                      <div style={{ minWidth: 0 }}>
                        <div className="fc-profile-name">{sub.name}</div>
                        <div className="fc-profile-meta">
                          <span>{sourceLabel}</span>
                          <span>·</span>
                          <span>{sub.nodeCount} 个节点</span>
                          <span>·</span>
                          <span>更新于 {fmtRelativeTime(sub.updatedAt)}</span>
                        </div>
                      </div>
                    </div>
                    <button
                      className={`fc-switch ${sub.enabled ? "on" : ""}`}
                      disabled={busy}
                      title={sub.enabled ? "禁用此订阅" : "启用此订阅"}
                      onClick={() => native && runAction(
                        () => invoke("toggle_subscription_enabled", { hop, id: sub.id, enabled: !sub.enabled }),
                        sub.enabled ? `已停用「${sub.name}」` : `已启用「${sub.name}」`,
                      )}
                    >
                      <span className="fc-switch-thumb">{sub.enabled ? "✓" : ""}</span>
                    </button>
                  </div>

                  {total > 0 && (
                    <div className="fc-traffic-box">
                      <div className="fc-traffic-bar">
                        <div className={`fc-traffic-fill ${barCls}`} style={{ width: `${pct}%` }} />
                      </div>
                      <div className="fc-traffic-text mono">
                        <span>已用 {fmtBytes(used)} / {fmtBytes(total)}</span>
                        <span>到期 {fmtDate(info?.expire)}</span>
                      </div>
                    </div>
                  )}

                  <div className="fc-profile-foot">
                    <div className="fc-profile-tags">
                      <span className="fc-mini-tag mono">{sub.urlHint}</span>
                      {sub.sourceKind === "url" && (
                        <span className="fc-mini-tag">
                          {sub.autoUpdateHours > 0 ? `自动 ${sub.autoUpdateHours}h` : "手动更新"}
                        </span>
                      )}
                      {sub.sourceKind === "url" && sub.useProxy && (
                        <span className="fc-mini-tag">代理拉取</span>
                      )}
                    </div>
                    <div style={{ display: "flex", alignItems: "center", gap: 4 }}>
                      {sub.sourceKind === "url" && (
                        <button
                          className="fc-icon-btn"
                          style={{ color: "var(--m3-primary)" }}
                          disabled={busy || isRefreshing}
                          title="立即刷新订阅（自动直连/代理回退）"
                          onClick={async () => {
                            if (!native) return;
                            setRefreshingSubId(sub.id);
                            try {
                              await runAction(() => invoke("refresh_subscription", { hop, id: sub.id }), `已刷新订阅「${sub.name}」`);
                            } finally {
                              setRefreshingSubId(null);
                            }
                          }}
                        >
                          <IconRefresh size={17} stroke={1.85} className={isRefreshing ? "spin" : ""} />
                        </button>
                      )}
                      <button
                        className="fc-icon-btn"
                        title="编辑订阅设置"
                        onClick={() => setSubModal({ hop, initial: sub, initialMode: sub.sourceKind || "url" })}
                      >
                        <IconPencil size={16} stroke={1.85} />
                      </button>
                      <button
                        className="fc-icon-btn"
                        title="删除订阅"
                        onClick={() => native && runAction(() => invoke("delete_subscription", { hop, id: sub.id }), `已删除订阅「${sub.name}」`)}
                      >
                        <IconTrash size={16} stroke={1.85} />
                      </button>
                    </div>
                  </div>
                </div>
              );
            };

            const profilesCategories = [
              {
                id: "relay",
                label: "第一跳 · 中转订阅",
                sub: `${overview.store.relaySubscriptions.length} 个订阅 · ${overview.store.relayNodes.length} 节点`,
                icon: IconWorld,
              },
              {
                id: "exit",
                label: "第二跳 · 静态出口",
                sub: `${overview.store.exitSubscriptions.length} 订阅 · ${overview.store.exitNodes.length} 出口`,
                icon: IconLock,
              },
              {
                id: "import",
                label: "导入与迁移",
                sub: "剪贴板 · .dat 种子 · Clash Verge",
                icon: IconFolderOpen,
              },
            ];

            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">{t("profiles.title")}</h1>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    {hasUrlSub && (
                      <button
                        className="fc-btn tonal sm"
                        disabled={busy || refreshingSubId !== null}
                        onClick={async () => {
                          if (!native) return;
                          setRefreshingSubId("all");
                          try {
                            await runAction(() => invoke("refresh_all_subscriptions"), "全部远程订阅已更新");
                          } finally {
                            setRefreshingSubId(null);
                          }
                        }}
                      >
                        <IconRefresh size={15} stroke={1.85} className={refreshingSubId === "all" ? "spin" : ""} />
                        <span>{refreshingSubId === "all" ? "更新中..." : "全部更新"}</span>
                      </button>
                    )}
                    <input
                      ref={seedFileRef}
                      type="file"
                      accept=".dat"
                      style={{ display: "none" }}
                      onChange={handleImportSeedFile}
                    />
                    <button className="fc-btn filled sm" onClick={() => setAddProfileMenu(true)}>
                      <IconPlus size={15} stroke={2.3} />
                      <span>添加配置</span>
                    </button>
                  </div>
                </div>

                <div className="dv-settings-ld">
                  <nav className="dv-settings-nav" role="tablist" aria-label={t("profiles.title")}>
                    {profilesCategories.map((cat) => {
                      const CatIcon = cat.icon;
                      const active = profilesTab === cat.id;
                      return (
                        <button
                          key={cat.id}
                          type="button"
                          role="tab"
                          aria-selected={active}
                          className={`dv-settings-nav-item ${active ? "active" : ""}`}
                          onClick={() => setProfilesTab(cat.id)}
                        >
                          <span className="dv-settings-nav-icon">
                            <CatIcon size={17} stroke={1.9} />
                          </span>
                          <span className="dv-settings-nav-text">
                            <span className="dv-settings-nav-title">{cat.label}</span>
                            <span className="dv-settings-nav-sub">{cat.sub}</span>
                          </span>
                        </button>
                      );
                    })}
                  </nav>

                  <div className="dv-settings-detail">
                    <div key={profilesTab} className="dv-sub-enter">
                {profilesTab === "relay" && (
                  <>
                    <div className="fc-section-label">第一跳 · 中转订阅（URL / 本地文件 / 剪贴板，支持定时刷新）</div>
                    {overview.store.relaySubscriptions.length === 0 ? (
                      <div className="fc-card tonal" style={{ padding: 20 }}>
                        <div style={{ fontSize: 14, fontWeight: 700 }}>尚未添加中转订阅</div>
                        <p className="m3-muted">支持像 FlClash 一样从 URL 订阅、本地 YAML 文件或剪贴板导入机场节点。</p>
                        <div style={{ display: "flex", gap: 8 }}>
                          <button className="fc-btn filled sm" onClick={() => setSubModal({ hop: "relay", initial: null, initialMode: "url" })}>从 URL 导入</button>
                          <button className="fc-btn tonal sm" onClick={() => setSubModal({ hop: "relay", initial: null, initialMode: "file" })}>本地文件导入</button>
                        </div>
                      </div>
                    ) : (
                      <div className="fc-profile-grid">
                        {overview.store.relaySubscriptions.map((sub) => renderSubCard(sub, "relay"))}
                      </div>
                    )}
                  </>
                )}

                {profilesTab === "exit" && (
                  <>
                    <div className="fc-section-label">第二跳 · 静态出口与出口订阅（如 LinkStatic，可随时更换）</div>
                    {overview.store.exitSubscriptions.length > 0 && (
                      <div className="fc-profile-grid" style={{ marginBottom: 14 }}>
                        {overview.store.exitSubscriptions.map((sub) => renderSubCard(sub, "exit"))}
                      </div>
                    )}

                    <div className="fc-list-group">
                      {overview.store.exitNodes.filter((n) => n.sourceKind === "custom").map((node) => (
                        <div key={node.refKey} className="fc-list-tile">
                          <div className="fc-tile-left">
                            <div className="fc-tile-icon" style={{ color: "var(--m3-ok)" }}><IconLock size={20} stroke={1.8} /></div>
                            <div>
                              <div className="fc-tile-title">{node.name}</div>
                              <div className="fc-tile-sub mono">{node.protocol.toUpperCase()} · {node.hostHint} · DPAPI 已加密</div>
                            </div>
                          </div>
                          <div style={{ display: "flex", gap: 8 }}>
                            <button className="fc-btn tonal sm" onClick={() => setProxyModal({ hop: "exit", initial: node })}>编辑</button>
                            <button className="fc-icon-btn" title="删除" onClick={() => native && runAction(() => invoke("delete_custom_proxy", { hop: "exit", id: node.sourceId }), "已删除静态出口")}><IconTrash size={16} stroke={1.85} /></button>
                          </div>
                        </div>
                      ))}

                      {overview.store.exitNodes.length === 0 && (
                        <div className="fc-list-tile" style={{ color: "var(--m3-on-surface-variant)" }}>
                          尚未添加静态出口节点，请点击右上角「添加配置」添加 LinkStatic SOCKS5 或出口订阅。
                        </div>
                      )}
                    </div>
                  </>
                )}

                {profilesTab === "import" && (
                  <>
                    <div className="fc-section-label">快速导入与配置迁移</div>
                    <div className="fc-list-group">
                      <div className="fc-list-tile">
                        <div className="fc-tile-left">
                          <div className="fc-tile-icon"><IconCopy size={19} stroke={1.85} /></div>
                          <div>
                            <div className="fc-tile-title">{t("import.clipboard")}</div>
                            <div className="fc-tile-sub">自动识别订阅链接、节点 URI 或 ip:port:user:pass 静态出口</div>
                          </div>
                        </div>
                        <button className="fc-btn tonal sm" disabled={busy} onClick={() => void handleSmartClipboardImport()}>
                          立即导入
                        </button>
                      </div>

                      <div className="fc-list-tile">
                        <div className="fc-tile-left">
                          <div className="fc-tile-icon"><IconFolderOpen size={19} stroke={1.85} /></div>
                          <div>
                            <div className="fc-tile-title">导入加密种子文件 (.dat)</div>
                            <div className="fc-tile-sub">从导出的配置种子恢复订阅与静态出口信息</div>
                          </div>
                        </div>
                        <button className="fc-btn tonal sm" disabled={busy} onClick={() => seedFileRef.current?.click()}>
                          选择文件
                        </button>
                      </div>

                      {overview.vergeImportAvailable && (
                        <div className="fc-list-tile">
                          <div className="fc-tile-left">
                            <div className="fc-tile-icon"><IconArrowsShuffle size={19} stroke={1.85} /></div>
                            <div>
                              <div className="fc-tile-title">从 Clash Verge 迁移</div>
                              <div className="fc-tile-sub">检测并导入本机 Clash Verge 中的订阅配置</div>
                            </div>
                          </div>
                          <button className="fc-btn tonal sm" disabled={busy} onClick={() => native && runAction(() => invoke("import_from_clash_verge"), "已从 Clash Verge 导入配置")}>
                            一键迁移
                          </button>
                        </div>
                      )}
                    </div>
                  </>
                )}
                    </div>
                  </div>
                </div>
              </>
            );
          })()}

          {/* ==================== PAGE 4.5: PERSISTENT LOGS (SIZE-BOUNDED RING LOG) ==================== */}
          {page === "logs" && (() => {
            const CAT_LABEL = {
              core: t("logs.catCore"),
              cage: t("logs.catCage"),
              proxy: t("logs.catProxy"),
              sub: t("logs.catSub"),
              system: t("logs.catSystem"),
            };
            const LVL_LABEL = {
              ok: t("logs.lvlOk"),
              info: t("logs.lvlInfo"),
              warn: t("logs.lvlWarn"),
              err: t("logs.lvlErr"),
            };
            const q = logSearch.trim().toLowerCase();
            const visibleLogs = (logsSnap.entries || []).filter((ev) => {
              if (logLevelFilter !== "all" && ev.level !== logLevelFilter) return false;
              if (q && !ev.message.toLowerCase().includes(q) && !(ev.category || "").toLowerCase().includes(q)) return false;
              return true;
            });
            const pct = logsSnap.maxBytes > 0 ? Math.min(100, Math.round((logsSnap.fileBytes / logsSnap.maxBytes) * 100)) : 0;

            const handleCopyLogs = async () => {
              const text = visibleLogs
                .slice(0, 200)
                .map((ev) => `[${fmtDateTime(ev.timestamp)}] [${(ev.level || "info").toUpperCase()}] [${ev.category || "system"}] ${ev.message}`)
                .join("\n");
              try {
                await navigator.clipboard.writeText(text || "暂无日志");
                showToast(`已复制 ${Math.min(visibleLogs.length, 200)} 条日志到剪贴板`);
              } catch {
                showToast("复制日志失败");
              }
            };

            const handleClearLogs = async () => {
              if (!native) {
                setLogsSnap((prev) => ({ ...prev, entries: [], fileBytes: 0 }));
                showToast("已清空日志");
                return;
              }
              try {
                const snap = await invoke("clear_logs");
                setLogsSnap(snap);
                showToast("已清空历史日志");
              } catch (err) {
                showToast(String(err));
              }
            };

            const logsCategories = [
              {
                id: "logs",
                label: t("logs.tabLogs"),
                sub: `${logsSnap.entries.length} 条 · ${pct}% 容量`,
                icon: IconFileText,
              },
              {
                id: "connections",
                label: t("logs.tabConnections"),
                sub: `${(connSnap.connections || []).length} 条活跃连接`,
                icon: IconArrowsShuffle,
              },
              {
                id: "diagnostics",
                label: t("logs.tabDiagnostics"),
                sub: "出口纯度 · 分流模拟",
                icon: IconShieldCheck,
              },
              {
                id: "failover",
                label: t("logs.tabFailover"),
                sub: "切线与自动恢复记录",
                icon: IconBoltFilled,
              },
            ];

            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">{t("logs.title")}</h1>
                </div>

                <div className="dv-settings-ld">
                  <nav className="dv-settings-nav" role="tablist" aria-label={t("logs.title")}>
                    {logsCategories.map((cat) => {
                      const CatIcon = cat.icon;
                      const active = logsSubTab === cat.id;
                      return (
                        <button
                          key={cat.id}
                          type="button"
                          role="tab"
                          aria-selected={active}
                          className={`dv-settings-nav-item ${active ? "active" : ""}`}
                          onClick={() => setLogsSubTab(cat.id)}
                        >
                          <span className="dv-settings-nav-icon">
                            <CatIcon size={17} stroke={1.9} />
                          </span>
                          <span className="dv-settings-nav-text">
                            <span className="dv-settings-nav-title">{cat.label}</span>
                            <span className="dv-settings-nav-sub">{cat.sub}</span>
                          </span>
                        </button>
                      );
                    })}
                  </nav>

                  <div className="dv-settings-detail wide">
                    <div key={logsSubTab} className="dv-sub-enter">
                {/* SUBTAB 1: RUNTIME LOGS */}
                {logsSubTab === "logs" && (
                  <>
                    <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginBottom: 14 }}>
                      <button className="fc-btn tonal sm" onClick={() => void refreshLogs()}>
                        <IconRefresh size={15} stroke={1.9} />
                        <span>{t("logs.refresh")}</span>
                      </button>
                      <button className="fc-btn tonal sm" onClick={() => void handleCopyLogs()} disabled={visibleLogs.length === 0}>
                        <IconCopy size={15} stroke={1.9} />
                        <span>{t("logs.copy")}</span>
                      </button>
                      {native && (
                        <button className="fc-btn tonal sm" onClick={() => invoke("open_logs_folder").catch((e) => showToast(String(e)))}>
                          <IconFolderOpen size={15} stroke={1.9} />
                          <span>{t("logs.openDir")}</span>
                        </button>
                      )}
                      <button className="fc-btn danger sm" onClick={() => void handleClearLogs()}>
                        <IconTrash size={15} stroke={1.9} />
                        <span>{t("logs.clear")}</span>
                      </button>
                    </div>

                    <div className="fc-card tonal" style={{ padding: "14px 18px", marginBottom: 14, gap: 10 }}>
                      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 10 }}>
                        <div style={{ fontSize: 13, fontWeight: 700 }}>
                          {t("logs.ringSummary", { count: logsSnap.entries.length, max: fmtBytes(logsSnap.maxBytes) })}
                        </div>
                        <div className="mono" style={{ fontSize: 12, color: "var(--m3-on-surface-variant)" }}>
                          {fmtBytes(logsSnap.fileBytes)} / {fmtBytes(logsSnap.maxBytes)} ({pct}%)
                        </div>
                      </div>
                      <div className="fc-traffic-bar">
                        <div className={`fc-traffic-fill ${pct >= 90 ? "warn" : "ok"}`} style={{ width: `${Math.max(pct, logsSnap.fileBytes > 0 ? 2 : 0)}%` }} />
                      </div>
                      {logsSnap.filePath && (
                        <div className="mono" style={{ fontSize: 11, color: "var(--m3-on-surface-variant)", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                          {logsSnap.filePath}
                        </div>
                      )}
                    </div>

                    <div className="fc-filter-bar" style={{ marginBottom: 14 }}>
                      <div className="fc-search">
                        <IconSearch size={15} stroke={1.9} />
                        <input value={logSearch} onChange={(e) => setLogSearch(e.target.value)} placeholder={t("logs.searchPlaceholder")} />
                      </div>
                      {[
                        ["all", t("logs.all")],
                        ["ok", t("logs.lvlOk")],
                        ["info", t("logs.lvlInfo")],
                        ["warn", t("logs.lvlWarn")],
                        ["err", t("logs.lvlErr")],
                      ].map(([lvl, label]) => (
                        <button key={lvl} className={`fc-chip ${logLevelFilter === lvl ? "active" : ""}`} onClick={() => setLogLevelFilter(lvl)}>
                          {logLevelFilter === lvl && <IconCheck size={13} stroke={2.4} />}
                          <span>{label}</span>
                        </button>
                      ))}
                    </div>

                    <div className="fc-log-list">
                      {visibleLogs.length === 0 ? (
                        <div style={{ padding: 28, textAlign: "center", fontSize: 13, color: "var(--m3-on-surface-variant)" }}>
                          {t("logs.empty")}
                        </div>
                      ) : (
                        visibleLogs.map((ev) => (
                          <div key={ev.id} className="fc-log-row">
                            <span className={`fc-dot ${ev.level === "ok" ? "ok" : ev.level === "err" ? "err" : ev.level === "warn" ? "warn" : "neutral"}`} />
                            <span className="fc-log-time mono">{fmtDateTime(ev.timestamp)}</span>
                            <span className={`fc-log-lvl ${ev.level}`}>{LVL_LABEL[ev.level] || "信息"}</span>
                            <span className="fc-log-cat">{CAT_LABEL[ev.category] || ev.category || "系统"}</span>
                            <span className="fc-log-msg">{ev.message}</span>
                          </div>
                        ))
                      )}
                    </div>
                  </>
                )}

                {/* SUBTAB 2: LIVE CONNECTIONS + ONE-CLICK BYPASS */}
                {logsSubTab === "connections" && (() => {
                  const cq = connSearch.trim().toLowerCase();
                  const routeLabel = (rk) =>
                    rk === "direct" ? t("conn.routeDirect")
                      : rk === "hop2" ? t("conn.routeHop2")
                      : rk === "reject" ? t("conn.routeReject")
                      : t("conn.routeHop1");
                  const list = (connSnap.connections || []).filter((c) => {
                    if (connRouteFilter !== "all" && c.routeKind !== connRouteFilter) return false;
                    if (cq && !c.host.toLowerCase().includes(cq) && !c.process.toLowerCase().includes(cq) && !c.rule.toLowerCase().includes(cq)) return false;
                    return true;
                  });
                  const customRules = connSnap.customRules || overview.store.customDailyRules || [];
                  const doBypass = async (kind, value) => {
                    if (!value) return;
                    if (!native) {
                      showToast(`Demo: ${kind} -> ${value}`);
                      return;
                    }
                    await runAction(() => invoke("add_bypass_rule", { kind, value }), `${value} → DIRECT`);
                    void refreshConnections();
                  };
                  const doRemoveRule = async (rule) => {
                    if (!native) return;
                    await runAction(() => invoke("remove_bypass_rule", { rule }), rule);
                    void refreshConnections();
                  };
                  return (
                    <>
                      <div className="fc-filter-bar" style={{ marginBottom: 12 }}>
                        <div className="fc-search">
                          <IconSearch size={15} stroke={1.9} />
                          <input value={connSearch} onChange={(e) => setConnSearch(e.target.value)} placeholder={t("conn.searchPlaceholder")} />
                        </div>
                        {[
                          ["all", t("logs.all")],
                          ["hop2", t("conn.routeHop2")],
                          ["hop1", t("conn.routeHop1")],
                          ["direct", t("conn.routeDirect")],
                        ].map(([rk, label]) => (
                          <button key={rk} className={`fc-chip ${connRouteFilter === rk ? "active" : ""}`} onClick={() => setConnRouteFilter(rk)}>
                            {connRouteFilter === rk && <IconCheck size={13} stroke={2.4} />}
                            <span>{label}</span>
                          </button>
                        ))}
                        <button className="fc-btn tonal sm" onClick={() => void refreshConnections()}>
                          <IconRefresh size={14} stroke={1.9} />
                        </button>
                      </div>

                      <div className="dv-topo-switcher" role="tablist" aria-label={t("logs.tabConnections")}>
                        {[
                          ["topo", t("conn.viewTopo")],
                          ["cards", t("conn.viewCards")],
                          ["list", t("conn.viewList")],
                        ].map(([id, label]) => (
                          <button
                            key={id}
                            type="button"
                            role="tab"
                            aria-selected={connViewMode === id}
                            className={`dv-topo-switch-btn ${connViewMode === id ? "active" : ""}`}
                            onClick={() => setConnViewMode(id)}
                          >
                            {label}
                          </button>
                        ))}
                      </div>

                      {(() => {
                        const h2 = connSnap.hop2Bytes || 0;
                        const h1 = connSnap.hop1Bytes || 0;
                        const dr = connSnap.directBytes || 0;
                        const sum = h2 + h1 + dr;
                        const pct = (n) => (sum > 0 ? Math.round((n / sum) * 100) : 0);
                        return (
                          <div className="fc-card tonal" style={{ padding: "12px 16px", marginBottom: 12, gap: 8 }}>
                            <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", fontSize: 12, color: "var(--m3-on-surface-variant)", flexWrap: "wrap", gap: 8 }}>
                              <span style={{ fontWeight: 700 }}>{t("conn.channelSplit")}</span>
                              <div style={{ display: "flex", gap: 12, flexWrap: "wrap" }} className="mono">
                                <span><span className="dv-route-badge hop2">{t("conn.hop2")}</span> {fmtBytes(h2)} ({pct(h2)}%)</span>
                                <span><span className="dv-route-badge hop1">{t("conn.hop1")}</span> {fmtBytes(h1)} ({pct(h1)}%)</span>
                                <span><span className="dv-route-badge direct">{t("conn.direct")}</span> {fmtBytes(dr)} ({pct(dr)}%)</span>
                              </div>
                            </div>
                            <div style={{ display: "flex", height: 6, borderRadius: 999, overflow: "hidden", background: "var(--m3-surface-container-highest)" }}>
                              {sum > 0 && (
                                <>
                                  <div style={{ width: `${(h2 / sum) * 100}%`, background: "var(--m3-ok)" }} />
                                  <div style={{ width: `${(h1 / sum) * 100}%`, background: "var(--m3-primary)" }} />
                                  <div style={{ width: `${(dr / sum) * 100}%`, background: "var(--m3-outline)" }} />
                                </>
                              )}
                            </div>
                          </div>
                        );
                      })()}

                      {customRules.length > 0 && (
                        <div className="fc-card tonal" style={{ padding: "12px 16px", marginBottom: 14, gap: 8 }}>
                          <div style={{ fontSize: 12, fontWeight: 700, color: "var(--m3-on-surface-variant)" }}>
                            {t("conn.customRulesTitle")} ({customRules.length})
                          </div>
                          <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
                            {customRules.map((rule) => (
                              <span key={rule} className="dv-rule-chip mono">
                                <span>{rule}</span>
                                <button type="button" onClick={() => void doRemoveRule(rule)} title="移除">×</button>
                              </span>
                            ))}
                          </div>
                        </div>
                      )}

                      {connViewMode === "list" ? (
                        <div className="fc-log-list">
                          {list.length === 0 ? (
                            <div style={{ padding: 28, textAlign: "center", fontSize: 13, color: "var(--m3-on-surface-variant)" }}>
                              {t("conn.empty")}
                            </div>
                          ) : (
                            list.map((c) => (
                              <div key={c.id} className="dv-conn-row">
                                <div className="dv-conn-main">
                                  <div className="dv-conn-host mono">
                                    <span>{c.host}{c.dstPort ? `:${c.dstPort}` : ""}</span>
                                    <span className={`dv-route-badge ${c.routeKind}`}>{routeLabel(c.routeKind)}</span>
                                  </div>
                                  <div className="dv-conn-meta">
                                    {c.process && <span className="mono">{c.process}</span>}
                                    {c.rule && <span>· {c.rule}</span>}
                                    <span className="mono">· ↓ {fmtBytes(c.download)} ↑ {fmtBytes(c.upload)}</span>
                                  </div>
                                </div>
                                {c.routeKind !== "direct" && (
                                  <div className="dv-conn-actions">
                                    {c.process && (
                                      <button className="fc-btn tonal sm" disabled={busy} onClick={() => void doBypass("process", c.process)}>
                                        {t("conn.bypassProcess")}
                                      </button>
                                    )}
                                    {c.host && !/^\d+\.\d+\.\d+\.\d+$/.test(c.host) && (
                                      <button className="fc-btn tonal sm" disabled={busy} onClick={() => void doBypass("domain", c.host)}>
                                        {t("conn.bypassDomain")}
                                      </button>
                                    )}
                                  </div>
                                )}
                              </div>
                            ))
                          )}
                        </div>
                      ) : (
                        <ProcessHopTopology
                          mode={connViewMode}
                          connections={list}
                          overview={overview}
                          pinnedDisplay={pinnedDisplay}
                          resolvedTheme={resolvedTheme}
                          fmtBytes={fmtBytes}
                          busy={busy}
                          onBypassProcess={(proc) => void doBypass("process", proc)}
                          onInspectProcess={(proc) => {
                            setConnSearch(proc);
                            setConnRouteFilter("all");
                            setConnViewMode("list");
                          }}
                          t={t}
                        />
                      )}
                    </>
                  );
                })()}

                {/* SUBTAB 3: DOMAIN ROUTE TRACE & AI/LEAK AUDIT */}
                {logsSubTab === "diagnostics" && (
                  <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
                    {/* Card A: Domain Route Trace */}
                    <div className="fc-card" style={{ padding: "18px 20px", gap: 14 }}>
                      <div>
                        <div style={{ fontSize: 15, fontWeight: 700 }}>{t("diag.traceTitle")}</div>
                        <div style={{ fontSize: 12.5, color: "var(--m3-on-surface-variant)", marginTop: 3 }}>{t("diag.traceSub")}</div>
                      </div>
                      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                        <input
                          className="m3-input mono"
                          style={{ flex: "1 1 260px" }}
                          value={traceDomain}
                          onChange={(e) => setTraceDomain(e.target.value)}
                          onKeyDown={(e) => { if (e.key === "Enter") void handleTraceDomain(); }}
                          placeholder={t("diag.tracePlaceholder")}
                        />
                        <button className="fc-btn filled sm" disabled={traceLoading} onClick={() => void handleTraceDomain()}>
                          {traceLoading ? t("diag.tracing") : t("diag.traceBtn")}
                        </button>
                      </div>
                      <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                        {["claude.ai", "chatgpt.com", "developer.huawei.com", "github.com", "ip.net.coffee"].map((preset) => (
                          <button key={preset} className="fc-chip" onClick={() => void handleTraceDomain(preset)}>
                            {preset}
                          </button>
                        ))}
                      </div>

                      {traceLoading && !traceResult && (
                        <div className="dv-skeleton-stack" aria-busy="true">
                          <div className="dv-skeleton-bar" style={{ width: "62%" }} />
                          <div className="dv-skeleton-bar" style={{ width: "88%", height: 34 }} />
                        </div>
                      )}

                      {traceResult && (
                        <div className="dv-trace-result">
                          <div className="dv-trace-summary">
                            <span className="mono" style={{ fontWeight: 700 }}>{traceResult.domain}</span>
                            <span className={`dv-route-badge ${traceResult.routeKind}`}>{traceResult.targetGroup}</span>
                            <span className="mono" style={{ fontSize: 12, color: "var(--m3-on-surface-variant)" }}>{traceResult.totalMs} ms</span>
                            {traceResult.exitIp && (
                              <span className={`dv-route-badge ${traceResult.pinnedMatch === false ? "reject" : "hop2"} mono`}>
                                IP: {traceResult.exitIp}{traceResult.pinnedMatch === true ? " ✓" : traceResult.pinnedMatch === false ? " ≠" : ""}
                              </span>
                            )}
                          </div>
                          <div className="dv-hop-chain">
                            {(traceResult.hops || []).map((hop, idx) => (
                              <div key={`${hop.stage}-${idx}`} className={`dv-hop-step ${hop.status}`}>
                                <div className="dv-hop-head">
                                  <span className="dv-hop-label">{hop.label}</span>
                                  {hop.latencyMs != null && <span className="mono dv-hop-ms">{hop.latencyMs} ms</span>}
                                </div>
                                <div className="dv-hop-detail mono">{hop.detail}</div>
                              </div>
                            ))}
                          </div>
                        </div>
                      )}
                    </div>

                    {/* Card B: Built-in AI Reachability & Leak Audit */}
                    <div className="fc-card" style={{ padding: "18px 20px", gap: 14 }}>
                      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
                        <div>
                          <div style={{ fontSize: 15, fontWeight: 700 }}>{t("diag.auditTitle")}</div>
                          <div style={{ fontSize: 12.5, color: "var(--m3-on-surface-variant)", marginTop: 3 }}>{t("diag.auditSub")}</div>
                        </div>
                        <button className="fc-btn filled sm" disabled={auditLoading} onClick={() => void handleRunAudit()}>
                          {auditLoading ? t("diag.auditing") : t("diag.auditBtn")}
                        </button>
                      </div>

                      {auditLoading && !auditReport && (
                        <div className="dv-skeleton-stack" aria-busy="true">
                          <div className="dv-skeleton-bar" style={{ width: "54%" }} />
                          <div className="dv-skeleton-bar" style={{ width: "100%", height: 48 }} />
                          <div className="dv-skeleton-bar" style={{ width: "82%" }} />
                        </div>
                      )}

                      {auditReport && (
                        <>
                          <div className="dv-audit-banner">
                            <div className={`dv-audit-score ${auditReport.verdict}`}>
                              <span className="mono">{auditReport.score}</span>
                              <small>{t("diag.score")}</small>
                            </div>
                            <div className="dv-target-grid">
                              {(auditReport.targets || []).map((tg) => {
                                const st = tg.status || (tg.ok ? "ok" : "err");
                                return (
                                  <div key={tg.id} className={`dv-target-card ${st === "ok" ? "ok" : "err"}`}>
                                    <div className="dv-target-name" style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 6 }}>
                                      <span>{tg.name}</span>
                                      {st === "restricted" && <span className="dv-route-badge hop1" style={{ fontSize: 10 }}>{t("diag.targetRestricted")}</span>}
                                    </div>
                                    <div className="dv-target-detail mono">{tg.detail}</div>
                                  </div>
                                );
                              })}
                            </div>
                          </div>

                          {auditReport.ipPurity && (() => {
                            const p = auditReport.ipPurity;
                            const riskLabel = p.risk === "low" ? t("diag.purityRiskLow") : p.risk === "medium" ? t("diag.purityRiskMed") : p.risk === "high" ? t("diag.purityRiskHigh") : t("diag.purityRiskUnknown");
                            const verdictLabel = p.verdict === "multi_verified" ? t("diag.purityVerdictMulti") : p.verdict === "dual_verified" ? t("diag.purityVerdictDual") : p.verdict === "conflict" ? t("diag.purityVerdictConflict") : p.verdict === "unavailable" ? t("diag.purityVerdictUnavailable") : t("diag.purityVerdictSingle");
                            return (
                              <div className="fc-card tonal" style={{ padding: "14px 16px", gap: 10 }}>
                                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", flexWrap: "wrap", gap: 8 }}>
                                  <div style={{ display: "flex", alignItems: "center", gap: 10, flexWrap: "wrap" }}>
                                    <span style={{ fontSize: 13.5, fontWeight: 700 }}>{t("diag.purityTitle")}</span>
                                    {p.ip && <span className="mono" style={{ fontSize: 12.5, fontWeight: 700 }}>{p.ip}</span>}
                                    <span className={`dv-route-badge ${p.risk === "low" ? "hop2" : p.risk === "medium" ? "hop1" : "reject"}`}>
                                      {riskLabel} · {p.score} {t("diag.purityScore")}
                                    </span>
                                    <span className="dv-route-badge direct">
                                      {verdictLabel} ({t("diag.puritySources", { n: (p.sources || []).length, total: p.sourcesChecked || 4 })})
                                    </span>
                                  </div>
                                  <span className="mono" style={{ fontSize: 12, color: "var(--m3-on-surface-variant)" }}>
                                    {[p.country, p.city, p.asn, p.org, p.kind].filter(Boolean).join(" · ")}
                                  </span>
                                </div>
                                {(p.flags || []).length > 0 && (
                                  <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                                    {p.flags.map((fl) => (
                                      <span key={fl} className="dv-rule-chip mono">{fl}</span>
                                    ))}
                                  </div>
                                )}
                                {(p.sources || []).length > 0 && (
                                  <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))", gap: 8 }}>
                                    {p.sources.map((src) => (
                                      <div key={src.source} style={{ padding: "8px 10px", borderRadius: 10, background: "var(--m3-surface-container)", fontSize: 11.5 }}>
                                        <div style={{ fontWeight: 700 }}>{src.source}</div>
                                        <div className="mono" style={{ color: "var(--m3-on-surface-variant)", marginTop: 2 }}>
                                          {[src.ip, src.asn || src.country, src.kind].filter(Boolean).join(" · ")}
                                        </div>
                                      </div>
                                    ))}
                                  </div>
                                )}
                              </div>
                            );
                          })()}

                          <div className="fc-list-group">
                            {(auditReport.checks || []).map((ck) => (
                              <div key={ck.id} className="fc-list-tile">
                                <div>
                                  <div className="fc-tile-title" style={{ display: "flex", alignItems: "center", gap: 8 }}>
                                    <span className={`fc-dot ${ck.status}`} />
                                    <span>{ck.title}</span>
                                  </div>
                                  <div className="fc-tile-sub">{ck.detail}</div>
                                </div>
                                <span className={`dv-route-badge ${ck.status === "ok" ? "hop2" : ck.status === "warn" ? "hop1" : "reject"} mono`}>
                                  {ck.value}
                                </span>
                              </div>
                            ))}
                          </div>
                        </>
                      )}
                    </div>

                    {/* Card C: On-Demand 4 MiB Bandwidth Light Test */}
                    <div className="fc-card" style={{ padding: "18px 20px", gap: 12 }}>
                      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 12, flexWrap: "wrap" }}>
                        <div>
                          <div style={{ fontSize: 15, fontWeight: 700 }}>{t("diag.speedTitle")}</div>
                          <div style={{ fontSize: 12.5, color: "var(--m3-on-surface-variant)", marginTop: 3 }}>{t("diag.speedSub")}</div>
                        </div>
                        <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                          <button className="fc-btn tonal sm" disabled={speedTesting} onClick={() => void handleBandwidthTest("daily")}>
                            {speedTesting ? t("diag.speedTesting") : t("diag.speedDaily")}
                          </button>
                          <button className="fc-btn filled sm" disabled={speedTesting} onClick={() => void handleBandwidthTest("cage")}>
                            {speedTesting ? t("diag.speedTesting") : t("diag.speedCage")}
                          </button>
                        </div>
                      </div>
                      {speedResult && (
                        <div className="fc-list-tile">
                          <div>
                            <div className="fc-tile-title">
                              {speedResult.channel === "cage" ? t("conn.hop2") : t("conn.hop1")}
                            </div>
                            <div className="fc-tile-sub mono">{fmtBytes(speedResult.bytesDownloaded)} · {speedResult.durationMs} ms</div>
                          </div>
                          <span className="dv-route-badge hop2 mono" style={{ fontSize: 13 }}>
                            {Number(speedResult.mbps).toFixed(2)} Mbps
                          </span>
                        </div>
                      )}
                    </div>
                  </div>
                )}

                {/* SUBTAB 4: FAILOVER SELF-HEALING TIMELINE */}
                {logsSubTab === "failover" && (
                  <>
                    <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: 14, flexWrap: "wrap", gap: 8 }}>
                      <div style={{ fontSize: 13, color: "var(--m3-on-surface-variant)" }}>{t("failover.sub")}</div>
                      <div style={{ display: "flex", gap: 8 }}>
                        <button className="fc-btn tonal sm" onClick={() => void refreshFailoverEvents()}>
                          <IconRefresh size={14} stroke={1.9} />
                        </button>
                        <button
                          className="fc-btn tonal sm"
                          disabled={failoverEvents.length === 0}
                          onClick={async () => {
                            if (native) {
                              const res = await invoke("clear_failover_events");
                              setFailoverEvents(res || []);
                            } else {
                              setFailoverEvents([]);
                            }
                          }}
                        >
                          {t("logs.clear")}
                        </button>
                      </div>
                    </div>

                    <div className="fc-log-list">
                      {failoverEvents.length === 0 ? (
                        <div style={{ padding: 28, textAlign: "center", fontSize: 13, color: "var(--m3-on-surface-variant)" }}>
                          {t("failover.empty")}
                        </div>
                      ) : (
                        failoverEvents.map((ev) => (
                          <div key={ev.id} className="fc-log-row">
                            <span className={`fc-dot ${ev.ok ? "ok" : "warn"}`} />
                            <span className="fc-log-time mono">{fmtDateTime(ev.timestamp)}</span>
                            <span className={`dv-route-badge ${ev.ok ? "hop2" : "hop1"}`}>{ev.kind}</span>
                            {(ev.fromNode || ev.toNode) && (
                              <span className="mono" style={{ fontSize: 12, color: "var(--m3-primary)" }}>
                                {ev.fromNode ? `${ev.fromNode} → ` : ""}{ev.toNode || ""}
                              </span>
                            )}
                            <span className="fc-log-msg">{ev.summary}</span>
                            {ev.durationMs != null && <span className="mono" style={{ fontSize: 11.5, color: "var(--m3-on-surface-variant)" }}>{ev.durationMs} ms</span>}
                          </div>
                        ))
                      )}
                    </div>
                  </>
                )}
                    </div>
                  </div>
                </div>
              </>
            );
          })()}

          {/* ==================== PAGE 5: SETTINGS (REORGANIZED 3-TAB LAYOUT) ==================== */}
          {page === "settings" && (() => {
            const changeLangMode = (next) => {
              setLangMode(next);
              localStorage.setItem(LANG_KEY, next);
              if (native) {
                void runAction(
                  () => invoke("update_settings", { patch: { uiLanguage: next } }),
                  next === "en" ? "Language switched to English" : next === "zh" ? "界面语言已切换为简体中文" : "已设为跟随系统语言"
                );
              }
            };
            const settingsCategories = [
              { id: "general", label: t("settings.catGeneral"), sub: t("settings.catGeneralSub"), icon: IconSun },
              {
                id: "network",
                label: t("settings.catNetwork"),
                sub: t("settings.catNetworkSub", { port: overview.store.dailyPort || 7897, sec: overview.store.probeIntervalSecs || 15 }),
                icon: IconAdjustmentsHorizontal,
              },
              { id: "system", label: t("settings.catSystem"), sub: t("settings.catSystemSub"), icon: IconCpu },
              ...(overview.platform !== "android"
                ? [{ id: "sync", label: t("settings.catSync"), sub: t("settings.catSyncSub"), icon: IconTerminal2 }]
                : []),
              {
                id: "updates",
                label: t("settings.catUpdates"),
                sub: otaHasUpdate
                  ? t("settings.catUpdatesNew", { v: otaVer })
                  : t("settings.catUpdatesSub", { v: overview.appVersion || "4.31.0" }),
                icon: IconRefresh,
                badge: otaHasUpdate,
              },
            ];
            return (
              <>
                <div className="fc-page-head">
                  <h1 className="fc-page-title">{t("settings.title")}</h1>
                </div>

                <div className="dv-settings-ld">
                  <nav className="dv-settings-nav" role="tablist" aria-label={t("settings.title")}>
                    {settingsCategories.map((cat) => {
                      const CatIcon = cat.icon;
                      const active = settingsTab === cat.id;
                      return (
                        <button
                          key={cat.id}
                          type="button"
                          role="tab"
                          aria-selected={active}
                          className={`dv-settings-nav-item ${active ? "active" : ""}`}
                          onClick={() => setSettingsTab(cat.id)}
                        >
                          <span className="dv-settings-nav-icon">
                            <CatIcon size={17} stroke={1.9} />
                          </span>
                          <span className="dv-settings-nav-text">
                            <span className="dv-settings-nav-title">
                              {cat.label}
                              {cat.badge && <span className="fc-dot ok" style={{ width: 6, height: 6 }} />}
                            </span>
                            <span className="dv-settings-nav-sub">{cat.sub}</span>
                          </span>
                        </button>
                      );
                    })}
                  </nav>

                  <div className="dv-settings-detail">
                    <div key={settingsTab} className="dv-sub-enter">
                {/* TAB 1: GENERAL (Appearance, Language & Startup) */}
                {settingsTab === "general" && (
                  <>
                    <div className="fc-section-label">{t("settings.appearance")}</div>
                    <div className="fc-list-group" style={{ marginBottom: 18 }}>
                      <div className="fc-list-tile" style={{ flexWrap: "wrap", gap: 12 }}>
                        <div>
                          <div className="fc-tile-title">{t("settings.language")}</div>
                          <div className="fc-tile-sub">{t("settings.languageSub")}</div>
                        </div>
                        <div className="fc-settings-seg">
                          {[
                            ["auto", t("settings.langAuto")],
                            ["zh", "简体中文"],
                            ["en", "English"],
                          ].map(([id, label]) => (
                            <button key={id} className={langMode === id ? "active" : ""} onClick={() => changeLangMode(id)}>
                              {label}
                            </button>
                          ))}
                        </div>
                      </div>

                      <div className="fc-list-tile" style={{ flexWrap: "wrap", gap: 12 }}>
                        <div>
                          <div className="fc-tile-title">{t("settings.themeMode")}</div>
                        </div>
                        <div className="fc-settings-seg">
                          {[
                            ["auto", t("settings.themeAuto"), IconDeviceDesktop],
                            ["light", t("settings.themeLight"), IconSun],
                            ["dark", t("settings.themeDark"), IconMoon],
                          ].map(([id, label, Icon]) => (
                            <button key={id} className={themeMode === id ? "active" : ""} onClick={() => changeThemeMode(id)}>
                              <Icon size={14} stroke={2} />
                              <span>{label}</span>
                            </button>
                          ))}
                        </div>
                      </div>

                      <div className="fc-list-tile" style={{ flexWrap: "wrap", gap: 12 }}>
                        <div>
                          <div className="fc-tile-title">{t("settings.accent")}</div>
                          <div className="fc-tile-sub">{t("settings.accentSub")}</div>
                        </div>
                        <div className="fc-swatches">
                          {SEED_OPTIONS.map((item) => {
                            const active = seed === item.id;
                            return (
                              <button
                                key={item.id}
                                className={`fc-swatch ${active ? "active" : ""}`}
                                style={{ backgroundColor: item.color, width: 32, height: 32 }}
                                title={item.label}
                                onClick={() => changeSeed(item.id)}
                              >
                                {active && <IconCheck size={15} stroke={2.4} />}
                              </button>
                            );
                          })}
                        </div>
                      </div>
                    </div>

                    {!isAndroid && (
                      <>
                        <div className="fc-section-label">{t("settings.startup")}</div>
                        <div className="fc-list-group" style={{ marginBottom: 24 }}>
                          <div className="fc-list-tile">
                            <div>
                              <div className="fc-tile-title">{t("settings.launchAtLogin")}</div>
                              <div className="fc-tile-sub">{t("settings.launchAtLoginSub")}</div>
                            </div>
                            <button
                              className={`fc-switch ${overview.launchAtLogin ? "on" : ""}`}
                              disabled={busy}
                              onClick={() => {
                                const next = !overview.launchAtLogin;
                                if (!native) {
                                  setOverview((p) => ({ ...p, launchAtLogin: next }));
                                  return;
                                }
                                void runAction(() => invoke("set_launch_at_login", { enabled: next }), t("settings.launchAtLogin"));
                              }}
                            >
                              <span className="fc-switch-thumb">{overview.launchAtLogin ? "✓" : ""}</span>
                            </button>
                          </div>

                          {overview.platform === "windows" && (
                            <div className="fc-list-tile">
                              <div>
                                <div className="fc-tile-title">{t("settings.elevatedTask")}</div>
                                <div className="fc-tile-sub">{t("settings.elevatedTaskSub")}</div>
                              </div>
                              <button
                                className={`fc-switch ${overview.elevatedServiceTask ? "on" : ""}`}
                                disabled={busy}
                                onClick={() => {
                                  const next = !overview.elevatedServiceTask;
                                  if (!native) {
                                    setOverview((p) => ({ ...p, elevatedServiceTask: next }));
                                    return;
                                  }
                                  void runAction(() => invoke("set_elevated_service_task", { enabled: next }), t("settings.elevatedTask"));
                                }}
                              >
                                <span className="fc-switch-thumb">{overview.elevatedServiceTask ? "✓" : ""}</span>
                              </button>
                            </div>
                          )}

                          <div className="fc-list-tile">
                            <div>
                              <div className="fc-tile-title">{t("settings.autoStartCore")}</div>
                              <div className="fc-tile-sub">{t("settings.autoStartCoreSub")}</div>
                            </div>
                            <button
                              className={`fc-switch ${overview.store.autoStartCore ? "on" : ""}`}
                              disabled={busy}
                              onClick={() => {
                                const next = !overview.store.autoStartCore;
                                if (!native) {
                                  setOverview((p) => ({ ...p, store: { ...p.store, autoStartCore: next } }));
                                  return;
                                }
                                void runAction(() => invoke("update_settings", { patch: { autoStartCore: next } }), t("settings.autoStartCore"));
                              }}
                            >
                              <span className="fc-switch-thumb">{overview.store.autoStartCore ? "✓" : ""}</span>
                            </button>
                          </div>

                          <div className="fc-list-tile">
                            <div>
                              <div className="fc-tile-title">{t("settings.startMinimized")}</div>
                              <div className="fc-tile-sub">{t("settings.startMinimizedSub")}</div>
                            </div>
                            <button
                              className={`fc-switch ${overview.store.startMinimized ? "on" : ""}`}
                              disabled={busy}
                              onClick={() => {
                                const next = !overview.store.startMinimized;
                                if (!native) {
                                  setOverview((p) => ({ ...p, store: { ...p.store, startMinimized: next } }));
                                  return;
                                }
                                void runAction(() => invoke("update_settings", { patch: { startMinimized: next } }), t("settings.startMinimized"));
                              }}
                            >
                              <span className="fc-switch-thumb">{overview.store.startMinimized ? "✓" : ""}</span>
                            </button>
                          </div>

                          <div className="fc-list-tile">
                            <div>
                              <div className="fc-tile-title">{t("settings.lightweightMode")}</div>
                              <div className="fc-tile-sub">{t("settings.lightweightModeSub")}</div>
                            </div>
                            <button
                              className={`fc-switch ${overview.store.lightweightMode ? "on" : ""}`}
                              disabled={busy}
                              onClick={() => {
                                const next = !overview.store.lightweightMode;
                                if (!native) {
                                  setOverview((p) => ({ ...p, store: { ...p.store, lightweightMode: next } }));
                                  return;
                                }
                                void runAction(() => invoke("update_settings", { patch: { lightweightMode: next } }), t("settings.lightweightMode"));
                              }}
                            >
                              <span className="fc-switch-thumb">{overview.store.lightweightMode ? "✓" : ""}</span>
                            </button>
                          </div>

                          <div className="fc-list-tile">
                            <div>
                              <div className="fc-tile-title">{t("settings.showWidget")}</div>
                              <div className="fc-tile-sub">{t("settings.showWidgetSub")}</div>
                            </div>
                            <button
                              className={`fc-switch ${overview.store.showWidgetOnStart ? "on" : ""}`}
                              disabled={busy}
                              onClick={() => {
                                const next = !overview.store.showWidgetOnStart;
                                if (!native) {
                                  setOverview((p) => ({ ...p, store: { ...p.store, showWidgetOnStart: next } }));
                                  return;
                                }
                                void runAction(() => invoke("update_settings", { patch: { showWidgetOnStart: next } }), t("settings.showWidget"));
                              }}
                            >
                              <span className="fc-switch-thumb">{overview.store.showWidgetOnStart ? "✓" : ""}</span>
                            </button>
                          </div>
                        </div>
                      </>
                    )}
                    {isAndroid && (
                      <div className="fc-list-group" style={{ marginBottom: 24 }}>
                        <div className="fc-list-tile">
                          <div>
                            <div className="fc-tile-title">{t("settings.powerMode")}</div>
                            <div className="fc-tile-sub">{t("settings.powerModeSub")}</div>
                          </div>
                          <select
                            className="m3-select"
                            style={{ width: 170, padding: "6px 10px" }}
                            value={overview.store.androidPowerMode || "standard"}
                            onChange={(e) => native && runAction(() => invoke("update_settings", { patch: { androidPowerMode: e.target.value } }), t("settings.powerMode"))}
                          >
                            <option value="standard">{t("settings.powerStandard")}</option>
                            <option value="saver">{t("settings.powerSaver")}</option>
                          </select>
                        </div>
                      </div>
                    )}
                  </>
                )}

                {/* TAB 2: NETWORK & FAILOVER */}
                {settingsTab === "network" && (
                  <>
                    {overview.store.tunEnabled && overview.core.running && overview.tunCheck && !overview.tunCheck.effective && (
                      <div className="dv-tun-alert" style={{ marginBottom: 16 }}>
                        <span className="fc-dot err" />
                        <div>
                          <div style={{ fontWeight: 700, fontSize: 13 }}>{t("settings.tunWarnTitle")}</div>
                          <div style={{ fontSize: 12, opacity: 0.88 }}>{overview.tunCheck.detail}</div>
                        </div>
                      </div>
                    )}
                    <div className="fc-section-label">{t("settings.network")}</div>
                    <div className="fc-list-group" style={{ marginBottom: 24 }}>
                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">{t("settings.dailyPort")}</div>
                          <div className="fc-tile-sub">{t("settings.dailyPortSub", { port: overview.store.cagePort })}</div>
                        </div>
                        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                          <input
                            className="m3-input mono"
                            type="number"
                            min="1024"
                            max="65535"
                            style={{ width: 92, padding: "6px 10px" }}
                            value={dailyPortInput}
                            onChange={(e) => setDailyPortInput(e.target.value)}
                          />
                          <button
                            className="fc-btn tonal sm"
                            disabled={busy}
                            onClick={() => {
                              const port = Number(dailyPortInput);
                              if (!Number.isInteger(port) || port < 1024 || port > 65535) {
                                showToast("1024–65535");
                                return;
                              }
                              if (native) void runAction(() => invoke("update_settings", { patch: { dailyPort: port } }), `${port}`);
                            }}
                          >
                            {t("common.save")}
                          </button>
                        </div>
                      </div>

                      <div className="fc-list-tile" style={{ flexWrap: "wrap", gap: 12 }}>
                        <div>
                          <div className="fc-tile-title">{t("settings.probeInterval")}</div>
                          <div className="fc-tile-sub">{t("settings.probeIntervalSub")}</div>
                        </div>
                        <div className="fc-settings-seg">
                          {[10, 15, 30, 60].map((n) => (
                            <button
                              key={n}
                              type="button"
                              className={Number(overview.store.probeIntervalSecs) === n ? "active" : ""}
                              disabled={busy}
                              onClick={() => native && runAction(() => invoke("update_settings", { patch: { probeIntervalSecs: n } }), t("settings.probeInterval"))}
                            >
                              {t("settings.secUnit", { n })}
                            </button>
                          ))}
                        </div>
                      </div>

                      <div className="fc-list-tile" style={{ flexWrap: "wrap", gap: 12 }}>
                        <div>
                          <div className="fc-tile-title">{t("settings.recoveryThreshold")}</div>
                          <div className="fc-tile-sub">{t("settings.recoveryThresholdSub")}</div>
                        </div>
                        <div className="fc-settings-seg">
                          {[1, 2, 3].map((n) => (
                            <button
                              key={n}
                              type="button"
                              className={Number(overview.store.recoveryThreshold) === n ? "active" : ""}
                              disabled={busy}
                              onClick={() => native && runAction(() => invoke("update_settings", { patch: { recoveryThreshold: n } }), t("settings.recoveryThreshold"))}
                            >
                              {t("settings.hitsUnit", { n })}
                            </button>
                          ))}
                        </div>
                      </div>

                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">{t("settings.autoRefresh")}</div>
                          <div className="fc-tile-sub">{t("settings.autoRefreshSub")}</div>
                        </div>
                        <button
                          className={`fc-switch ${overview.store.autoRefreshOnFail ? "on" : ""}`}
                          disabled={busy}
                          onClick={() => {
                            const next = !overview.store.autoRefreshOnFail;
                            if (!native) {
                              setOverview((p) => ({ ...p, store: { ...p.store, autoRefreshOnFail: next } }));
                              return;
                            }
                            void runAction(() => invoke("update_settings", { patch: { autoRefreshOnFail: next } }), t("settings.autoRefresh"));
                          }}
                        >
                          <span className="fc-switch-thumb">{overview.store.autoRefreshOnFail ? "✓" : ""}</span>
                        </button>
                      </div>
                    </div>
                  </>
                )}

                {/* PANE 3: RULES & SYSTEM */}
                {settingsTab === "system" && (
                  <>
                    <div className="fc-section-label">{t("settings.toolsSection")}</div>
                    <div className="fc-tools-grid three-col">
                      <button className="fc-tool-card" onClick={() => setActiveSheet("rules")}>
                        <div className="fc-tile-left">
                          <div className="fc-tile-icon"><IconWorld size={19} stroke={1.8} /></div>
                          <div style={{ minWidth: 0 }}>
                            <div className="fc-tile-title" style={{ fontSize: 14 }}>{t("settings.toolRules")}</div>
                            <div className="fc-tile-sub">{overview.core.geodataReady ? t("settings.toolRulesOk") : t("settings.toolRulesMissing")}</div>
                          </div>
                        </div>
                        <IconChevronRight size={16} style={{ color: "var(--m3-outline)", flexShrink: 0 }} />
                      </button>

                      <button className="fc-tool-card" onClick={() => setActiveSheet("core")}>
                        <div className="fc-tile-left">
                          <div className="fc-tile-icon"><IconCpu size={19} stroke={1.8} /></div>
                          <div style={{ minWidth: 0 }}>
                            <div className="fc-tile-title" style={{ fontSize: 14 }}>{t("settings.toolCore")}</div>
                            <div className="fc-tile-sub">{overview.core.running ? t("dash.running") : t("gate.stopped")}</div>
                          </div>
                        </div>
                        <IconChevronRight size={16} style={{ color: "var(--m3-outline)", flexShrink: 0 }} />
                      </button>

                      <button className="fc-tool-card" onClick={() => setActiveSheet("firewall")}>
                        <div className="fc-tile-left">
                          <div className="fc-tile-icon"><IconLock size={19} stroke={1.8} /></div>
                          <div style={{ minWidth: 0 }}>
                            <div className="fc-tile-title" style={{ fontSize: 14 }}>{t("settings.toolFirewall")}</div>
                            <div className="fc-tile-sub">{t("settings.toolFirewallSub", { count: fwCount })}</div>
                          </div>
                        </div>
                        <IconChevronRight size={16} style={{ color: "var(--m3-outline)", flexShrink: 0 }} />
                      </button>
                    </div>
                  </>
                )}

                {/* PANE 4: SYNC & DEVELOPER (Desktop only) */}
                {settingsTab === "sync" && overview.platform !== "android" && (
                  <>
                    <div className="fc-section-label">{t("settings.webdavTitle")}</div>
                    <div className="fc-card" style={{ marginBottom: 18, padding: "18px 22px", gap: 12 }}>
                      <div className="fc-tile-sub">{t("settings.webdavSub")}</div>
                      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 10 }}>
                        <input
                          className="m3-input"
                          placeholder={`${t("settings.webdavUrl")} (https://dav.example.com/dav)`}
                          value={webdavUrlInput}
                          onChange={(e) => setWebdavUrlInput(e.target.value)}
                        />
                        <input
                          className="m3-input"
                          placeholder={t("settings.webdavPath")}
                          value={webdavPathInput}
                          onChange={(e) => setWebdavPathInput(e.target.value)}
                        />
                        <input
                          className="m3-input"
                          placeholder={t("settings.webdavUser")}
                          value={webdavUserInput}
                          onChange={(e) => setWebdavUserInput(e.target.value)}
                        />
                        <input
                          className="m3-input"
                          type="password"
                          placeholder={overview.store.webdavHasPassword ? t("settings.webdavPassSaved") : t("settings.webdavPass")}
                          value={webdavPassInput}
                          onChange={(e) => setWebdavPassInput(e.target.value)}
                        />
                      </div>
                      <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                        <button
                          className="fc-btn tonal sm"
                          disabled={busy}
                          onClick={() => {
                            if (!native) return;
                            const patch = {
                              webdavUrl: webdavUrlInput.trim(),
                              webdavUsername: webdavUserInput.trim(),
                              webdavPath: webdavPathInput.trim() || "duovect-sync.dat",
                            };
                            if (webdavPassInput.length > 0) {
                              patch.webdavPassword = webdavPassInput;
                            }
                            void runAction(async () => {
                              const res = await invoke("update_settings", { patch });
                              setWebdavPassInput("");
                              return res;
                            }, t("common.save"));
                          }}
                        >
                          {t("common.save")}
                        </button>
                        <button
                          className="fc-btn filled sm"
                          disabled={busy}
                          onClick={async () => {
                            if (!native) return;
                            setBusy(true);
                            try {
                              const url = await invoke("webdav_push_sync");
                              showToast(`${t("settings.webdavPushOk")}: ${url}`);
                            } catch (err) {
                              showToast(String(err));
                            } finally {
                              setBusy(false);
                            }
                          }}
                        >
                          {t("settings.webdavPush")}
                        </button>
                        <button
                          className="fc-btn outlined sm"
                          disabled={busy}
                          onClick={() => native && runAction(() => invoke("webdav_pull_sync"), t("settings.webdavPullOk"))}
                        >
                          {t("settings.webdavPull")}
                        </button>
                      </div>
                    </div>

                    <div className="fc-section-label">{t("settings.catSync")}</div>
                    <div className="fc-list-group">
                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">{t("settings.devProxyTitle")}</div>
                          <div className="fc-tile-sub">{t("settings.devProxySub", { port: overview.store.dailyPort || 7897 })}</div>
                        </div>
                        <div style={{ display: "flex", gap: 6, flexShrink: 0 }}>
                          <button
                            className="fc-btn filled sm"
                            disabled={busy}
                            onClick={async () => {
                              if (!native) return;
                              setBusy(true);
                              try {
                                showToast(await invoke("sync_dev_tool_proxies", { enable: true }));
                              } catch (err) {
                                showToast(String(err));
                              } finally {
                                setBusy(false);
                              }
                            }}
                          >
                            {t("settings.devProxySync")}
                          </button>
                          <button
                            className="fc-btn outlined sm"
                            disabled={busy}
                            onClick={async () => {
                              if (!native) return;
                              setBusy(true);
                              try {
                                showToast(await invoke("sync_dev_tool_proxies", { enable: false }));
                              } catch (err) {
                                showToast(String(err));
                              } finally {
                                setBusy(false);
                              }
                            }}
                          >
                            {t("settings.devProxyClear")}
                          </button>
                        </div>
                      </div>

                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">{t("settings.agentApiTitle")}</div>
                          <div className="fc-tile-sub mono">{t("settings.agentApiSub", { port: (overview.store.controllerPort || 19097) + 1 })}</div>
                        </div>
                        <span className="pill ok" style={{ flexShrink: 0 }}>127.0.0.1</span>
                      </div>
                    </div>
                  </>
                )}

                {/* PANE 5: SOFTWARE UPDATES (OTA) */}
                {settingsTab === "updates" && (
                  <>
                    <div className="fc-section-label">{t("settings.otaSection")}</div>
                    <div className="fc-list-group" style={{ marginBottom: 18 }}>
                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">
                            {t("settings.currentVersion")} <span className="mono">v{overview.appVersion || "4.31.0"}</span>
                            {otaHasUpdate && (
                              <span className="fc-badge sm ok" style={{ marginLeft: 8 }}>{t("settings.newVersion", { v: otaVer })}</span>
                            )}
                          </div>
                          <div className="fc-tile-sub">
                            {otaReady
                              ? t("ota.readyBanner", { v: otaVer })
                              : effectiveOtaInfo
                                ? otaHasUpdate
                                  ? `v${otaVer}${effectiveOtaInfo.size ? ` (${(effectiveOtaInfo.size / 1024 / 1024).toFixed(1)} MB)` : ""} · SHA-256`
                                  : t("settings.upToDate", { v: effectiveOtaInfo.latestVersion })
                                : t("settings.otaDefaultSub")}
                          </div>
                        </div>
                        <div style={{ display: "flex", gap: 8, flexShrink: 0 }}>
                          <button
                            className="fc-btn outlined sm"
                            disabled={otaChecking || otaInstalling || otaDownloading}
                            onClick={async () => {
                              if (!native) { showToast("Preview mode"); return; }
                              setOtaChecking(true);
                              try {
                                const res = await invoke("check_update");
                                setOtaInfo(res);
                                showToast(res.hasUpdate ? t("settings.newVersion", { v: res.latestVersion }) : t("settings.upToDate", { v: res.currentVersion }));
                              } catch (err) {
                                showToast(String(err));
                              } finally {
                                setOtaChecking(false);
                              }
                            }}
                          >
                            {otaChecking ? t("settings.checking") : t("settings.checkUpdate")}
                          </button>
                          {otaHasUpdate && (otaReady || effectiveOtaInfo?.downloadUrl) && (
                            <button
                              className="fc-btn filled sm"
                              disabled={otaInstalling || otaDownloading}
                              onClick={() => void handleApplyOrInstallOta()}
                            >
                              {otaInstalling
                                ? t("settings.downloading")
                                : otaDownloading
                                  ? t("ota.pillDownloading", { v: otaVer })
                                  : otaReady
                                    ? t("ota.restartNow")
                                    : t("settings.downloadUpgrade")}
                            </button>
                          )}
                        </div>
                      </div>

                      {(otaDownloading || otaInstalling) && (
                        <div className="fc-list-tile" style={{ display: "block" }}>
                          {renderOtaProgressBar()}
                        </div>
                      )}

                      {otaHasUpdate && effectiveOtaInfo?.notes && (
                        <div className="fc-list-tile" style={{ alignItems: "flex-start" }}>
                          <div style={{ whiteSpace: "pre-wrap", fontSize: 12.5, color: "var(--m3-on-surface-variant)", lineHeight: 1.55 }}>
                            {effectiveOtaInfo.notes}
                          </div>
                        </div>
                      )}

                      <div className="fc-list-tile">
                        <div>
                          <div className="fc-tile-title">{t("settings.autoCheckOta")}</div>
                          <div className="fc-tile-sub">{t("settings.autoCheckOtaSub")}</div>
                        </div>
                        <button
                          className={`fc-switch ${overview.store.autoCheckUpdate !== false ? "on" : ""}`}
                          disabled={busy}
                          onClick={() => {
                            const next = overview.store.autoCheckUpdate === false;
                            if (!native) return;
                            void runAction(() => invoke("update_settings", { patch: { autoCheckUpdate: next } }), t("settings.autoCheckOta"));
                          }}
                        >
                          <span className="fc-switch-thumb">{overview.store.autoCheckUpdate !== false ? "✓" : ""}</span>
                        </button>
                      </div>

                      <details className="fc-advanced-details">
                        <summary>
                          <span>{t("settings.customManifest")}</span>
                          <IconChevronRight size={15} />
                        </summary>
                        <div style={{ marginTop: 10, display: "flex", gap: 8, flexWrap: "wrap" }}>
                          <input
                            className="m3-input mono"
                            style={{ flex: "1 1 260px", fontSize: 12, padding: "6px 10px" }}
                            placeholder="https://github.com/zhanshuoliang/DuoVect/releases/latest/download/latest.json"
                            value={otaUrlInput}
                            onChange={(e) => setOtaUrlInput(e.target.value)}
                          />
                          <button
                            className="fc-btn tonal sm"
                            disabled={busy}
                            onClick={() => native && runAction(() => invoke("update_settings", { patch: { updateManifestUrl: otaUrlInput.trim() } }), t("common.save"))}
                          >
                            {t("common.save")}
                          </button>
                        </div>
                        <div className="fc-tile-sub" style={{ marginTop: 6 }}>{t("settings.customManifestSub")}</div>
                      </details>
                    </div>
                  </>
                )}
                    </div>
                  </div>
                </div>
              </>
            );
          })()}
          </div>
        </main>

        {/* ==================== FLCLASH RIGHT SLIDE-OVER M3 SIDE SHEETS ==================== */}
        {activeSheet === "rules" && (
          <RulesSheet
            overview={overview}
            busy={busy}
            onDownloadGeodata={() => native && runAction(() => invoke("download_geodata"), "MRS 规则集已更新并生效")}
            onSaveRules={(rules) => native && runAction(() => invoke("update_settings", { patch: { customDailyRules: rules } }), "自定义规则已保存")}
            onClose={() => setActiveSheet(null)}
          />
        )}
        {activeSheet === "firewall" && (
          <FirewallSheet
            rules={firewallRules}
            busy={busy}
            onRefresh={() => setFirewallRevision((v) => v + 1)}
            onClearAll={() => changeFirewall("clear_all_firewall_locks", {}, "已清理 DuoVect 进程保护规则")}
            onClose={() => setActiveSheet(null)}
          />
        )}
        {activeSheet === "core" && (
          <CoreLogsSheet
            overview={overview}
            busy={busy}
            fmtTime={fmtTime}
            onStart={() => { setStartedAt(Math.floor(Date.now() / 1000)); native && runAction(() => invoke("start_core"), "内置 Mihomo 已启动"); }}
            onStop={() => native && runAction(() => invoke("stop_core"), "内置 Mihomo 已停止")}
            onDownloadCore={() => native && runAction(() => invoke("download_core"), "已下载官方开源 Mihomo 内核")}
            onPatchSettings={(patch) => native && runAction(() => invoke("update_settings", { patch }), "策略参数已更新")}
            onClose={() => setActiveSheet(null)}
          />
        )}
      </div>

      {/* Modals */}
      {addProfileMenu && (
        <AddProfileMenuDialog
          vergeAvailable={overview.vergeImportAvailable}
          onClose={() => setAddProfileMenu(false)}
          onPick={(kind) => {
            setAddProfileMenu(false);
            if (kind === "url-sub") setSubModal({ hop: "relay", initial: null, initialMode: "url" });
            else if (kind === "file-sub") setSubModal({ hop: "relay", initial: null, initialMode: "file" });
            else if (kind === "text-sub") setSubModal({ hop: "relay", initial: null, initialMode: "text" });
            else if (kind === "exit-node") setProxyModal({ hop: "exit", initial: null });
            else if (kind === "relay-node") setProxyModal({ hop: "relay", initial: null });
            else if (kind === "verge" && native) void runAction(() => invoke("import_from_clash_verge"), "已从 Clash Verge 导入配置");
          }}
        />
      )}
      {subModal && (
        <SubscriptionModal
          hop={subModal.hop}
          initial={subModal.initial}
          initialMode={subModal.initialMode || "url"}
          busy={busy}
          onClose={() => setSubModal(null)}
          onSubmit={(input) => native ? runAction(() => invoke("save_subscription", { input }), "订阅配置已加密保存并生效") : Promise.resolve()}
        />
      )}
      {proxyModal && (
        <CustomProxyModal
          hop={proxyModal.hop}
          initial={proxyModal.initial}
          busy={busy}
          onClose={() => setProxyModal(null)}
          onSubmit={(input) => native ? runAction(() => invoke("save_custom_proxy", { input }), "节点已加密保存并生效") : Promise.resolve()}
        />
      )}
      {appModal && (
        <CagedAppModal
          defaultKind={appModal.kind || "ai_custom"}
          initial={appModal.initial}
          busy={busy}
          onClose={() => setAppModal(null)}
          onSubmit={(entry) => native ? runAction(() => invoke("save_caged_app", { entry }), "受保护应用已保存") : Promise.resolve()}
        />
      )}

      {takeoverPrompt && (
        <div className="m3-backdrop" onMouseDown={(e) => { if (e.target === e.currentTarget && !busy) setTakeoverPrompt(null); }}>
          <div className="m3-dialog" style={{ width: "min(440px, 100%)" }}>
            <div className="m3-card-head">
              <div>
                <div className="m3-eyebrow">AI Cage 进程接管</div>
                <h2>检测到应用已在外部运行</h2>
              </div>
              <button type="button" className="m3-icon-btn" onClick={() => setTakeoverPrompt(null)} disabled={busy}>
                <IconX size={18} stroke={1.8} />
              </button>
            </div>
            <p className="m3-muted">{takeoverPrompt.message}</p>
            <p className="m3-muted" style={{ fontSize: 12 }}>请先确认已保存当前工作。DuoVect 将先尝试优雅关闭旧窗口，再通过 Fail-Closed 门卫重新启动。</p>
            <div className="m3-dialog-footer">
              <button type="button" className="m3-btn outlined" onClick={() => setTakeoverPrompt(null)} disabled={busy}>取消</button>
              <button
                type="button"
                className="m3-btn filled"
                disabled={busy}
                onClick={() => {
                  const { appId, url } = takeoverPrompt;
                  setTakeoverPrompt(null);
                  handleLaunchApp(appId, url, true);
                }}
              >
                关闭旧进程并安全重启
              </button>
            </div>
          </div>
        </div>
      )}

      {showOtaFloatCard && (
        <div className="dv-ota-float-card" role="status" aria-live="polite">
          <div className="dv-ota-card-head">
            <div className="dv-ota-card-title">
              <span className={`fc-dot ${otaReady ? "ok" : "warn"}`} />
              <span>{otaReady ? t("ota.cardReadyTitle", { v: otaVer }) : t("ota.cardAvailTitle", { v: otaVer })}</span>
            </div>
            <button
              type="button"
              className="m3-icon-btn"
              onClick={() => setDismissedOtaVersion(otaVer)}
              title={t("ota.later")}
            >
              <IconX size={15} stroke={2} />
            </button>
          </div>
          {effectiveOtaInfo?.notes && (
            <div className="dv-ota-card-notes">{effectiveOtaInfo.notes}</div>
          )}
          {renderOtaProgressBar()}
          {otaReady && overview.launchedCageAppIds?.length > 0 && (
            <div className="dv-ota-card-warn">{t("ota.cardAiWarn")}</div>
          )}
          <div className="dv-ota-card-actions">
            <button
              type="button"
              className="fc-btn filled sm"
              disabled={otaInstalling}
              onClick={() => void handleApplyOrInstallOta()}
            >
              {otaInstalling
                ? t("settings.downloading")
                : otaReady
                  ? t("ota.restartNow")
                  : t("ota.downloadNow")}
            </button>
            <button
              type="button"
              className="fc-btn outlined sm"
              onClick={() => {
                setPage("settings");
                setSettingsTab("updates");
                setDismissedOtaVersion(otaVer);
              }}
            >
              {t("ota.details")}
            </button>
            <button
              type="button"
              className="fc-btn tonal sm"
              onClick={() => setDismissedOtaVersion(otaVer)}
            >
              {t("ota.later")}
            </button>
          </div>
        </div>
      )}

      {toast && <div className="fc-snackbar">{toast}</div>}
    </div>
  );
}
