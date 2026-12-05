# FeatherKit 实施计划（v1.0）

> 轻量化开发者工具箱 · Rust + CPUI 0.1.3 · DevToys 同类产品
> 协作约束见仓库根目录 [AGENTS.md](../AGENTS.md)。

---

## 0. 摘要

| 项 | 结论 |
|---|---|
| 产品 | FeatherKit：完全离线、单文件、秒开的开发者小工具集合（26 个核心工具 + 主页 + 设置） |
| 技术 | Rust 2024 + `cpui = "=0.1.3"`（CPU 渲染、即时模式、40+ 原生组件、Fluent 国际化） |
| 结构 | Cargo workspace：`featherkit-core`（纯逻辑，可测）+ `featherkit`（CPUI 界面） |
| 平台 | Windows 10/11 优先；代码保持跨平台可编译 |
| 语言 | 简体中文 + English（en-US 为回退语言，默认跟随系统，两者同步维护） |
| 许可 | MIT |
| 节奏 | Phase 0 脚手架 → 1 外壳 → 2 核心工具 A → 3 工具 B → 4 体验增强 → 5 打磨发布 → 6 可选扩展 |

---

## 1. 调研结论

### 1.1 CPUI 0.1.3 关键约束 → 对策

| CPUI 0.1.3 的限制 | 对策 |
|---|---|
| `textarea` 只能 `.multiline(rows)` 固定行数，没有高度 API | `fill_rows(ui, reserved_px)` 按窗口高度动态算行数，窗口缩放时自动适配 |
| 文本输入只能用 UI 字体，不能等宽 | 输入保持默认；需要对齐的输出（十六进制、差异行号）用只读 `text().mono().selectable()` 放在滚动卡片里 |
| 没有代码编辑器 / 语法高亮 | 不做高亮；JSON 工具额外提供 **树视图**（原生 `ui.tree`）；正则测试用 `rich_text` 高亮匹配片段 |
| 没有内置持久化 | `serde + toml + dirs` 自己存设置 |
| 没有窗口获得焦点事件 | 剪贴板智能检测：启动时检测一次 + 主页“检测剪贴板”按钮（禁止每帧读剪贴板） |
| 没有 WebView | Markdown 预览：`pulldown-cmark` → 自建块结构 → 原生 `heading / rich_text / card / table` 渲染 |
| 剪贴板只支持文本 | 图片类输出（二维码、Base64 图片）提供“保存为文件”，不提供复制图片 |
| 图片显示 | `Bitmap::from_png / from_jpeg / from_rgba` + `ui.image(&bitmap)`（开启 `png`、`jpeg` feature） |

---

## 2. 产品原则

1. **轻**：release exe ≤ 10 MB、空闲内存 ≤ 60 MB、冷启动 ≤ 300 ms；工具懒加载，未打开的工具不占内存。
2. **快**：输入即出结果（实时转换），大输入走后台线程，界面不卡。
3. **私密**：完全离线，无网络请求、无遥测；剪贴板检测可在设置中关闭。
4. **简**：每个工具一屏完成；统一的“配置区 + 输入/输出区”布局；常用操作（粘贴/复制/清空/交换）位置固定。
5. **原生**：所有控件来自 CPUI，外观随系统亮暗与强调色统一变化。

---

## 3. 依赖清单

| crate | 用途 | 所在 crate | 备注 |
|---|---|---|---|
| cpui (`=0.1.3`) | UI | app | features `png`,`jpeg`,`i18n` |
| serde / serde_json | JSON | core, app | serde_json 开 `preserve_order` |
| toml, dirs | 设置持久化 | app | |
| open | 打开链接/文件夹 | app | 关于页链接、Markdown 链接 |
| serde_yaml_ng | YAML | core | 封装在 `convert::json_yaml` |
| base64 | Base64 | core | |
| percent-encoding / url | URL 编解码与解析 | core | |
| html-escape | HTML 实体 | core | |
| flate2 | GZip | core | 默认 miniz_oxide 纯 Rust 后端 |
| md-5, sha1, sha2, sha3, hmac | 哈希/HMAC | core | 统一 `digest` 主版本 |
| crc32fast | CRC32 | core | |
| uuid, ulid | UUID/ULID | core | uuid 开 `v4`,`v7` |
| rand | 随机/密码 | core | 使用 CSPRNG |
| jiff | 时间戳/时区 | core | Windows 自动打包 tzdb |
| croner | Cron 解析 | core | |
| sqlformat | SQL 格式化 | core | |
| quick-xml | XML 格式化 | core | |
| regex | 正则 | core | 不支持环视，界面上注明 |
| serde_json_path | JSONPath（RFC 9535） | core | |
| heck | 大小写转换 | core | |
| similar | 文本对比 | core | |
| pulldown-cmark | Markdown | core | `default-features = false` |
| qrcode | 二维码生成 | core | `default-features = false` |
| png | 保存二维码 PNG | core | 编码用 |
| num-bigint | 任意精度进制转换 | core | |
| winresource | exe 图标 | app build-dep | 仅 Windows |

---

## 4. 工具规格（★ = Phase 2，☆ = Phase 3，◇ = Phase 6 可选）

### 转换器 Converters
- ★1 **JSON ↔ YAML** (`json-yaml` / ArrowLeftRight)：方向 `toggle_group`；JSON 缩进 2/4；交换；保持键顺序；错误带行列。
- ★2 **时间戳转换** (`timestamp` / Clock)：双向输入（Unix s/ms/µs/ns 自动或手动、日期字符串）；“现在”；时区 `combobox`（本地、UTC + ~40 常用 IANA）；多 `value_row` 输出。
- ★3 **进制转换** (`number-base` / Sigma)：输入 + 进制（自动/2/8/10/16）；大写、4 位分组；BIN/OCT/DEC/HEX 四 `value_row`；任意精度、负数。
- ☆4 **Cron 解析** (`cron` / CalendarCheck)：表达式；含秒；数量 5–50；下 N 次执行 `table` + 字段说明表 + 语法速查。

### 编码 / 解码 Encoders & Decoders
- ★5 **Base64 文本** (`base64-text` / FileBinary)：编码/解码、URL-safe、无填充；解码忽略空白；非 UTF-8 提示并十六进制预览。
- ☆6 **Base64 图片** (`base64-image` / FileImage)：①文件→Base64（魔数识别、`data:` 前缀开关）②Base64→图片（PNG/JPEG 预览、信息、保存）。
- ★7 **URL 编解码** (`url` / Link)：组件/完整 URL/表单模式；URL 结构与查询参数解析 `table`。
- ★8 **HTML 实体** (`html` / AngleBrackets)：仅特殊字符 / 全部非 ASCII 数字实体。
- ☆9 **GZip** (`gzip` / FileArchive)：压缩（文本→gzip→Base64）/ 解压；级别 0–9；压缩率 `badge`。
- ★10 **JWT** (`jwt` / Key)：解码/编码双 Tab；Header/Payload 美化；声明表 + 过期/有效 `badge`；HS256/384/512 验签（含 Base64 密钥开关）；跳转 JSON 格式化。
- ☆11 **二维码生成** (`qr` / Smartphone)：纠错 L/M/Q/H；尺寸 128–1024；边距；黑白 `image` 预览；保存 PNG。
- ☆12 **字符串转义** (`escape` / Quote)：JSON / C-JS / Unicode `\uXXXX` / SQL 单引号。
- ◇13 **证书解码** (`cert` / FileKey)：Phase 6 可选。

### 格式化 Formatters
- ★14 **JSON 格式化** (`json-formatter` / Braces)：2/4 空格/Tab/压缩；排序键；文本/树视图（`tree` 上限 5000 节点）；状态 `badge`；跳转 JSONPath / YAML。
- ☆15 **SQL 格式化** (`sql-formatter` / Database)：缩进 2/4/Tab；关键字大写；查询间空行。
- ☆16 **XML 格式化** (`xml-formatter` / FileCode)：缩进 2/4/Tab/压缩；保留注释与 CDATA；错误位置。

### 生成器 Generators
- ★17 **哈希 / 校验和** (`hash` / Hash)：文本/文件双 Tab（文件后台分块 + `progress`）；MD5/SHA-1/SHA-256/SHA-384/SHA-512/SHA3-256/SHA3-512/CRC32；大写；HMAC + 密钥；期望值校验匹配高亮。
- ★18 **UUID / ULID** (`uuid` / Asterisk)：v4/v7/ULID/Nil；数量 1–1000；连字符/大写/花括号；附加解析（版本、变体、v7 时间）。
- ☆19 **Lorem Ipsum** (`lorem` / AlignJustify)：单词/句子/段落；拉丁/中文假文；开头选项。
- ☆20 **密码生成** (`password` / LockKeyhole)：长度 4–128；字符集；排除易混淆；自定义符号；数量 1–100；熵强度 `progress` + `badge`；CSPRNG。

### 图形 Graphics
- ☆21 **颜色转换** (`color` / Palette)：`color_picker().alpha()` 与文本双向联动；HEX/HEX8/RGB(A)/HSL(A)/HSV/CMYK/`0xAARRGGBB`；黑白对比度 + WCAG AA/AAA；明暗色阶。
- ◇22 **图片转换/压缩** / ◇23 **色盲模拟**：Phase 6 可选。

### 测试器 Testers
- ★24 **正则测试** (`regex` / Regex)：标志 `i/m/s/x/U`；匹配数 + 匹配 `table` + `rich_text` 高亮预览；替换；注明不支持环视。
- ☆25 **JSONPath** (`json-path` / Filter)：RFC 9535；结果数组美化 + 数量 `badge`。

### 文本 Text
- ★26 **文本工具** (`text-utils` / Type)：10 种大小写 + 行操作（排序/自然排序/反转/去重/去空行/去首尾空白/打乱/行号）+ 反转/全半角 + 统计卡。
- ☆27 **文本对比** (`text-diff` / Compare)：忽略大小写/首尾空白；行/词/字符粒度；`list` 行视图 + 行内加粗差异 + 统计 `badge`。
- ☆28 **列表比较** (`list-compare` / SplitView)：仅 A / 仅 B / 交集 / 并集 `tabs`（带数量）。
- ☆29 **Markdown 预览** (`markdown` / Markdown)：左输入右原生组件渲染预览；链接可点击打开。

---

## 5. 分阶段实施清单

### Phase 0 — 脚手架
- [x] 0.1 复制计划为 `docs/PLAN.md`；`git init`，`.gitignore`
- [x] 0.2 创建 workspace 根 `Cargo.toml`、`rustfmt.toml`、`LICENSE`、`README.md`
- [x] 0.3 创建 `crates/featherkit-core` 与 `crates/featherkit`
- [x] 0.4 生成应用图标（PNG + ICO）并嵌入窗口/exe；`main.rs` 启动窗口
- [x] 0.5 `scripts/check.ps1` 质量门脚本通过并做初始提交

### Phase 1 — 外壳与基础设施
- [x] 1.1 `settings.rs`（load/save/默认值/`for_test`）+ `theme.rs`
- [x] 1.2 `i18n.rs` + `locales/{en-US,zh-CN}/{app,tools}.ftl` + `tests/i18n.rs`
- [x] 1.3 `registry.rs`：全部 `ToolId` 与 `TOOLS` 元数据、`search()`
- [x] 1.4 `actions.rs`：命令与默认 keymap
- [x] 1.5 `shell/{sidebar,header,home}.rs`
- [x] 1.6 `shell/settings_page.rs`：全设置项实时生效、持久化
- [x] 1.7 `widgets/*`：共享组合构件 + `Job<T>`
- [x] 1.8 样板工具 Base64 文本（core + UI + 单测）
- [x] 1.9 `tests/smoke.rs`：Home、Settings、全部工具 × 亮/暗 × 3 帧

### Phase 2 — 核心工具批次 A
- [x] JSON 格式化（含树视图）
- [x] JSON ↔ YAML
- [x] URL 编解码
- [x] HTML 实体
- [x] JWT
- [x] 哈希 / 校验和（文本 + 文件后台计算）
- [x] UUID / ULID
- [x] 时间戳转换
- [x] 进制转换
- [x] 正则测试
- [x] 文本工具

### Phase 3 — 工具批次 B
- [x] GZip
- [x] 字符串转义
- [x] SQL 格式化
- [x] XML 格式化
- [x] Lorem Ipsum
- [x] 密码生成
- [x] 颜色转换
- [x] Cron 解析
- [x] 文本对比
- [x] 列表比较
- [x] Markdown 预览
- [x] JSONPath
- [x] 二维码生成
- [x] Base64 图片

### Phase 4 — 体验增强
- [ ] 4.1 `core::detect` + 主页检测横幅 + 启动检测 + 设置开关
- [ ] 4.2 文件拖放：悬停提示层、路由到当前工具 / 主页推荐
- [ ] 4.3 工具间跳转（JWT→JSON、JSON→JSONPath、JSON→YAML）
- [ ] 4.4 全局搜索对话框（`Ctrl+K` 弹 `dialog` + 键盘导航）
- [ ] 4.5 窗口置顶、记住上次打开的工具与侧边栏宽度
- [ ] 4.6 首次启动欢迎对话框

### Phase 5 — 打磨与发布
- [ ] 5.1 视觉走查：离屏渲染亮/暗 × 宽/窄 × 中/英截图并逐页检查修正
- [ ] 5.2 性能核对：release 体积、大 JSON / 大文本响应
- [ ] 5.3 应用图标与 Windows 资源最终核验
- [ ] 5.4 `cargo-packager` 配置核验
- [ ] 5.5 README、CHANGELOG、THIRD-PARTY 声明完善

### Phase 6 — 可选扩展（后续版本）
证书解码、二维码识别、图片转换/压缩、色盲模拟、JWT RS/ES 验签、更多语言。

---

## 6. 已确认决策

1. **平台**：先只保证 Windows（macOS/Linux 保持可编译）。
2. **默认语言**：默认跟随系统，en-US 为回退语言，zh-CN 完整翻译。
3. **强调色**：默认 Indigo `#4F46E5`，允许在设置中更改（提供 7 种预设）。
4. **工具范围**：v0.1.0 实现 26 个核心工具，◇ 4 个延后到 Phase 6。
5. **许可证**：MIT。
6. **应用图标**：已生成羽毛风格图标并打包为 PNG / ICO。
7. **Git**：初始化仓库并按阶段提交。
