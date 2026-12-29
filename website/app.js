(() => {
  const I18N = {
    zh: {
      "nav.features": "核心能力",
      "nav.compare": "对比",
      "nav.download": "下载",
      "nav.docs": "文档",
      "nav.faq": "FAQ",
      "hero.badgeOss": "MIT 开源",
      "hero.badgeLocal": "100% 本地运行 · 零账号",
      "hero.title": "把 AI 出口锁死在独享静态 ISP，<br/>绝不偷偷泄底。",
      "hero.lead": "DuoVect 用高速 Hop 1 中转池串联你的 Hop 2 静态住宅出口，内置 Rust Fail-Closed 门卫：一旦出口 IP 漂移或中转中断，立即切断流量并自动优选换线。",
      "hero.ctaDownload": "立即下载最新版",
      "hero.ctaDocs": "阅读文档中心",
      "hero.metaPlatforms": "支持 Windows · macOS · Android",
      "hero.metaUpgrade": "原 HopWay 无缝原地升级",
      "hero.metaVerify": "SHA-256 完整性校验",
      "stage.modeOpen": "正常护航",
      "stage.modeTrip": "演练熔断",
      "stage.modeRecover": "休眠自愈",
      "stage.mLeak": "门卫泄露",
      "stage.mLat": "Hop 1 延迟",
      "stage.mVerify": "校验状态",
      "arch.title": "每一项设计，只为「出口不飘、断连不泄」。",
      "arch.sub": "摒弃臃肿的策略树与纯文字说明，把关键能力做成可验证的工程护栏。",
      "arch.f1Title": "双跳静态出口与 Fail-Closed 门卫",
      "arch.f1Body": "任意 Clash / Base64 机场订阅作为高速第一跳，直连独享 SOCKS5 / HTTP 静态住宅出口。Rust 门卫持续核验出口 IP，漂移或断连瞬间切断流量并自动优选换线。",
      "arch.f1Metric": "熔断瞬间对外泄露字节数",
      "arch.f1Pill1": "● 出口 IP 强绑定",
      "arch.f1Pill2": "↻ 断连自动刷新订阅优选",
      "arch.f1Pill3": "WebRTC / IPv6 封堵",
      "arch.f2Title": "AI Cage 隔离与受保护终端",
      "arch.f2Body": "一键在门卫代理、出口时区/语言对齐环境下启动主流 AI 客户端与 CLI 终端。",
      "arch.f3Title": "路径追踪与实时一键加白",
      "arch.f3Body": "输入域名模拟命中规则与逐跳耗时；实时连接支持一键加入直连白名单并热重载。",
      "arch.f4Title": "轻量常驻 · WebDAV 加密同步 · 本地 Agent CLI",
      "arch.f4Body": "关闭主窗口销毁 WebView2 释放内存；标准 WebDAV 端到端加密同步（HWP1）；提供只读本地 API 与命令行工具供脚本和 AI Agent 调用。",
      "cmp.title": "普通代理客户端 vs. DuoVect",
      "cmp.colDim": "维度",
      "cmp.colTrad": "传统单跳代理客户端",
      "cmp.colDv": "DuoVect",
      "cmp.r1d": "出口 IP 稳定性",
      "cmp.r1t": "公共机房节点漂移，极易触发 AI 风控",
      "cmp.r1v": "强制锁死在独享静态住宅 / ISP 出口",
      "cmp.r2d": "异常兜底机制",
      "cmp.r2t": "静默切换节点或回退直连泄底",
      "cmp.r2v": "Fail-Closed 门卫漂移瞬间切断 AI 流量",
      "cmp.r3d": "中转故障恢复",
      "cmp.r3t": "需要手动排查并切换节点",
      "cmp.r3v": "出口感知换线 + 断连刷新订阅 + 休眠自愈",
      "cmp.r4d": "跨端配置同步",
      "cmp.r4t": "明文 YAML 拷来拷去容易泄露凭据",
      "cmp.r4v": "WebDAV 加密同步 (HWP1)，凭据绝不导出",
      "cmp.r5d": "可观测与脚本化",
      "cmp.r5t": "翻阅原始内核日志猜原因",
      "cmp.r5v": "内置路径追踪、防泄漏体检与本地 CLI API",
      "dl.title": "下载 DuoVect",
      "dl.sub": "所有安装包直接来自 GitHub Releases，支持 SHA-256 校验与无感 OTA 升级。",
      "dl.recommended": "推荐",
      "dl.metaWin": "单文件绿色版 · 免安装 · 支持免 UAC 提权自启",
      "dl.metaMac": "DMG 安装包 · 支持系统托盘与 OTA 升级",
      "dl.metaAnd": "原生 VpnService · 分应用专属护航与省电档位",
      "dl.btnWin": "下载 HopWay-Win64.exe",
      "dl.btnMac": "下载 macOS-arm64.dmg",
      "dl.btnAnd": "下载 Android-arm64.apk",
      "common.copy": "复制",
      "common.copied": "已复制",
      "faq.title": "常见问题",
      "faq.q1": "DuoVect 会上传我的订阅、静态出口或上网流量吗？",
      "faq.a1": "绝不会。100% 本地运行，无任何云端账号或遥测；所有订阅与静态出口凭据均使用操作系统原生加密机制（Windows DPAPI / macOS Keychain / Android 沙盒）保存。",
      "faq.q2": "旧版 HopWay 用户升级到 DuoVect 会丢失配置吗？",
      "faq.a2": "不会。底层应用标识（com.kuaige.hopway）、加密配置文件（hopway-v2.dat）与 Android 签名证书完全保留，支持原地无缝 OTA 升级。",
      "faq.q3": "Windows 开启 TUN 模式后如何避免每次登录弹 UAC？",
      "faq.a3": "先以管理员身份运行一次 DuoVect，再在「设置 → 通用 → Windows 免 UAC 提权自启」打开开关，系统计划任务将在后续登录时静默以管理员权限启动。",
      "faq.q4": "如何构建源码或自定义 OTA 更新源？",
      "faq.a4": "详见仓库 docs/DEVELOPMENT.md。桌面端与移动端均支持在「设置 → 工具与更新」中填写自定义的 latest.json 镜像地址。",
      "footer.tagline": "DuoVect · 中转可达，出口锁定",
      "footer.docs": "文档中心",
      "footer.releases": "全部版本",
    },
    en: {
      "nav.features": "Features",
      "nav.compare": "Compare",
      "nav.download": "Download",
      "nav.docs": "Docs",
      "nav.faq": "FAQ",
      "hero.badgeOss": "MIT Open Source",
      "hero.badgeLocal": "100% Local · No Account",
      "hero.title": "Lock your AI exit to a static ISP.<br/>Fail-Closed by design.",
      "hero.lead": "DuoVect chains a fast Hop 1 relay pool into your dedicated Hop 2 static residential exit, guarded by a Rust watchdog that cuts traffic instantly on IP drift.",
      "hero.ctaDownload": "Download Latest",
      "hero.ctaDocs": "Read Docs",
      "hero.metaPlatforms": "Windows · macOS · Android",
      "hero.metaUpgrade": "Seamless upgrade from HopWay",
      "hero.metaVerify": "SHA-256 verified",
      "stage.modeOpen": "Locked",
      "stage.modeTrip": "Simulate Trip",
      "stage.modeRecover": "Sleep Recovery",
      "stage.mLeak": "Bytes Leaked",
      "stage.mLat": "Hop 1 RTT",
      "stage.mVerify": "Probes",
      "arch.title": "Built to keep your exit pinned and never leak.",
      "arch.sub": "No bloated policy trees — concrete engineering guardrails you can verify.",
      "arch.f1Title": "Two-Hop Static Exit & Fail-Closed Guard",
      "arch.f1Body": "Chain any Clash/Base64 subscription relay pool into your dedicated SOCKS5/HTTP residential ISP. A Rust gatekeeper verifies your exit IP continuously and cuts traffic on drift.",
      "arch.f1Metric": "Bytes leaked during circuit-breaker trip",
      "arch.f1Pill1": "● Pinned Exit IP",
      "arch.f1Pill2": "↻ Auto-Refresh on Outage",
      "arch.f1Pill3": "WebRTC / IPv6 Blocked",
      "arch.f2Title": "AI Cage Isolation & Protected CLI",
      "arch.f2Body": "Launch Claude, Antigravity, Codex, Devin, and CLI terminals with aligned locale/timezone and gatekeeper proxy.",
      "arch.f3Title": "Route Trace & 1-Click Bypass",
      "arch.f3Body": "Inspect rule matches and hop latency for any domain; bypass live apps or domains with instant core reload.",
      "arch.f4Title": "Lightweight Mode · WebDAV Sync · Agent CLI",
      "arch.f4Body": "Destroy WebView2 on close to free RAM; end-to-end encrypted WebDAV HWP1 sync; read-only localhost API and CLI for scripts & AI agents.",
      "cmp.title": "Traditional Proxy vs. DuoVect",
      "cmp.colDim": "Dimension",
      "cmp.colTrad": "Traditional Single-Hop Client",
      "cmp.colDv": "DuoVect",
      "cmp.r1d": "Exit IP Stability",
      "cmp.r1t": "Rotates across shared datacenter IPs",
      "cmp.r1v": "Locked to your dedicated residential/ISP IP",
      "cmp.r2d": "Failure Behavior",
      "cmp.r2t": "Silently switches nodes or leaks direct",
      "cmp.r2v": "Fail-Closed Rust guard cuts AI traffic instantly",
      "cmp.r3d": "Relay Recovery",
      "cmp.r3t": "Manual switching and debugging",
      "cmp.r3v": "Exit-aware failover + sub refresh + wake recovery",
      "cmp.r4d": "Config Sync",
      "cmp.r4t": "Plaintext YAML copies risk leaking credentials",
      "cmp.r4v": "Encrypted WebDAV (HWP1), creds stay local",
      "cmp.r5d": "Observability & CLI",
      "cmp.r5t": "Dig through raw core logs",
      "cmp.r5v": "Route trace, leak audit & localhost CLI API",
      "dl.title": "Download DuoVect",
      "dl.sub": "Direct from GitHub Releases with SHA-256 verification and silent background OTA updates.",
      "dl.recommended": "Recommended",
      "dl.metaWin": "Portable .exe · No install · UAC-free task",
      "dl.metaMac": "DMG bundle · Menu bar tray & OTA",
      "dl.metaAnd": "Native VpnService · Per-app guard",
      "dl.btnWin": "Download HopWay-Win64.exe",
      "dl.btnMac": "Download macOS-arm64.dmg",
      "dl.btnAnd": "Download Android-arm64.apk",
      "common.copy": "Copy",
      "common.copied": "Copied",
      "faq.title": "FAQ",
      "faq.q1": "Does DuoVect upload my subscriptions, static IP, or traffic?",
      "faq.a1": "Never. DuoVect runs 100% locally with no cloud account or telemetry. Credentials are encrypted using OS-native vaults (Windows DPAPI / macOS Keychain / Android sandbox).",
      "faq.q2": "Can HopWay users upgrade seamlessly to DuoVect?",
      "faq.a2": "Yes. App identifier (com.kuaige.hopway), encrypted config (hopway-v2.dat), and Android signing cert are preserved for in-place OTA upgrades.",
      "faq.q3": "How do I avoid repeated Windows UAC prompts with TUN mode?",
      "faq.a3": "Launch DuoVect once as Administrator, then enable Windows UAC-Free Elevated Logon under Settings → General.",
      "faq.q4": "How do I build from source or use a custom OTA mirror?",
      "faq.a4": "See docs/DEVELOPMENT.md in the repository. Both desktop and mobile support custom latest.json mirror URLs under Settings → Tools & Updates.",
      "footer.tagline": "DuoVect · Relay Fast, Exit Locked",
      "footer.docs": "Docs",
      "footer.releases": "All Releases",
    },
  };

  const STAGE_MODES = {
    open: {
      badge: "STATIC EXIT LOCKED",
      ip: "203.0.113.53",
      sub: "Tokyo · Static Residential ISP · 42 ms",
      leak: "0 B",
      lat: "19 ms",
      ver: "2 / 2",
      tag: "[gatekeeper]",
      msg: "Static exit verified — Claude, Codex & Antigravity flowing via Hop 2.",
    },
    tripped: {
      badge: "TRIPPED · BLOCKED",
      ip: "DRIFT BLOCKED",
      sub: "Exit IP mismatch — cutting all AI traffic immediately",
      leak: "0 B",
      lat: "—",
      ver: "0 / 2",
      tag: "[tripwire]",
      msg: "Fail-Closed active! 0 bytes leaked. Auto-failover searching healthy relay...",
    },
    recovering: {
      badge: "SLEEP RECOVERY",
      ip: "203.0.113.53",
      sub: "System wake detected · DNS flushed · probing...",
      leak: "0 B",
      lat: "24 ms",
      ver: "1 / 2",
      tag: "[watchdog]",
      msg: "Wake jump detected (+1820s). Flushed DNS cache and re-verifying static exit.",
    },
  };

  const FULL_SHA = { "sha-win": "", "sha-mac": "", "sha-and": "" };
  let lang = localStorage.getItem("dv_site_lang") || (navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en");
  let theme = document.documentElement.dataset.theme || localStorage.getItem("dv_site_theme") || "dark";

  const t = (k) => (I18N[lang] && I18N[lang][k]) || I18N.zh[k] || k;

  function applyTheme() {
    document.documentElement.dataset.theme = theme;
    const btn = document.getElementById("theme-toggle");
    if (btn) btn.textContent = theme === "dark" ? "☀" : "☾";
  }

  function applyLang() {
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    const btn = document.getElementById("lang-toggle");
    if (btn) btn.textContent = lang === "zh" ? "EN" : "中文";
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      const key = el.getAttribute("data-i18n-html");
      if (key) el.innerHTML = t(key);
    });
  }

  function setStageMode(mode) {
    const stage = document.getElementById("stage");
    if (!stage || !STAGE_MODES[mode]) return;
    stage.dataset.mode = mode;
    document.querySelectorAll("[data-set-mode]").forEach((b) => {
      b.classList.toggle("active", b.dataset.setMode === mode);
    });
    const d = STAGE_MODES[mode];
    document.getElementById("hud-state-text").textContent = d.badge;
    document.getElementById("hud-ip").textContent = d.ip;
    document.getElementById("hud-ip-sub").textContent = d.sub;
    document.getElementById("hud-leak").textContent = d.leak;
    document.getElementById("hud-latency").textContent = d.lat;
    document.getElementById("hud-verify").textContent = d.ver;
    document.getElementById("console-tag").textContent = d.tag;
    document.getElementById("console-msg").textContent = d.msg;
  }

  function detectOS() {
    const ua = navigator.userAgent.toLowerCase();
    if (ua.includes("android")) return "android";
    if (ua.includes("mac os") || ua.includes("macintosh")) return "macos";
    return "windows";
  }

  const detectedOs = detectOS();
  document.querySelectorAll(".dl-card").forEach((card) => {
    const match = card.dataset.os === detectedOs;
    card.classList.toggle("recommended", match);
    const link = card.querySelector("a.btn");
    if (link) {
      link.classList.toggle("btn-primary", match);
      link.classList.toggle("btn-ghost", !match);
    }
  });

  async function hydrateLatestRelease() {
    const fmtSize = (n) => (n ? `${(n / 1024 / 1024).toFixed(1)} MB` : "");
    const shortSha = (h) => (h.length > 14 ? `${h.slice(0, 6)}…${h.slice(-5)}` : h);
    try {
      const resp = await fetch("https://api.github.com/repos/zhanshuoliang/DuoVect/releases/latest");
      if (!resp.ok) return;
      const rel = await resp.json();
      if (rel.tag_name) {
        const hv = document.getElementById("hero-version");
        if (hv) hv.textContent = rel.tag_name;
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
          if (m && !m.textContent.includes("MB")) {
            m.textContent = `${m.textContent} · ${fmtSize(asset.size)}`;
          }
        }
        if (asset.digest) {
          const clean = asset.digest.replace(/^sha256:/, "");
          FULL_SHA[target.sha] = clean;
          const s = document.getElementById(target.sha);
          if (s) s.textContent = `SHA-256: ${shortSha(clean)}`;
        }
      });
    } catch {
      // Static fallback URLs remain active
    }
  }

  document.getElementById("lang-toggle")?.addEventListener("click", () => {
    lang = lang === "zh" ? "en" : "zh";
    localStorage.setItem("dv_site_lang", lang);
    applyLang();
  });

  document.getElementById("theme-toggle")?.addEventListener("click", () => {
    theme = theme === "dark" ? "light" : "dark";
    localStorage.setItem("dv_site_theme", theme);
    applyTheme();
  });

  document.querySelectorAll("[data-set-mode]").forEach((btn) => {
    btn.addEventListener("click", () => setStageMode(btn.dataset.setMode));
  });

  document.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const id = btn.getAttribute("data-copy-target");
      const val = FULL_SHA[id] || document.getElementById(id)?.textContent || "";
      if (!val || val.includes("—")) return;
      try {
        await navigator.clipboard.writeText(val);
        btn.textContent = t("common.copied");
        setTimeout(() => { btn.textContent = t("common.copy"); }, 1500);
      } catch {}
    });
  });

  applyTheme();
  applyLang();
  void hydrateLatestRelease();
})();
