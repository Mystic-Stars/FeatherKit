# FeatherKit

> 轻如羽毛的离线开发者工具箱 / A lightweight, offline developer toolkit built with Rust and [CPUI](https://cpui.io).

## 特性 / Features

- **轻量化**：纯 CPU 原生渲染，无 WebView / Electron，单文件可执行，低内存秒开。
- **完全离线**：所有数据都在本地处理，无网络请求、无遥测。
- **现代原生界面**：全部采用 CPUI 原生组件，支持亮/暗主题、多种强调色预设、字号与紧凑模式、简体中文与 English 实时切换。
- **开箱即用**：覆盖转换器、编解码、格式化、生成器、颜色图形、正则/JSONPath 测试、文本对比与 Markdown 预览等常用开发工具，支持剪贴板智能检测与文件拖放。

## 构建与检查 / Build & Check

环境要求：Rust 1.89+（Windows 10/11）。

```powershell
# 调试运行
cargo run -p featherkit

# 发布运行
cargo run -p featherkit --release

# 完整质量门检查（fmt / clippy / test / build --release）
.\scripts\check.ps1
```

## 文档 / Docs

- 开发规范：[AGENTS.md](AGENTS.md)
- 实施计划与路线图：[docs/PLAN.md](docs/PLAN.md)

## 致谢 / Acknowledgements

- 灵感与功能参考：[DevToys](https://devtoys.app)
- 界面框架：[CPUI](https://cpui.io)

## 许可 / License

[MIT](LICENSE)
