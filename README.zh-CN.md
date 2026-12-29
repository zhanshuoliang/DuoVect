<div align="center">

<a href="https://github.com/zhanshuoliang/DuoVect">
  <img src="app/src-tauri/icons/128x128.png" alt="DuoVect" width="84" />
</a>

<h1>DuoVect</h1>

<p>
  <strong>把 AI 与关键业务的出口流量，锁死在你的静态住宅 ISP 上 —— 天生 Fail-Closed。</strong>
</p>

<p>
  <a href="README.md">English</a> · <strong>简体中文</strong>
</p>

<p>
  <a href="https://github.com/zhanshuoliang/DuoVect/releases/latest"><img src="https://img.shields.io/github/v/release/zhanshuoliang/DuoVect?style=flat-square&color=10B981&label=Release" alt="Latest Release" /></a>
  <a href="https://github.com/zhanshuoliang/DuoVect/stargazers"><img src="https://img.shields.io/github/stars/zhanshuoliang/DuoVect?style=flat-square&logo=github&color=10B981" alt="GitHub Stars" /></a>
  <a href="https://github.com/zhanshuoliang/DuoVect/actions/workflows/build-macos.yml"><img src="https://img.shields.io/github/actions/workflow/status/zhanshuoliang/DuoVect/build-macos.yml?style=flat-square&logo=apple&label=macOS" alt="macOS CI" /></a>
  <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Android-1E293B?style=flat-square" alt="Platforms" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20React-0F172A?style=flat-square&logo=rust&logoColor=white" alt="Tauri 2 Rust React" />
</p>

<p>
  <a href="https://zhanshuoliang.github.io/DuoVect/"><strong>官网</strong></a> ·
  <a href="#立即下载"><strong>立即下载</strong></a> ·
  <a href="docs/ARCHITECTURE.md">架构原理</a> ·
  <a href="docs/DEVELOPMENT.md">构建与 FAQ</a> ·
  <a href="https://github.com/zhanshuoliang/DuoVect/releases/latest">更新日志</a>
</p>

<br />

<img src="docs/assets/duovect-hero.png" alt="DuoVect 桌面端与 Android 双跳雷达界面预览" width="920" />

</div>

---

## 为什么用 DuoVect？

普通代理客户端经常在公共机房节点间切换，极易触发 Claude / ChatGPT / Codex 等服务的风控验证甚至封号。**DuoVect**（原 HopWay）将高速**第一跳中转池**与你的**第二跳静态住宅 ISP 出口**编排在一起，并由内置 Rust 门卫实时护航——出口 IP 一旦漂移立刻熔断，绝不偷偷直连泄底。

- **双跳静态出口** — 任意 Clash / Base64 机场订阅直连静态 SOCKS5 / HTTP 出口，支持出口链路感知自动换线、断连刷新与可追溯的**自愈时间线**。
- **Fail-Closed 熔断护航** — 出口漂移或内核异常瞬间断连；底层屏蔽 WebRTC STUN 与 IPv6 泄露，支持 AI Cage 桌面安全启动、进程一键接管与受保护 CLI 终端。
- **内置路径追踪与防泄漏体检** — 输入任意域名即可模拟分流与逐跳测速；实时连接支持**一键进程/域名直连加白**；一键完成 Claude / ChatGPT / Gemini / GitHub / 国内直连可达性与 DNS / WebRTC / TUN 实效体检。
- **开箱即用与自动升级** — 内置 Mihomo 内核、中英双语界面、Windows 免 UAC 提权自启、Android 省电档位、`HWP1` 跨设备加密配置种子与 SHA-256 校验一键 OTA 更新。

### 普通代理客户端 vs. DuoVect

| 维度 | 传统单跳代理客户端 | DuoVect |
|---|---|---|
| **出口 IP 稳定性** | 公共机房节点漂移，极易触发 AI 风控 | 强制锁死在你的第二跳独享静态住宅 / ISP 出口 |
| **异常兜底机制** | 静默切节点或回退直连泄底 | **Fail-Closed** Rust 门卫在 IP 漂移瞬间切断 AI 流量 |
| **中转故障自愈** | 需手动排查换线 | 出口感知自动换线 + 断连自动刷新订阅 + 自愈时间线 |
| **AI 客户端隔离** | 全局代理或手工配环境变量 | **AI Cage** 一键启动（语言/时区/防 WebRTC）与受保护 CLI |
| **排障与观测** | 翻原始内核日志猜原因 | 内置**域名路径探测**、**AI/防泄漏一键体检**、**实时连接一键加白** |

---

## 五分钟上手

1. **下载运行** — 在下方下载对应平台绿色版 / 安装包，100% 本地运行，无需注册账号。
2. **添加 Hop 1 中转池** — 打开「配置」，导入你的 Clash / Base64 机场订阅或本地 YAML。
3. **添加 Hop 2 静态出口** — 添加你的独享 SOCKS5 / HTTP 静态出口（凭据自动使用系统 DPAPI / Keychain 加密）。
4. **开启双跳护航** — 在仪表盘点击启动；如需接管终端 / CLI，可开启 **TUN**（Windows 可在设置中一键开启「免 UAC 提权自启」）。
5. **验证链路与防泄漏** — 打开「日志与洞察 → 路径与体检」，一键验证 `claude.ai` 是否锁定静态出口且无 DNS / WebRTC 泄漏。

---

## 常见问题

<details>
<summary>DuoVect 会上传我的订阅、静态出口或上网流量吗？</summary>
绝不会。DuoVect 100% 本地运行、无任何云端账号或遥测，所有订阅与静态出口凭据均使用操作系统原生加密库（Windows DPAPI / macOS Keychain / Android 沙盒）保存在本机。
</details>

<details>
<summary>旧版 HopWay 用户升级到 DuoVect 会丢失配置吗？</summary>
不会。DuoVect 完整保留底层应用标识（<code>com.kuaige.hopway</code>）、加密配置文件（<code>hopway-v2.dat</code>）、Android 签名证书与 GitHub OTA 重定向，旧版用户可直接一键 OTA 原地升级。
</details>

<details>
<summary>Windows 开启 TUN 模式后如何避免每次开机弹 UAC？</summary>
先以管理员身份运行一次 DuoVect，然后在 <strong>设置 → 通用 → Windows 免 UAC 提权自启</strong> 打开开关，系统计划任务将在后续登录时静默以管理员权限拉起并启用 TUN。
</details>

---

## 立即下载

前往 [GitHub Releases](https://github.com/zhanshuoliang/DuoVect/releases/latest) 获取最新版：

| 平台 | 架构 / 系统要求 | 安装包 | 下载链接 |
|---|---|---|---|
| **Windows** | `x86_64`（Win 10 / 11） | 单文件绿色版 `.exe` | [HopWay-Win64.exe](https://github.com/zhanshuoliang/DuoVect/releases/latest/download/HopWay-Win64.exe) |
| **Android** | `arm64-v8a`（Android 8–17） | 独立安装包 `.apk` | [HopWay-Android-arm64.apk](https://github.com/zhanshuoliang/DuoVect/releases/latest/download/HopWay-Android-arm64.apk) |
| **macOS** | `arm64`（Apple Silicon） | CI 构建 / `.dmg` | [Releases & CI](https://github.com/zhanshuoliang/DuoVect/releases/latest) |

---

## 技术文档

- [**架构原理与安全模型**](docs/ARCHITECTURE.md) — 双通道数据流、Fail-Closed 熔断状态机、端口分配与防泄露策略。
- [**开发构建与常见问题**](docs/DEVELOPMENT.md) — Windows / macOS / Android NDK 编译签名指南、OTA 清单格式与 FAQ。

---

## 快速构建

```powershell
git clone https://github.com/zhanshuoliang/DuoVect.git
cd DuoVect/app && npm install
npm run tauri -- build --no-bundle
```

Android APK 编译与签名步骤请查阅 [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)。

---

## 致谢

底层核心与框架基于 [Mihomo (Clash.Meta)](https://github.com/MetaCubeX/mihomo) 与 [Tauri 2](https://v2.tauri.app/) 构建。

<div align="center">
  <sub>DuoVect · 中转可达，出口锁定 · Fail-Closed by Design</sub>
</div>
