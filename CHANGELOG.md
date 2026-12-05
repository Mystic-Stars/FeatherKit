# Changelog

All notable changes to FeatherKit are documented in this file.

## [Unreleased]

### Changed
- **UI refresh** (native CPUI components only): tool options move into a compact toolbar (segmented tabs, inline fields, toggle buttons) or a single grouped card with hairline separators instead of one card per option; result values render as flat monospace rows without nested borders.
- Input/output text areas now fill the visible tool area automatically (measured layout instead of hand-tuned pixel reserves); output headers show validity, size and line count inline.
- Shared "Send to…" menu for cross-tool hand-off (JSON Formatter, JSON ↔ YAML, JWT Debugger).
- Tool header uses toggle buttons for favorite/pin; the collapsed sidebar rail marks the current page with a neutral selected style.
- Sidebar categories are foldable (persisted); favorited tools highlight only once.
- Home page opens with a large search entry and clipboard detection instead of a duplicate brand title; section captions show tool counts.
- Settings page uses grouped cards per section.

## [0.1.0] - 2026-12-05

### Added
- **Lightweight Desktop Shell**: Built with Rust + CPUI 0.1.3 (CPU-rendered native UI, zero WebView/Electron).
- **Theming & Customization**: System / Light / Dark themes, 7 accent color presets (Blue default), custom frameless title bar with system frame option, adjustable font size (12–18 px), compact density mode, always-on-top pin toggle, and persistent TOML settings.
- **Internationalization**: Full `en-US` (fallback) and `zh-CN` Fluent translations with live runtime switching.
- **Navigation & UX**: Resizable & collapsible sidebar (`Ctrl+B`) with favorites, recent tools dropdown, category list, inline search, `Ctrl+K` quick-search command palette, clipboard smart detection, file drag-and-drop routing, cross-tool navigation, and first-start onboarding welcome screen.
- **26 Built-in Offline Developer Tools**:
  - **Converters**: JSON ↔ YAML, Timestamp Converter, Number Base Converter, Cron Parser.
  - **Encoders / Decoders**: Base64 Text (with binary hex dump), Base64 Image (with PNG/JPEG preview), URL Encoder/Decoder & Parser, HTML Entities, GZip Compressor, JWT Debugger (Decode, HS256/384/512 Verify & Encode), QR Code Generator (PNG export), String Escape/Unescape.
  - **Formatters**: JSON Formatter (with native Tree View), SQL Formatter, XML Formatter.
  - **Generators**: Hash / Checksum & HMAC (Text & streaming File hashing with progress), UUID / ULID Generator & Inspector, Lorem Ipsum (Latin & Chinese), Password Generator (CSPRNG + entropy meter).
  - **Graphics**: Color Converter (Picker, HEX/RGB/HSL/HSV/CMYK, WCAG AA/AAA contrast, 10-step tint/shade ramp).
  - **Testers**: Regex Tester (live highlights, capture groups, replacement), JSONPath Tester (RFC 9535).
  - **Text**: Text Utilities (10 case modes, 9 line ops, fullwidth/halfwidth, live stats), Text Diff (line/word/char with inline emphasis), List Compare (Only A / Only B / Intersection / Union), Native Markdown Preview.
- **Packaging**: Windows embedded ICO icon via `winresource`, `windows_subsystem = "windows"`, and `cargo-packager` NSIS metadata.
