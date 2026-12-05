# FeatherKit

[![CI](https://github.com/Mystic-Stars/FeatherKit/actions/workflows/ci.yml/badge.svg)](https://github.com/Mystic-Stars/FeatherKit/actions/workflows/ci.yml)
[![Release](https://github.com/Mystic-Stars/FeatherKit/actions/workflows/release.yml/badge.svg)](https://github.com/Mystic-Stars/FeatherKit/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

> 轻如羽毛的离线开发者工具箱 / A lightweight, offline developer toolkit built with Rust and [CPUI](https://cpui.io).

## 下载 / Download

前往 [GitHub Releases](https://github.com/Mystic-Stars/FeatherKit/releases/latest) 获取 Windows 10 / 11（x64）版本：

- **单文件便携版（Portable `.exe`）**：下载即运行，无需安装，支持在设置内一键原地升级。
- **安装程序（Windows NSIS `.exe`）**：提供开始菜单快捷方式与卸载入口，支持在设置内自动拉起新版安装程序。
- **完整性校验**：每个发行版均附带 `SHA256SUMS.txt`，应用内更新会自动验证 SHA-256 摘要。

## 特性 / Features

- **极致轻量**：纯 CPU 原生渲染（CPUI 0.1.3），无 WebView / Electron，无异步运行时膨胀，单文件可执行，秒开低内存。
- **离线优先 · 零遥测**：所有 26 个工具均完全在本地离线处理，零遥测、零后台常驻；默认不发起任何网络请求。
- **可选应用内更新（GitHub Releases）**：在 **设置 → 软件更新** 手动检查或按需开启启动检查；基于 Windows 原生 WinHTTP（自动遵循系统代理），支持进度展示、SHA-256 校验、便携版原地安全替换与安装版自动拉起。
- **简约现代界面**：100% CPUI 原生组件，支持无边框自定义标题栏 / 系统原生边框实时切换、跟随系统 / 浅色 / 深色外观与四套内置配色（晴昼、宣纸、夜航、远山）、可调字号、紧凑模式、窗口置顶以及简体中文 / English 实时切换。
- **高效交互**：剪贴板智能识别（支持关闭）、`Ctrl+K` 全局快速搜索面板、文件拖放路由、工具间一键“发送到…”跳转、收藏夹与最近使用记录。

## 内置工具（26 个 / Built-in Tools）

| 分类 | 工具 |
|---|---|
| **转换器 Converters** | JSON ↔ YAML、时间戳转换（多时区）、进制转换（任意精度）、Cron 解析 |
| **编码 / 解码 Encoders** | Base64 文本（含二进制十六进制预览）、Base64 图片（PNG/JPEG 预览）、URL 编解码与解析、HTML 实体、GZip 压缩、JWT 调试器（解码 / HS256·384·512 验签 / 编码）、二维码生成（PNG 导出）、字符串转义（JSON/C-JS/Unicode/SQL） |
| **格式化 Formatters** | JSON 格式化（含原生树视图）、SQL 格式化、XML 格式化 |
| **生成器 Generators** | 哈希 / 校验和 & HMAC（支持大文件后台流式计算与期望值比对）、UUID / ULID 生成与解析、Lorem Ipsum（拉丁/中文假文）、强密码生成（CSPRNG + 熵强度评估） |
| **图形 Graphics** | 颜色转换（拾色器、HEX/RGB/HSL/HSV/CMYK、WCAG 对比度、10 阶明暗色板） |
| **测试器 Testers** | 正则测试（实时高亮、捕获分组表、模板替换）、JSONPath 测试（RFC 9535） |
| **文本 Text** | 文本工具（10 种大小写、9 种行操作、全半角、实时字数统计）、文本对比（行/词/字符级高亮）、列表比较（差/交/并集）、Markdown 原生预览 |

## 构建与打包 / Build & Packaging

环境要求：Rust 1.89+（Windows 10/11）。

```powershell
# 调试运行
cargo run -p featherkit

# 发布模式运行
cargo run -p featherkit --release

# 运行完整质量门（fmt / clippy / test / build --release）
.\scripts\check.ps1

# 打包 Windows NSIS 安装程序（需先安装 cargo install cargo-packager --locked）
Push-Location crates/featherkit; cargo packager --release --formats nsis; Pop-Location
```

## 在线工作流与发布 / Workflows & Releases

- **CI（`.github/workflows/ci.yml`）**：每次 Push / PR 自动运行 `rustfmt`、`clippy -D warnings`、全量单测、i18n 完整性校验、UI 离屏冒烟测试及 Windows Release 构建，并验证官网静态资源完整性。
- **自动发版（`.github/workflows/release.yml`）**：推送 `v*` 标签（如 `v0.1.0`）或手动触发后，自动编译 Windows x64 单文件便携版、构建 NSIS 安装包、生成 `SHA256SUMS.txt` 并发布到 GitHub Releases。
- **官网静态站（`site/` & `.github/workflows/pages.yml`）**：纯静态零构建，所有资源使用相对路径，既可通过 GitHub Pages 自动部署，也可直接托管至任意静态托管平台。

## 文档 / Documentation

- 开发规范：[AGENTS.md](AGENTS.md)
- 变更日志：[CHANGELOG.md](CHANGELOG.md)
- 第三方许可声明：[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)

## 致谢与许可 / Acknowledgements & License

- 灵感与功能参考：[DevToys](https://devtoys.app)
- 界面框架：[CPUI](https://cpui.io)
- 开源许可：[MIT License](LICENSE)
