# Changelog

All notable changes to FeatherKit are documented in this file.

## [Unreleased]

## [0.1.0] - 2026-12-05

### Added
- **Lightweight Desktop Shell**: Built with Rust + CPUI 0.1.3 (CPU-rendered native UI, zero WebView/Electron).
- **Theming & Customization**: System / Light / Dark themes, 7 accent color presets (Blue default), custom frameless title bar with live system-frame toggle, adjustable font size (12–18 px), compact density mode, always-on-top pin toggle, and persistent TOML settings.
- **Internationalization**: Full `en-US` (fallback) and `zh-CN` Fluent translations with live runtime switching.
- **Navigation & UX**: Resizable & collapsible sidebar (`Ctrl+B`) with foldable categories, favorites, recent tools dropdown, `Ctrl+K` quick-search command palette, clipboard smart detection, file drag-and-drop routing, cross-tool "Send to…" hand-off, and first-start onboarding welcome screen.
- **In-App GitHub Releases Updater**: Manual check (plus opt-in startup check, off by default to stay completely offline), native Windows WinHTTP transport with system proxy support and zero async runtime crates, download progress & cancellation, automatic `SHA256SUMS.txt` verification, atomic in-place portable executable self-replacement, and NSIS installer launch.
- **26 Built-in Offline Developer Tools**:
  - **Converters**: JSON ↔ YAML, Timestamp Converter, Number Base Converter, Cron Parser.
  - **Encoders / Decoders**: Base64 Text (with binary hex dump), Base64 Image (with PNG/JPEG preview), URL Encoder/Decoder & Parser, HTML Entities, GZip Compressor, JWT Debugger (Decode, HS256/384/512 Verify & Encode), QR Code Generator (PNG export), String Escape/Unescape.
  - **Formatters**: JSON Formatter (with native Tree View), SQL Formatter, XML Formatter.
  - **Generators**: Hash / Checksum & HMAC (Text & streaming File hashing with progress), UUID / ULID Generator & Inspector, Lorem Ipsum (Latin & Chinese), Password Generator (CSPRNG + entropy meter).
  - **Graphics**: Color Converter (Picker, HEX/RGB/HSL/HSV/CMYK, WCAG AA/AAA contrast, 10-step tint/shade ramp).
  - **Testers**: Regex Tester (live highlights, capture groups, replacement), JSONPath Tester (RFC 9535).
  - **Text**: Text Utilities (10 case modes, 9 line ops, fullwidth/halfwidth, live stats), Text Diff (line/word/char with inline emphasis), List Compare (Only A / Only B / Intersection / Union), Native Markdown Preview.
- **Packaging, Landing Site & CI/CD**: Windows embedded ICO icon via `winresource`, `windows_subsystem = "windows"`, `cargo-packager` NSIS metadata, standalone landing site in `site/`, and automated GitHub Actions workflows for CI, Releases, and Pages.
