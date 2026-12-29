(() => {
  const I18N = {
    zh: {
      "nav.docs": "文档",
      "nav.download": "下载",
      "hero.title": "清晰可控的多跳网络。",
      "hero.lead": "高速中转串联固定静态出口。链路异常即刻熔断，绝不回退直连，专为追求纯净 IP 的工作流而生。",
      "hero.docsLink": "查看文档 →",
      "hero.dlBtn": "下载 DuoVect {v}",
      "f1.title": "多跳静态出口",
      "f1.body": "任意 Clash / Base64 订阅作为第一跳，第二跳严格绑定你的独享 SOCKS5 / HTTP 静态住宅节点，由 Rust 门卫实时校验出口 IP。",
      "f2.title": "AI Cage 隔离启动",
      "f2.body": "在门卫代理与对齐时区环境下启动 Claude、Antigravity、Codex、Devin 和受保护终端；Android 端原生 VpnService 实现分应用护航。",
      "f3.title": "路径追踪与休眠自愈",
      "f3.body": "输入域名查看命中规则与逐跳耗时，实时连接一键加入直连白名单。系统休眠唤醒后自动刷新 DNS 并重新核验出口。",
      "f4.title": "轻量常驻与加密同步",
      "f4.body": "关闭主窗口释放 WebView2 内存，保留托盘与内核运行。支持标准 WebDAV 加密同步（HWP1）和只读本地 CLI 接口。",
      "dl.title": "获取 DuoVect",
      "dl.sub": "100% 本地运行 · 零账号 · 开源免费",
      "dl.checksums": "SHA-256 校验和",
      "common.copy": "复制",
      "common.copied": "已复制",
      "footer.tagline": "DuoVect · 清晰可控的多跳网络",
      "footer.releases": "全部版本",
    },
    en: {
      "nav.docs": "Docs",
      "nav.download": "Download",
      "hero.title": "Multi-hop networking, under control.",
      "hero.lead": "Chain fast relays into a dedicated static exit. Fail-closed on drift — never falling back direct.",
      "hero.docsLink": "Read docs →",
      "hero.dlBtn": "Download DuoVect {v}",
      "f1.title": "Multi-Hop Static Exit",
      "f1.body": "Use any Clash or Base64 subscription as Hop 1 and bind Hop 2 to your dedicated SOCKS5 / HTTP residential ISP, continuously verified by a Rust watchdog.",
      "f2.title": "AI Cage Isolation",
      "f2.body": "Launch Claude, Antigravity, Codex, Devin, and protected terminals with aligned timezone and gatekeeper proxy. Android uses native VpnService per-app routing.",
      "f3.title": "Route Trace & Wake Recovery",
      "f3.body": "Simulate routing and hop latency for any domain and bypass live connections in one click. Flushes DNS and re-probes automatically after system sleep.",
      "f4.title": "Lightweight Mode & Sync",
      "f4.body": "Destroy WebView2 on close to free RAM while keeping the tray and core alive. Includes encrypted WebDAV HWP1 sync and a read-only local CLI API.",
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

  function applyTheme() {
    document.documentElement.dataset.theme = theme;
    const btn = document.getElementById("theme-toggle");
    if (btn) btn.textContent = theme === "light" ? "☾" : "☀";
  }

  function applyLang() {
    document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
    const btn = document.getElementById("lang-toggle");
    if (btn) btn.textContent = lang === "zh" ? "EN" : "中文";
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      if (k) el.textContent = t(k);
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
    } catch {
      // Static fallback links remain active
    }
  }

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
  void hydrateLatestRelease();
})();
