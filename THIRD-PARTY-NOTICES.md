# Third-Party Notices

FeatherKit is licensed under the GNU General Public License v3.0 or later (`GPL-3.0-or-later`) and builds on open-source libraries from the Rust ecosystem.

## Direct Dependencies

| Crate | Purpose | License |
|---|---|---|
| `cpui` (v0.1.3) | Native CPU-rendered desktop UI framework & icons | Apache-2.0 |
| `serde`, `serde_json` | JSON serialization & parsing | MIT / Apache-2.0 |
| `serde_yaml_ng` | YAML serialization & parsing | MIT / Apache-2.0 |
| `toml`, `dirs`, `open` | Settings persistence & OS integration | MIT / Apache-2.0 |
| `base64` | Base64 encoding & decoding | MIT / Apache-2.0 |
| `percent-encoding`, `url` | URL encoding, decoding & parsing | MIT / Apache-2.0 |
| `html-escape` | HTML entity encoding & decoding | MIT |
| `flate2` | Pure-Rust GZip compression | MIT / Apache-2.0 |
| `md-5`, `sha1`, `sha2`, `sha3`, `hmac` | RustCrypto hash & HMAC algorithms | MIT / Apache-2.0 |
| `crc32fast` | SIMD-accelerated CRC32 checksum | MIT / Apache-2.0 |
| `uuid`, `ulid`, `rand` | Identifier & CSPRNG password generation | MIT / Apache-2.0 |
| `jiff`, `croner` | Time zones, timestamps & Cron scheduling | Unlicense / MIT |
| `sqlformat`, `quick-xml` | SQL & XML formatting | MIT / Apache-2.0 |
| `regex`, `serde_json_path` | Regular expressions & RFC 9535 JSONPath | MIT / Apache-2.0 |
| `heck`, `similar`, `pulldown-cmark` | Case conversion, text diff & Markdown parsing | MIT / Apache-2.0 |
| `qrcode`, `png` | QR code generation & PNG encoding | MIT / Apache-2.0 |
| `num-bigint`, `num-traits` | Arbitrary-precision number base conversion | MIT / Apache-2.0 |
| `windows-sys` | Windows frameless window chrome & DWM integration | MIT / Apache-2.0 |
| `winresource` | Windows executable icon & metadata embedding | MIT |

## Inspiration

- [DevToys](https://devtoys.app) (MIT License) — Swiss Army knife for developers.
- [CPUI](https://cpui.io) (Apache-2.0 License) — Lightweight native Rust desktop UI.
- [Winc](https://winc.si) (GPL-3.0-or-later) — The interface layout, metrics, and four built-in
  color palettes follow Winc's design. Accordingly, FeatherKit is distributed under the
  GNU General Public License v3.0 or later (`GPL-3.0-or-later`).
