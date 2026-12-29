(() => {
  const I18N = {
    zh: {
      "nav.arch": "原理",
      "nav.compare": "对比",
      "nav.download": "下载",
      "nav.docs": "文档",
      "nav.faq": "FAQ",
      "hero.title": "把 AI 出口锁死在独享静态 ISP，绝不偷偷泄底。",
      "hero.lead": "DuoVect（原 HopWay）用高速第一跳中转池串联你的第二跳静态住宅出口，并内置 Rust Fail-Closed 门卫：一旦出口 IP 漂移或中转失联，立即切断连接并自动优选换线。",
      "hero.ctaDownload": "立即下载最新版",
      "hero.ctaReleases": "查看 Release",
      "hero.metaPlatforms": "支持 Windows · macOS · Android",
      "hero.metaLocal": "100% 本地运行 · 零账号",
      "sim.stateOpen": "出口已锁定放行",
      "sim.stateTripped": "已熔断拦截（0 放行）",
      "sim.stateRecovering": "自动换线复检中...",
      "sim.btnLock": "正常护航",
      "sim.btnTrip": "演练熔断",
      "sim.nodeLocal": "AI Cage / 本机",
      "sim.nodeHop1": "Hop 1 中转池",
      "sim.nodeHop2": "Hop 2 静态出口",
      "sim.nodeBlocked": "门卫已切断",
      "sim.logOpen": "[gatekeeper] Static exit verified — Claude / ChatGPT / Codex flowing via Hop 2.",
      "sim.logTripped": "[gatekeeper] TRIPPED: Exit IP drift detected — 0 bytes leaked, blocking AI traffic.",
      "sim.logRecover": "[failover] Switching Hop 1 → HK-BGP-02, verifying static exit (2/2 probes)...",
      "sim.targetOpen": "0 泄露 · WebRTC / IPv6 已封堵",
      "sim.targetTripped": "严格 Fail-Closed · 绝不回退直连",
      "arch.title": "专为 AI 与关键业务设计的双跳架构",
      "arch.sub": "不堆砌复杂策略树，把最重要的「出口稳定性、异常熔断、排障透明度」做到极致。",
      "arch.f1Title": "双跳静态出口与 Fail-Closed 门卫",
      "arch.f1Body": "任意 Clash / Base64 机场订阅作为高速第一跳，直连你的独享 SOCKS5 / HTTP 静态住宅出口。Rust 门卫持续校验出口 IP，漂移或断连瞬间切断连接并自动优选换线。",
      "arch.f2Title": "AI Cage 桌面隔离与受保护终端",
      "arch.f2Body": "一键在门卫代理、出口时区/语言对齐与防 WebRTC 环境下启动 Claude Desktop、Antigravity、Codex、Devin 与受保护 CLI 终端；Android 端原生 VpnService 实现分应用专属护航。",
      "arch.f3Title": "路径追踪、实时连接与一键加白",
      "arch.f3Body": "输入任意域名即可查看命中的分流规则、逐跳耗时与出口校验；实时连接列表支持一键将进程或域名加入直连白名单并热重载；内置 AI 可达性与 DNS / WebRTC / TUN 体检评分。",
      "arch.f4Title": "贴边小组件、四段式托盘与静默 OTA",
      "arch.f4Body": "6px 半隐贴边小组件悬停滑出、熔断强制告警并支持一键换线；系统托盘支持秒切 Hop 1 节点与启动 AI Cage；后台静默检查更新并预下载校验，非打扰提醒重启升级。",
      "cmp.title": "普通代理客户端 vs. DuoVect",
      "cmp.colDim": "维度",
      "cmp.colTrad": "传统单跳代理客户端",
      "cmp.colDv": "DuoVect",
      "cmp.r1d": "出口 IP 稳定性",
      "cmp.r1t": "公共机房节点漂移，极易触发 AI 风控",
      "cmp.r1v": "强制锁死在你的第二跳独享静态住宅 / ISP 出口",
      "cmp.r2d": "异常兜底机制",
      "cmp.r2t": "静默切换其他节点或回退直连泄底",
      "cmp.r2v": "Fail-Closed Rust 门卫在 IP 漂移瞬间切断 AI 流量",
      "cmp.r3d": "中转故障恢复",
      "cmp.r3t": "需要手动排查并切换节点",
      "cmp.r3v": "出口感知自动换线 + 断连刷新订阅 + 自愈时间线",
      "cmp.r4d": "AI 客户端隔离",
      "cmp.r4t": "全局代理或手工配置环境变量",
      "cmp.r4v": "AI Cage 一键安全启动与受保护 CLI 终端",
      "cmp.r5d": "排障与可观测性",
      "cmp.r5t": "翻阅原始内核日志猜原因",
      "cmp.r5v": "内置路径探测、AI/防泄漏体检与实时连接一键加白",
      "dl.title": "下载 DuoVect",
      "dl.sub": "直接从 GitHub Releases 获取最新构建，所有安装包均支持 SHA-256 完整性校验与一键 OTA 升级。",
      "dl.metaWin": "单文件绿色版 · 免安装",
      "dl.metaMac": "DMG 安装包 · 支持 OTA 更新",
      "dl.metaAnd": "原生 VpnService · 分应用护航",
      "dl.btnWin": "下载 Win64.exe",
      "dl.btnMac": "下载 macOS.dmg",
      "dl.btnAnd": "下载 Android.apk",
      "faq.title": "常见问题",
      "faq.q1": "DuoVect 会上传我的订阅、静态出口或上网流量吗？",
      "faq.a1": "绝不会。DuoVect 100% 本地运行，无任何云端账号或遥测；所有订阅与静态出口凭据均使用操作系统原生加密机制（Windows DPAPI / macOS Keychain / Android 沙盒）保存。",
      "faq.q2": "旧版 HopWay 用户升级到 DuoVect 会丢失配置吗？",
      "faq.a2": "不会。底层应用标识（com.kuaige.hopway）、加密配置文件（hopway-v2.dat）、Android 签名证书和 GitHub 仓库重定向均完整保留，可直接原地 OTA 升级。",
      "faq.q3": "Windows 开启 TUN 模式后如何避免每次登录弹 UAC？",
      "faq.a3": "先以管理员身份运行一次 DuoVect，再在「设置 → 通用 → Windows 免 UAC 提权自启」打开开关，系统计划任务将在后续登录时静默以管理员权限启动。",
      "faq.q4": "如何构建源码或自定义 OTA 更新源？",
      "faq.a4": "详见仓库 docs/DEVELOPMENT.md。桌面端与移动端均支持在「设置 → 工具与更新」中填写自定义的 latest.json 镜像地址。",
      "footer.tagline": "DuoVect · 中转可达，出口锁定",
      "footer.arch": "架构文档",
      "footer.dev": "构建指南",
      "footer.releases": "全部版本",
    },
    en: {
      "nav.arch": "Architecture",
      "nav.compare": "Compare",
      "nav.download": "Download",
      "nav.docs": "Docs",
      "nav.faq": "FAQ",
      "hero.title": "Lock your AI exit to a static ISP. Fail-Closed by design.",
      "hero.lead": "DuoVect (formerly HopWay) chains a fast Hop 1 relay pool into your dedicated Hop 2 static residential exit, guarded by a Rust watchdog that cuts traffic instantly on IP drift.",
      "hero.ctaDownload": "Download Latest",
      "hero.ctaReleases": "View Releases",
      "hero.metaPlatforms": "Windows · macOS · Android",
      "hero.metaLocal": "100% Local · No Account",
      "sim.stateOpen": "Exit Locked & Open",
      "sim.stateTripped": "Tripped (0 Bytes Leaked)",
      "sim.stateRecovering": "Auto-Failover Verifying...",
      "sim.btnLock": "Locked",
      "sim.btnTrip": "Simulate Trip",
      "sim.nodeLocal": "AI Cage / Local",
      "sim.nodeHop1": "Hop 1 Relay Pool",
      "sim.nodeHop2": "Hop 2 Static Exit",
      "sim.nodeBlocked": "Gatekeeper Cut",
      "sim.logOpen": "[gatekeeper] Static exit verified — Claude / ChatGPT / Codex flowing via Hop 2.",
      "sim.logTripped": "[gatekeeper] TRIPPED: Exit IP drift detected — 0 bytes leaked, blocking AI traffic.",
      "sim.logRecover": "[failover] Switching Hop 1 → HK-BGP-02, verifying static exit (2/2 probes)...",
      "sim.targetOpen": "0 Leaks · WebRTC / IPv6 Blocked",
      "sim.targetTripped": "Strict Fail-Closed · Never Falls Back Direct",
      "arch.title": "Two-hop architecture built for AI workloads",
      "arch.sub": "No bloated policy trees — laser-focused on exit IP stability, instant circuit-breaking, and transparent diagnostics.",
      "arch.f1Title": "Two-Hop Static Exit & Fail-Closed Guard",
      "arch.f1Body": "Chain any Clash/Base64 subscription relay pool into your dedicated SOCKS5/HTTP residential ISP. A Rust gatekeeper verifies your exit IP continuously and cuts traffic on drift.",
      "arch.f2Title": "AI Cage Isolation & Protected Terminal",
      "arch.f2Body": "Launch Claude Desktop, Antigravity, Codex, Devin, and protected CLI terminals with aligned locale/timezone and WebRTC guards. Native Android VpnService handles per-app protection.",
      "arch.f3Title": "Route Trace, Live Connections & Leak Audit",
      "arch.f3Body": "Simulate routing and measure multi-hop latency for any domain. Bypass apps or domains directly from live connections, and run a one-click AI/DNS/WebRTC/TUN audit.",
      "arch.f4Title": "Auto-Peek Widget, Tray & Silent OTA",
      "arch.f4Body": "A 6px edge-peeking widget slides out on hover and forces open on trip. Switch relays or launch AI apps from the system tray, with background SHA-256 verified OTA pre-downloads.",
      "cmp.title": "Traditional Proxy vs. DuoVect",
      "cmp.colDim": "Dimension",
      "cmp.colTrad": "Traditional Single-Hop Client",
      "cmp.colDv": "DuoVect",
      "cmp.r1d": "Exit IP Stability",
      "cmp.r1t": "Rotates across shared datacenter IPs",
      "cmp.r1v": "Locked to your dedicated Hop 2 residential/ISP IP",
      "cmp.r2d": "Failure Behavior",
      "cmp.r2t": "Silently switches nodes or leaks direct",
      "cmp.r2v": "Fail-Closed Rust gatekeeper cuts AI traffic instantly",
      "cmp.r3d": "Hop 1 Recovery",
      "cmp.r3t": "Manual switching and debugging",
      "cmp.r3v": "Exit-aware rotation + auto sub refresh + timeline",
      "cmp.r4d": "AI App Isolation",
      "cmp.r4t": "Global proxy or manual env vars",
      "cmp.r4v": "AI Cage one-click launchers & protected CLI",
      "cmp.r5d": "Diagnostics",
      "cmp.r5t": "Dig through raw core logs",
      "cmp.r5v": "Built-in Route Trace, Audit & 1-Click Bypass",
      "dl.title": "Download DuoVect",
      "dl.sub": "Grab the latest build directly from GitHub Releases — every binary supports SHA-256 verification and one-click OTA updates.",
      "dl.metaWin": "Portable single .exe · No install",
      "dl.metaMac": "DMG bundle · OTA supported",
      "dl.metaAnd": "Native VpnService · Per-app guard",
      "dl.btnWin": "Download Win64.exe",
      "dl.btnMac": "Download macOS.dmg",
      "dl.btnAnd": "Download Android.apk",
      "faq.title": "FAQ",
      "faq.q1": "Does DuoVect upload my subscriptions, static IP, or traffic?",
      "faq.a1": "Never. DuoVect runs 100% locally with no cloud account or telemetry. Credentials are encrypted using OS-native vaults (Windows DPAPI / macOS Keychain / Android sandbox).",
      "faq.q2": "Can HopWay users upgrade seamlessly to DuoVect?",
      "faq.a2": "Yes. App identifier (com.kuaige.hopway), encrypted config (hopway-v2.dat), Android signing cert, and GitHub redirects are preserved for in-place OTA upgrades.",
      "faq.q3": "How do I avoid repeated Windows UAC prompts with TUN mode?",
      "faq.a3": "Launch DuoVect once as Administrator, then toggle Windows UAC-Free Elevated Logon under Settings → General.",
      "faq.q4": "How do I build from source or use a custom OTA mirror?",
      "faq.a4": "See docs/DEVELOPMENT.md in the repository. Both desktop and mobile support custom latest.json mirror URLs under Settings → Tools & Updates.",
      "footer.tagline": "DuoVect · Relay Fast, Exit Locked",
      "footer.arch": "Architecture",
      "footer.dev": "Build Guide",
      "footer.releases": "All Releases",
    },
  };

  let lang = localStorage.getItem("dv_site_lang") || (navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en");
  let theme = localStorage.getItem("dv_site_theme") || "dark";
  let recoverTimer = null;

  const t = (k) => (I18N[lang] && I18N[lang][k]) || I18N.zh[k] || k;

  function applyLang() {
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    document.getElementById("lang-toggle").textContent = lang === "zh" ? "EN" : "中文";
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });
    updateSimState(document.getElementById("sim-panel").dataset.simState || "open");
  }

  function applyTheme() {
    document.documentElement.setAttribute("data-theme", theme);
    document.getElementById("theme-toggle").textContent = theme === "dark" ? "☀" : "☾";
  }

  function updateSimState(state) {
    const panel = document.getElementById("sim-panel");
    panel.dataset.simState = state;
    const isTrip = state === "tripped";
    const isRec = state === "recovering";
    document.getElementById("sim-btn-open").classList.toggle("active", !isTrip && !isRec);
    document.getElementById("sim-btn-trip").classList.toggle("active", isTrip);
    document.getElementById("sim-status-text").textContent = isTrip
      ? t("sim.stateTripped")
      : isRec
        ? t("sim.stateRecovering")
        : t("sim.stateOpen");
    document.getElementById("sim-gate-label").textContent = isTrip ? t("sim.nodeBlocked") : t("sim.nodeHop2");
    document.getElementById("sim-gate-sub").textContent = isTrip ? "BLOCKED · 0 bytes" : "ISP · Verified";
    document.getElementById("sim-hop1-name").textContent = isRec ? "HK-BGP-02 · 41ms" : "HK-BGP-01 · 38ms";
    document.getElementById("sim-log").textContent = isTrip
      ? t("sim.logTripped")
      : isRec
        ? t("sim.logRecover")
        : t("sim.logOpen");
    document.getElementById("sim-target").textContent = isTrip ? t("sim.targetTripped") : t("sim.targetOpen");
  }

  // OS detection highlights matching download card
  function detectOS() {
    const ua = navigator.userAgent.toLowerCase();
    if (ua.includes("android")) return "android";
    if (ua.includes("mac os") || ua.includes("macintosh")) return "macos";
    return "windows";
  }

  const detectedOs = detectOS();
  document.querySelectorAll(".dl-card").forEach((card) => {
    if (card.dataset.os === detectedOs) card.classList.add("recommended");
  });

  // Live GitHub Release metadata hydration (fallback to static v4.26.3 links on offline/rate-limit)
  async function hydrateLatestRelease() {
    const fmtSize = (n) => (n ? `${(n / 1024 / 1024).toFixed(1)} MB` : "");
    try {
      const resp = await fetch("https://api.github.com/repos/zhanshuoliang/DuoVect/releases/latest");
      if (!resp.ok) return;
      const rel = await resp.json();
      if (rel.tag_name) {
        document.getElementById("hero-version").textContent = rel.tag_name;
      }
      const map = {
        "HopWay-Win64.exe": { link: "dl-link-win", sha: "sha-win", meta: "dl-meta-win" },
        "HopWay-macOS-arm64.dmg": { link: "dl-link-mac", sha: "sha-mac", meta: "dl-meta-mac" },
        "HopWay-Android-arm64.apk": { link: "dl-link-and", sha: "sha-and", meta: "dl-meta-and" },
      };
      (rel.assets || []).forEach((asset) => {
        const target = map[asset.name];
        if (!target) return;
        const a = document.getElementById(target.link);
        if (a && asset.browser_download_url) a.href = asset.browser_download_url;
        if (asset.size) {
          const m = document.getElementById(target.meta);
          if (m) m.textContent = `${m.textContent.split(" · ")[0]} · ${fmtSize(asset.size)}`;
        }
        if (asset.digest) {
          const s = document.getElementById(target.sha);
          if (s) s.textContent = asset.digest.replace(/^sha256:/, "");
        }
      });
    } catch {
      // Static fallback URLs remain active
    }
  }

  document.getElementById("lang-toggle").addEventListener("click", () => {
    lang = lang === "zh" ? "en" : "zh";
    localStorage.setItem("dv_site_lang", lang);
    applyLang();
  });

  document.getElementById("theme-toggle").addEventListener("click", () => {
    theme = theme === "dark" ? "light" : "dark";
    localStorage.setItem("dv_site_theme", theme);
    applyTheme();
  });

  document.getElementById("sim-btn-open").addEventListener("click", () => {
    if (recoverTimer) clearTimeout(recoverTimer);
    updateSimState("open");
  });

  document.getElementById("sim-btn-trip").addEventListener("click", () => {
    if (recoverTimer) clearTimeout(recoverTimer);
    updateSimState("tripped");
    recoverTimer = setTimeout(() => {
      updateSimState("recovering");
      recoverTimer = setTimeout(() => updateSimState("open"), 1900);
    }, 2400);
  });

  applyTheme();
  applyLang();
  hydrateLatestRelease();
})();
