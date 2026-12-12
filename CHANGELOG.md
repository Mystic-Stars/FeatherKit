# Changelog

All notable changes to FeatherKit are documented in this file.

## [Unreleased]

## [0.2.5] - 2026-12-12

### Fixed
- Multiline inputs and read-only outputs now scroll independently with the wheel, touchpad or scrollbar, even inside a scrollable tool page.

### Changed
- Upgraded CPUI, CPUI Render and CPUI Icons from 0.1.3 to 0.2.1. Text editing gains native undo, redo and context menus.
- Shared text panels now use a monospace font. Each panel has its own wrap toggle, with wrapping on by default and horizontal scrolling available when off.
- The title bar and tabs now use CPUI window controls, native window handles and middle-button events. Windows still supports switching between system and custom frames at runtime.

## [0.2.4] - 2026-12-05

### Fixed
- **Multiline Text Area Sizing (`fit_rows`)**:
  - Compute the tool viewport height from the fixed outer body container rather than scrolled child coordinates, and derive `content_top` from the same layout pass before rendering the tool body so scrolling down no longer stretches text areas or causes multi-pass flicker.
  - Match CPUI's exact `line_advance` formula in `row_advance` and add a `0.5 px` deadband to eliminate ±1 row boundary oscillation across font sizes and layouts.

## [0.2.3] - 2026-12-05

### Fixed
- **Text Utilities**:
  - Dynamically measure transform group labels via CPUI font metrics instead of using a fixed 96 px column width, preventing premature truncation (such as `大小写与命名...`) across locales, DPI scales, and larger font sizes, and align label row height with `control_height_sm` for balanced vertical centering with small action buttons.
  - Localized all 10 case/naming conversion buttons (`en-US` and `zh-CN`) with canonical style tooltips (`UPPER`, `lower`, `camelCase`, `snake_case`, etc.).
- **Tools i18n**: Localized Regex Tester flag tooltips (`(?i)`, `(?m)`, `(?s)`, `(?x)`, `(?U)`) and Color Converter WCAG contrast badges (`AA Large`, `Fail`).

## [0.2.2] - 2026-12-05

### Changed
- **Winc-aligned tab bar & silky drag-and-drop**:
  - **Cursor-following tab drag**: 4 px drag threshold, top-layer lifted capsule with clean `tab_fill` (hover suppressed on other tabs), edge-vs-center multi-tab reordering without midpoint bounce, 150 ms cubic ease-out neighbor slides & drop settle, and edge auto-scroll (`32 px` zone, `600 px/s`) on overflowing strips.
  - **Multi-select tabs & block drag**: `Ctrl`/`Cmd+Click` toggles selection and `Shift+Click` selects a range with soft half-fill highlighting; dragging any selected tab gathers the selection into a contiguous block and moves it smoothly as one unit.
  - **Smooth open, close, and scroll animations**: 150 ms grow-in with delayed content reveal, 70 ms ghost fade-out followed by 150 ms collapse/slide, mouse-close width lock for rapid consecutive closing (`×` or middle-click) that releases smoothly when the pointer leaves the bar, and 125 ms smooth notched wheel gliding with physical-pixel snapping.
  - **Visual & interaction polish**: Instant mouse-down tab switching, text-fitted tab widths measured via font metrics, enlarged 20×20 close hit area, 24 px quadratic overflow edge fades, pressed active state on the overflow dropdown button, middle-click press+release validation on the same tab, and right-click **Close tabs to the left** (plus batch actions for multi-selected tabs).

## [0.2.1] - 2026-12-05

### Added
- **Advanced tab interactions**:
  - Drag-to-reorder open tabs smoothly along the tab strip.
  - Middle-click any open tab to close it immediately (Windows native message hook in both frameless and system-frame modes).
  - Quick tab switching with `Ctrl+1`–`Ctrl+8` (and `Ctrl+9` for the last open tab), plus reopen recently closed tab (`Ctrl+Shift+R` or via tab menus) and right-click "Close tabs to the right".
  - Global smart clipboard shortcut `Ctrl+Shift+V` to detect clipboard content and open the best matching tool directly.
- **7 new built-in offline tools (33 total, zero new external crates)**:
  - **IP / CIDR Calculator**: IPv4/IPv6 subnet details, address classification, binary representation, IP containment testing, and subnet splitting table.
  - **JSON ↔ TOML**: Bidirectional conversion between JSON objects and TOML configuration files.
  - **CSV ↔ JSON**: RFC 4180 CSV/TSV ↔ JSON converter with delimiter options, type inference, and native `ui.table` preview.
  - **Chmod Calculator**: Interactive 3×3 + special-bit Unix permission matrix synced with octal, `ls -l` symbolic notation, and shell commands.
  - **X.509 Certificate Inspector**: Pure-Rust ASN.1 DER/PEM parser supporting multi-certificate chains and `.pem`/`.crt`/`.cer`/`.der` drag-and-drop (Subject, Issuer, validity countdown, public key, SAN, Key Usage, EKU, SHA-256/SHA-1 fingerprints).
  - **JSON → Code Types**: Infer and generate TypeScript interfaces, Rust `serde` structs, Go structs, and Python dataclasses with optional-field merging.
  - **Color Blindness Simulator**: Linear-RGB simulation for 7 color vision deficiencies on PNG images (with a built-in test chart & PNG export) and single colors.

### Changed
- **JWT Debugger**: Added offline asymmetric signature verification for `RS256`/`RS384`/`RS512` and `ES256`/`ES384` using SPKI PEM, PKCS#1 RSA PEM, X.509 certificate PEM, JWK, or JWKS (`kid`-aware).
- **JSON Formatter Tree View**: Added live tree search/filtering, RFC 9535 bracket notation for special object keys, and one-click Copy JSONPath / Copy node JSON actions.
- **Regex Tester**: Added 8 built-in pattern presets (Email, URL, IPv4, ISO Date, SemVer, UUID, HEX Color, Chinese Mobile) and a collapsible syntax quick-reference sheet.
- **Smart Detection & Drag-and-Drop**: Extended clipboard auto-detection to recognize X.509 PEM certificates, ULID, IP/CIDR, ISO-8601 timestamps, Chmod symbolic strings, TOML, CSV, SQL, and YAML, and added file-drop routing for `.pem`/`.crt`/`.cer`/`.der`, `.toml`, `.csv`, and `.tsv`.

## [0.2.0] - 2026-12-05

### Changed
- **Winc-style interface**: the window now follows the island layout of the Winc editor — two
  rounded cards (sidebar and content) on a slightly darker frame, a title bar and a status bar on
  the frame, neutral grey selection, 13 px text and 28 px controls.
- **Themes**: four built-in palettes from Winc — Daylight (default light), Rice Paper, Night Flight
  (default dark) and Distant Hills — chosen separately for light and dark appearance. They replace
  the seven accent presets (the old `accent` setting is ignored).
- **Tabs**: opened tools stay as borderless 26 px Winc-style capsules at the top of the content
  card (persisted across launches) with soft accent-tinted active fill, hover-aware hairline
  dividers, circular close buttons shown only on active or hovered tabs, right-click context menus,
  a `+` quick-open button, and scrollbar-free horizontal overflow scrolling (`Ctrl+W`, `Ctrl+Tab`,
  `Ctrl+Shift+Tab`).
- **Sidebar**: hides completely with `Ctrl+B` (no icon rail), resizes by dragging the gap between
  the cards, and uses a sleek edge-aligned overlay scrollbar that stays hidden at rest and fades in
  smoothly on scroll or right-gutter hover without overlapping rows or card corners.
- **Start page**: the home page is a calm centered column with the clipboard finding, start actions
  with shortcuts, recent tools and favorites (the category card grid is gone).
- **Settings**: a modal panel with a page list and a search field, grouped rows without icons, theme
  preview tiles, a font size stepper, a keyboard shortcut page and an About page.
- **Quick Search** opens as a panel near the top of the window.
- **Status bar** with breadcrumbs, output size, update notice and quick toggles for pinning,
  appearance and settings.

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
