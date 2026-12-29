<div align="center">

<a href="https://github.com/zhanshuoliang/DuoVect">
  <img src="app/src-tauri/icons/128x128.png" alt="DuoVect" width="84" />
</a>

<h1>DuoVect</h1>

<p>
  <strong>Lock your AI & critical traffic to a static residential ISP — Fail-Closed by design.</strong>
</p>

<p>
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p>
  <a href="https://github.com/zhanshuoliang/DuoVect/releases/latest"><img src="https://img.shields.io/github/v/release/zhanshuoliang/DuoVect?style=flat-square&color=10B981&label=Release" alt="Latest Release" /></a>
  <a href="https://github.com/zhanshuoliang/DuoVect/stargazers"><img src="https://img.shields.io/github/stars/zhanshuoliang/DuoVect?style=flat-square&logo=github&color=10B981" alt="GitHub Stars" /></a>
  <a href="https://github.com/zhanshuoliang/DuoVect/actions/workflows/build-macos.yml"><img src="https://img.shields.io/github/actions/workflow/status/zhanshuoliang/DuoVect/build-macos.yml?style=flat-square&logo=apple&label=macOS" alt="macOS CI" /></a>
  <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Android-1E293B?style=flat-square" alt="Platforms" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20React-0F172A?style=flat-square&logo=rust&logoColor=white" alt="Tauri 2 Rust React" />
</p>

<p>
  <a href="https://zhanshuoliang.github.io/DuoVect/"><strong>Website</strong></a> ·
  <a href="#download"><strong>Download</strong></a> ·
  <a href="docs/ARCHITECTURE.md">Architecture</a> ·
  <a href="docs/DEVELOPMENT.md">Build & FAQ</a> ·
  <a href="https://github.com/zhanshuoliang/DuoVect/releases/latest">Changelog</a>
</p>

<br />

<img src="docs/assets/duovect-hero.png" alt="DuoVect Desktop and Android Two-Hop Dashboard" width="920" />

</div>

---

## Why DuoVect?

Most proxy clients route AI tools through shared datacenter nodes — triggering sudden risk flags, CAPTCHAs, or account bans when nodes rotate or drop. **DuoVect** *(formerly HopWay)* chains a fast **Hop 1 relay pool** into your dedicated **Hop 2 static residential ISP**, guarded by an embedded Rust watchdog that cuts traffic the instant your exit IP drifts.

- **Two-Hop Static Exit** — Chain any Clash/Base64 subscription relay pool into a SOCKS5/HTTP static residential ISP with exit-aware auto-failover and a self-healing timeline.
- **Fail-Closed AI Guard** — Instant circuit-breaker on IP drift or core failure; blocks WebRTC STUN & IPv6 leaks, plus scoped AI Cage desktop launchers & protected CLI terminals.
- **Built-in Diagnostics & Insights** — Domain route simulation & multi-hop latency trace, live connections with one-click process/domain direct bypass, and a one-click AI & leak audit (Claude / ChatGPT / Gemini / GitHub / CN split + live TUN verification).
- **Zero-Touch Operations** — Built-in Mihomo core, bilingual UI (`EN` / `中文`), Windows UAC-free elevated logon task, Android battery-saver mode, encrypted cross-device config seed (`HWP1`), and SHA-256 verified one-click OTA updates.

### DuoVect vs. Traditional Single-Hop Proxies

| Dimension | Traditional Proxy Client | DuoVect |
|---|---|---|
| **Exit IP Stability** | Rotates across shared datacenter IPs | Locked to your dedicated Hop 2 residential/ISP static IP |
| **Failure Behavior** | Falls back to another node or leaks direct | **Fail-Closed** Rust gatekeeper cuts AI traffic on IP drift |
| **Hop 1 Outage Recovery** | Manual switching | Exit-aware auto-rotation + auto subscription refresh + timeline |
| **AI App Isolation** | Global proxy or manual env vars | **AI Cage** one-click launcher (locale/TZ/WebRTC guard) & CLI |
| **Troubleshooting** | Dig through raw logs | Built-in **Route Trace**, **AI/Leak Audit**, & **1-Click Bypass** |

---

## 5-Minute Quick Start

1. **Download & Launch** — Grab the portable `.exe` / `.apk` / `.dmg` below; runs 100% locally with no account required.
2. **Add Hop 1 Relays** — Open **Profiles**, import your Clash / Base64 subscription URL or local YAML.
3. **Add Hop 2 Static Exit** — Add your static SOCKS5 / HTTP ISP endpoint (automatically pinned & DPAPI/Keychain encrypted).
4. **Start Two-Hop Guard** — Click **Start** on the Dashboard; enable **TUN** (or Windows UAC-free elevated logon) for CLI & non-proxy-aware apps.
5. **Verify Your Path** — Open **Logs & Insights → Trace & Audit** to verify `claude.ai` hits Hop 2 with zero DNS/WebRTC leaks.

---

## FAQ

<details>
<summary>Does DuoVect upload my subscriptions, static IP, or traffic?</summary>
Never. DuoVect runs 100% locally with no cloud account. Subscriptions and credentials are encrypted at rest with OS-native protection (Windows DPAPI / macOS Keychain / Android app sandbox).
</details>

<details>
<summary>Can existing HopWay users upgrade seamlessly to DuoVect?</summary>
Yes. DuoVect preserves the underlying package identifier (`com.kuaige.hopway`), encrypted config store (`hopway-v2.dat`), signing certificate, and GitHub OTA redirect so existing users upgrade in place without losing settings.
</details>

<details>
<summary>How do I avoid repeated Windows UAC prompts when using TUN mode?</summary>
Run DuoVect once as Administrator, then enable <strong>Settings → General → Windows UAC-Free Elevated Logon</strong>. Windows Task Scheduler will launch DuoVect elevated silently at sign-in.
</details>

---

## Download

Grab the latest release from [GitHub Releases](https://github.com/zhanshuoliang/DuoVect/releases/latest):

| Platform | Architecture | Package | Download |
|---|---|---|---|
| **Windows** | `x86_64` (Win 10 / 11) | Portable `.exe` | [HopWay-Win64.exe](https://github.com/zhanshuoliang/DuoVect/releases/latest/download/HopWay-Win64.exe) |
| **Android** | `arm64-v8a` (Android 8–17) | Standalone `.apk` | [HopWay-Android-arm64.apk](https://github.com/zhanshuoliang/DuoVect/releases/latest/download/HopWay-Android-arm64.apk) |
| **macOS** | `arm64` (Apple Silicon) | CI Build / `.dmg` | [Releases & CI](https://github.com/zhanshuoliang/DuoVect/releases/latest) |

---

## Documentation

- [**Architecture & Security Model**](docs/ARCHITECTURE.md) — Dual-channel data flow, Fail-Closed state machine, port allocation, and anti-leak rules.
- [**Development, Building & FAQ**](docs/DEVELOPMENT.md) — Desktop & Android NDK build steps, OTA manifest format, and troubleshooting.

---

## Quick Build

```powershell
git clone https://github.com/zhanshuoliang/DuoVect.git
cd DuoVect/app && npm install
npm run tauri -- build --no-bundle
```

For Android APK compilation and signing steps, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

---

## Credits

Powered by [Mihomo (Clash.Meta)](https://github.com/MetaCubeX/mihomo) and [Tauri 2](https://v2.tauri.app/).

<div align="center">
  <sub>DuoVect · Relay Fast, Exit Locked · Fail-Closed by Design</sub>
</div>
