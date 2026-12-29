(() => {
  const I18N = {
    zh: {
      "nav.features": "特性",
      "nav.download": "下载",
      "nav.docs": "文档",
      "hero.title": "清晰可控的多跳网络。",
      "hero.lead": "高速中转串联固定静态出口，链路异常即刻熔断，绝不回退直连。<br />专为追求纯净 IP 的开发与 AI 工作流而设计。",
      "hero.dlBtn": "下载 DuoVect {v}",
      "hero.docsBtn": "查看文档",
      "tab.light": "浅色界面",
      "tab.dark": "深色界面",
      "s1.title": "多跳串联，异常即刻熔断。",
      "s1.body": "第一跳使用你现有的 Clash / Base64 订阅中转，第二跳严格锁定独享 SOCKS5 / HTTP 静态住宅出口。出口 IP 漂移或链路中断时，Rust 门卫会立刻切断连接。",
      "s1.p1": "出口 IP 实时验对，绝不静默回退直连",
      "s1.p2": "中转失联自动测速换线并刷新订阅",
      "s1.p3": "内置域名路径追踪与防泄漏体检",
      "s2.title": "AI Cage 独立环境启动。",
      "s2.body": "在独立门卫代理与对齐的时区、语言环境下，一键启动 Claude、Antigravity、Codex、Devin 或受保护终端，避免日常代理误操作污染账号环境。",
      "s2.p1": "桌面端支持自定义应用与直连白名单",
      "s2.p2": "Android 原生 VpnService 分应用护航",
      "s2.p3": "贴边半隐小组件与系统托盘快捷切换",
      "s3.title": "为长期后台运行而打磨。",
      "s3.body": "从内存释放、休眠唤醒自愈到加密云同步和只读脚本接口，每一个细节都围绕“稳定跑在后台、随时可控”设计。",
      "spec.r1t": "轻量常驻模式",
      "spec.r1d": "关闭窗口销毁 WebView2，保留内核与门卫护航",
      "spec.r2t": "WebDAV 加密同步",
      "spec.r2d": "端到端加密种子（HWP1），凭据仅留本机",
      "spec.r3t": "休眠唤醒自愈",
      "spec.r3d": "唤醒自动刷新 DNS、失效缓存并重新核验出口",
      "spec.r4t": "本地只读 API 与 CLI",
      "spec.r4d": "提供 --status / --probe / --trace 供脚本调用",
      "dl.title": "开始使用 DuoVect",
      "dl.sub": "100% 本地运行 · 零账号 · 开源免费",
      "dl.checksums": "SHA-256 校验和",
      "common.copy": "复制",
      "common.copied": "已复制",
      "footer.tagline": "DuoVect · 清晰可控的多跳网络",
      "footer.releases": "全部版本",
    },
    en: {
      "nav.features": "Features",
      "nav.download": "Download",
      "nav.docs": "Docs",
      "hero.title": "Multi-hop networking, under control.",
      "hero.lead": "Chain fast relays into a dedicated static exit — fail-closed on drift, never falling back direct.<br />Built for development and AI workflows that need a clean, fixed IP.",
      "hero.dlBtn": "Download DuoVect {v}",
      "hero.docsBtn": "Read docs",
      "tab.light": "Light",
      "tab.dark": "Dark",
      "s1.title": "Multi-hop routing, fail-closed by default.",
      "s1.body": "Use your existing Clash / Base64 subscription as Hop 1 and lock Hop 2 to a dedicated SOCKS5 / HTTP residential ISP. When the exit drifts or drops, the Rust watchdog cuts traffic immediately.",
      "s1.p1": "Continuous exit IP verification, never falls back direct",
      "s1.p2": "Auto-failover & subscription refresh on outage",
      "s1.p3": "Built-in route trace and leak audit",
      "s2.title": "Isolated launches with AI Cage.",
      "s2.body": "Start Claude, Antigravity, Codex, Devin, or a protected terminal inside a dedicated gatekeeper proxy with aligned timezone and locale.",
      "s2.p1": "Custom apps and 1-click direct bypass rules on desktop",
      "s2.p2": "Native Android VpnService per-app protection",
      "s2.p3": "Edge-peeking widget and tray quick-switch",
      "s3.title": "Refined for quiet background operation.",
      "s3.body": "From freeing WebView2 memory and wake recovery to encrypted cloud sync and a read-only CLI API, every detail stays out of your way.",
      "spec.r1t": "Lightweight Mode",
      "spec.r1d": "Destroy WebView2 on close while keeping core & watchdog alive",
      "spec.r2t": "WebDAV Sync",
      "spec.r2d": "Encrypted HWP1 seeds; credentials never leave your device",
      "spec.r3t": "Wake Recovery",
      "spec.r3d": "Flushes DNS, invalidates cache, and re-probes after sleep",
      "spec.r4t": "Local API & CLI",
      "spec.r4d": "Read-only --status / --probe / --trace for scripts",
      "dl.title": "Get DuoVect",
      "dl.sub": "100% local · No account · Open source",
      "dl.checksums": "SHA-256 checksums",
      "common.copy": "Copy",
      "common.copied": "Copied",
      "footer.tagline": "DuoVect · Multi-hop networking, under control",
      "footer.releases": "Releases",
    },
  };

  let latestVer = "v4.27.0";
  const FULL_SHA = { win: "", mac: "", and: "" };
  let lang = localStorage.getItem("dv_site_lang") || (navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en");
  let theme = document.documentElement.dataset.theme || localStorage.getItem("dv_site_theme") || "light";

  const t = (k) => (I18N[lang] && I18N[lang][k]) || I18N.zh[k] || k;

  function setShowcaseTab(mode) {
    const ped = document.getElementById("pedestal");
    const shot = document.getElementById("hero-shot");
    const isDark = mode === "dark";
    document.querySelectorAll("[data-tab]").forEach((b) => {
      b.classList.toggle("active", b.dataset.tab === mode);
    });
    if (ped) ped.classList.toggle("dark-stage", isDark);
    if (shot) shot.src = isDark ? "assets/app-dark.png" : "assets/app-light.png";
  }

  function applyTheme() {
    document.documentElement.dataset.theme = theme;
    const btn = document.getElementById("theme-toggle");
    if (btn) btn.textContent = theme === "light" ? "☾" : "☀";
    setShowcaseTab(theme);
  }

  function applyLang() {
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    const btn = document.getElementById("lang-toggle");
    if (btn) btn.textContent = lang === "zh" ? "EN" : "中文";
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (k) el.textContent = t(k);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      const k = el.getAttribute("data-i18n-html");
      if (k) el.innerHTML = t(k);
    });
    const heroBtn = document.getElementById("hero-dl-btn");
    if (heroBtn) heroBtn.textContent = t("hero.dlBtn").replace("{v}", latestVer);
  }

  function detectOS() {
    const ua = navigator.userAgent.toLowerCase();
    if (ua.includes("android")) return "android";
    if (ua.includes("mac os") || ua.includes("macintosh")) return "macos";
    return "windows";
  }

  const detectedOs = detectOS();
  document.querySelectorAll(".dl-btn").forEach((a) => {
    a.classList.toggle("recommended", a.dataset.os === detectedOs);
  });

  async function hydrateStars() {
    try {
      const resp = await fetch("https://api.github.com/repos/zhanshuoliang/DuoVect");
      if (!resp.ok) return;
      const repo = await resp.json();
      if (typeof repo.stargazers_count === "number") {
        const el = document.getElementById("gh-star-count");
        if (el) {
          el.textContent = repo.stargazers_count >= 1000
            ? `${(repo.stargazers_count / 1000).toFixed(1)}k`
            : String(repo.stargazers_count);
          el.hidden = false;
        }
      }
    } catch {}
  }

  async function hydrateLatestRelease() {
    const shortSha = (h) => (h.length > 14 ? `${h.slice(0, 6)}…${h.slice(-5)}` : h);
    try {
      const resp = await fetch("https://api.github.com/repos/zhanshuoliang/DuoVect/releases/latest");
      if (!resp.ok) return;
      const rel = await resp.json();
      if (rel.tag_name) {
        latestVer = rel.tag_name;
        const heroBtn = document.getElementById("hero-dl-btn");
        if (heroBtn) heroBtn.textContent = t("hero.dlBtn").replace("{v}", latestVer);
      }
      const map = {
        "HopWay-Win64.exe": { id: "dl-win", key: "win", row: "row-win", short: "sha-win-short" },
        "HopWay-macOS-arm64.dmg": { id: "dl-mac", key: "mac", row: "row-mac", short: "sha-mac-short" },
        "HopWay-Android-arm64.apk": { id: "dl-and", key: "and", row: "row-and", short: "sha-and-short" },
      };
      let anySha = false;
      (rel.assets || []).forEach((asset) => {
        const target = map[asset.name];
        if (!target) return;
        const a = document.getElementById(target.id);
        if (a && asset.browser_download_url) a.href = asset.browser_download_url;
        if (asset.digest) {
          const clean = asset.digest.replace(/^sha256:/, "");
          FULL_SHA[target.key] = clean;
          const s = document.getElementById(target.short);
          const r = document.getElementById(target.row);
          if (s) s.textContent = shortSha(clean);
          if (r) r.hidden = false;
          anySha = true;
        }
      });
      if (anySha) {
        const box = document.getElementById("dl-checksums");
        if (box) box.hidden = false;
      }
    } catch {}
  }

  document.querySelectorAll("[data-tab]").forEach((btn) => {
    btn.addEventListener("click", () => setShowcaseTab(btn.dataset.tab));
  });

  document.getElementById("lang-toggle")?.addEventListener("click", () => {
    lang = lang === "zh" ? "en" : "zh";
    localStorage.setItem("dv_site_lang", lang);
    applyLang();
  });

  document.getElementById("theme-toggle")?.addEventListener("click", () => {
    theme = theme === "light" ? "dark" : "light";
    localStorage.setItem("dv_site_theme", theme);
    applyTheme();
  });

  document.querySelectorAll("[data-copy]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const val = FULL_SHA[btn.dataset.copy] || "";
      if (!val) return;
      try {
        await navigator.clipboard.writeText(val);
        btn.textContent = t("common.copied");
        setTimeout(() => { btn.textContent = t("common.copy"); }, 1500);
      } catch {}
    });
  });

  applyTheme();
  applyLang();
  void hydrateStars();
  void hydrateLatestRelease();
})();
