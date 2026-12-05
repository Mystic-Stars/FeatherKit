# AGENTS.md — FeatherKit 开发指南（给 AI Agent 与人类协作者）

> FeatherKit 是一个**轻量化**的离线开发者工具箱，用 Rust + [CPUI](https://cpui.io) 构建，
> CPU 渲染、单文件可执行、纯本地离线。本文件是所有开发会话的**最高约束**，开始任务前必须通读。

---

## 0. 黄金法则（MUST，违反即返工）

1. **UI 只用 CPUI 原生组件。** 所有界面由 `ui.button / text_input / textarea / select / tabs / toggle_group /
   switch / checkbox / sidebar_item / card / table / list / tree / alert / badge / toast / dialog / popover /
   image / icon …` 及容器（`row / column / grid / flow / scroll / stack / resizable / container`）组合而成。
   - 允许：把原生组件**组合**成函数或实现 `Widget` 的组合型构件（放在 `crates/featherkit/src/widgets/`）。
   - 禁止：用 `ui.canvas` / `ui.custom_area` / `Painter` 自绘控件；禁止引入任何其它 GUI / WebView / 浏览器引擎。
     如确有原生组件无法满足的需求，先停下来在 PR/对话里说明并征得用户同意。
2. **逻辑与界面分离。** 所有数据处理（编解码、格式化、生成、解析、检测）写在 `crates/featherkit-core`，
   该 crate **不得依赖 cpui**，必须有单元测试。`crates/featherkit` 只负责界面、状态与调度。
3. **先查 API，再写代码。** CPUI 版本锁定为 **`=0.1.3`**。权威参考是本地 `ref/cpui`（已 checkout 到 tag `v0.1.3`）：
   - 文档：`ref/cpui/docs/*.md`（中文版在 `ref/cpui/docs/zh-CN/`）
   - 源码与 doc 示例：`ref/cpui/crates/cpui/src/ui/*.rs`（每个控件都有 `# Examples`）
   - 示例程序：`ref/cpui/crates/cpui/examples/common/{gallery,catalog}.rs`
   - ⚠️ cpui.io 官网与 GitHub main 分支可能**比 0.1.3 新**（如 `submenu`、`line_clamp`、`line_height`、`set_zoom`、
     `drag_source`、`run_in_background` 等 0.1.3 **没有**）。不确定时用 `Select-String` 在 `ref/cpui/crates/cpui/src` 中检索确认。
4. **用户可见文本全部走 i18n。** 禁止在 UI 代码里硬编码中文或英文字符串（日志、调试输出、技术符号如 `JSON`/`SHA-256` 除外）。
   `locales/en-US/` 与 `locales/zh-CN/` 必须同步增删，测试 `translations_are_complete` 必须通过。
5. **每次改动必须通过质量门**（见 §2），并在交付说明里写明跑了哪些命令、结果如何。
6. **`ref/` 只读。** 那里是参考源码（DevToys、CPUI），不参与构建，不得修改、不得被 workspace 引用。
7. **保持轻量。** 新增依赖前先问：标准库或已有依赖能否解决？优先 `default-features = false`；
   禁止 tokio/async 运行时、WebView、Electron 式方案、巨型依赖（如 `image` 全特性）。
8. **不要提交密钥/个人路径**；不要在用户未要求时 `git push`。

---

## 1. 技术栈

| 项 | 选择 |
|---|---|
| 语言 | Rust，edition 2024，`rust-version = "1.89"` |
| UI | `cpui = { version = "=0.1.3", features = ["png", "jpeg", "i18n"] }`（`IconName` 等由 `cpui` 直接导出） |
| 国际化 | CPUI 内置 Fluent（`cpui::t!`、`cpui::i18n::{Translations, Message}`） |
| 设置持久化 | `serde` + `toml` + `dirs`（`%APPDATA%\FeatherKit\settings.toml`） |
| 窗口边框 | Windows 下通过 `windows-sys` 支持无边框自定义标题栏与系统边框实时切换 |
| 工具逻辑 | 见 `crates/featherkit-core/Cargo.toml` |
| 打包 | `cargo-packager`（Windows NSIS），`winresource` 嵌入 exe 图标 |

---

## 2. 常用命令与质量门（PowerShell）

```powershell
cargo run -p featherkit                       # 调试运行
cargo run -p featherkit --release             # 发布模式运行
.\scripts\check.ps1                           # 一键运行完整质量门（fmt / clippy / test / build --release）
cargo fmt --all                               # 格式化
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                        # 单元测试 + UI 冒烟测试 + i18n 完整性测试
cargo build -p featherkit --release           # 发布构建
```

**质量门（每次提交前全部通过）：** `fmt` 无变更 → `clippy` 零警告 → `test` 全绿 → `build --release` 成功 →
涉及 UI 的改动需实际运行或在离屏渲染下检查**亮色与暗色**、**窄窗口与宽窗口**表现。

> PowerShell 注意：不要用 `&&`；用 `;` 分隔并检查 `$LASTEXITCODE`。cargo 输出到 stderr 时 PowerShell 可能显示
> `NativeCommandError`，以 `Finished`/`error[...]` 文本和退出码为准。

---

## 3. 目录结构

```
FeatherKit/
├─ AGENTS.md                  # 本文件
├─ README.md
├─ CHANGELOG.md
├─ THIRD-PARTY-NOTICES.md
├─ Cargo.toml                 # workspace（members = crates/*，exclude = ref）
├─ rustfmt.toml               # max_width = 100, edition = "2024"
├─ assets/icons/              # 应用图标（128/256/512 png、icon.ico）
├─ scripts/check.ps1          # 质量门脚本
├─ locales/
│  ├─ en-US/{app,tools}.ftl   # 源语言（回退语言）
│  └─ zh-CN/{app,tools}.ftl
├─ crates/
│  ├─ featherkit-core/        # 纯逻辑，无 cpui 依赖
│  │  └─ src/
│  │     ├─ lib.rs, error.rs, detect.rs
│  │     ├─ convert/          # json_yaml, timestamp, number_base, cron
│  │     ├─ encode/           # base64, base64_image, url, html, gzip, jwt, qr, escape
│  │     ├─ format/           # json, sql, xml
│  │     ├─ generate/         # hash, uuid, lorem, password
│  │     ├─ graphic/          # color
│  │     ├─ testers/          # regex, jsonpath
│  │     └─ text/             # utils, diff, list_compare, markdown
│  └─ featherkit/             # CPUI 界面（lib + 瘦 bin）
│     ├─ build.rs             # Windows 下嵌入 exe 图标（winresource）
│     ├─ src/
│     │  ├─ main.rs, lib.rs, app.rs, actions.rs, i18n.rs, settings.rs, theme.rs, registry.rs
│     │  ├─ shell/            # titlebar, window_chrome, sidebar, header, home, welcome, settings_page, dialogs
│     │  ├─ widgets/          # accent_picker, page, option_row, io_panel, fit, copy, send_to, job, tool_card, search_trigger
│     │  └─ tools/            # mod.rs（Tool trait + create()）及各工具模块
│     └─ tests/
│        ├─ smoke.rs          # Offscreen 冒烟测试（+ 可选 FEATHERKIT_SCREENSHOTS=1 截图）
│        └─ i18n.rs           # translations().check() 为空
└─ ref/                       # 只读参考：DevToys、CPUI v0.1.3 源码
```

---

## 4. 架构约束

- **单一 App 状态与懒加载**：根状态在 `crates/featherkit/src/app.rs`（`FeatherKit`），工具通过 `tools::create(id)` 懒加载并缓存，切换页面保留状态。
- **工具接口**：所有工具实现 `crates/featherkit/src/tools/mod.rs` 中的 `Tool` trait（`ui`、`receive`、`files_dropped`、`output_text`）。
- **即时模式计算纪律**：`ui()` 每帧可能运行两次。**只在输入或选项 `changed()` 时**置 `dirty = true`，
  在本帧末尾 `if self.dirty { self.recompute(); self.dirty = false; }`；禁止每帧重算。
  大输入（> 256 KB）或文件哈希等耗时任务用 `widgets::job::{Job, ProgressJob}`（线程 + `mpsc` + `ui.waker()`）。
- **页面隔离**：绘制工具时包一层 `ui.key(("tool", id), |ui| …)`，避免不同工具同位置控件共享焦点/光标状态。
- **弹窗 key**：对话框/文件对话框 key 必须带工具前缀，如 `("base64", "open")`。

---

## 5. 新增一个工具的标准流程（Recipe）

1. **core**：在 `featherkit-core/src/<category>/<tool>.rs` 写纯函数（输入 `&str`/选项结构体 → `CoreResult<_>`），
   在同文件 `#[cfg(test)] mod tests` 覆盖正常、空输入、非法输入与边界情况（Unicode/超长/换行）。
2. **registry**：在 `crates/featherkit/src/registry.rs` 的 `ToolId` 枚举与 `TOOLS` 表中注册（category、`IconName`、i18n key、搜索关键词）。
3. **i18n**：在 `locales/en-US/tools.ftl` 与 `locales/zh-CN/tools.ftl` **同时**添加：
   `tool-<key> = 名称`、`    .desc = 一句话描述`，以及工具内部文案 `<key>-xxx`。
4. **UI**：新建 `crates/featherkit/src/tools/<tool>.rs`，实现 `Tool`；在 `tools::create()` 中加分支。
   布局优先复用 `widgets` 构件（简单选项用 `toolbar` + `inline_field`/`toggle`，多项配置用 `group` + `option_row`，输入/输出区 `io_split`）。
5. **detect**（可选）：在 `featherkit-core/src/detect.rs` 增加识别规则与测试。
6. 运行 `.\scripts\check.ps1`；冒烟测试会自动覆盖新工具（它遍历 `TOOLS`）。

---

## 6. CPUI 0.1.3 速查（已在源码中核对）

```rust
use cpui::{App, Options, Ui, IconName, Theme, Color, BaseColor, Appearance, Sizing, Style, FileDialog, Bitmap, Key, Keymap, Locale};
// 运行
cpui::run(Options::new("FeatherKit").size(1200, 780).min_size(860, 560).themes(light, dark).keymap(km).icon(bmp), app)
// 容器
ui.row()/column()/flow()/grid(min_w)/grid_cols(n)/scroll()/stack()/card()/container(style)
   .w(..)/.h(..)/.w_fill()/.h_fill()/.fill()/.min_w/.max_w/.p/.px/.py/.gap/.items_center()/.items_stretch()/.justify_between()
   .bg(c)/.bg_muted()/.bg_surface()/.bordered()/.border(w,c)/.rounded_md()/.rounded_lg()/.shadow_sm()
   .hover(|s| s.bg(..))/.active(|s| ..)  .text_sm()/.muted()  .children(|ui| { … })  .children_with_response(|ui| { … })
ui.resizable(&mut w).min(200).max(360).first(|ui| {…}).second(|ui| {…});
ui.spacer(); ui.separator();
// 文本
ui.title(x); ui.heading(x); ui.text(x).muted().text_sm().mono().font_medium().selectable().truncate();
ui.rich_text::<()>(|t| { t.text(".."); t.bold(".."); t.code(".."); });
// 输入
ui.text_input(&mut s).placeholder(..).icon(IconName::Search).clearable().small().password().read_only().autofocus()
ui.textarea(&mut s).multiline(rows).read_only()          // 注意：行数固定，无 .h()；字体固定为 UI 字体
ui.number_input(&mut n, 0..=64).step(1); ui.slider(&mut v, 0.0..=1.0);
ui.select(&mut v, &[(v1, "A"), (v2, "B")]); ui.combobox(&mut v, &opts).placeholder(..);
ui.tabs(&mut v, &opts).line(); ui.toggle_group(&mut opt_v).children(|g| { g.item(V::A, "A").icon(IconName::X); });
ui.switch(&mut b, label); ui.checkbox(&mut b, label); ui.radio(&mut v, value, label);
ui.color_picker(&mut color).alpha().presets(&[..]);
// 按钮
ui.button(x).primary()/.outline()/.ghost()/.danger()/.link()/.small()/.icon(IconName::Copy).loading(b).tooltip(..).disabled(b).clicked()
// 导航与数据
ui.sidebar_label(x); ui.sidebar_item(&mut page, value, x).icon(IconName::Home).badge(n);
ui.table(&cols, n).selected(&mut sel).show(|row, i| { row.text(..); });  ui.list(n).row_height(28).show(|ui, i| {..});
ui.tree(&mut sel).children(|t| { t.item(v, "label").icon(..).children(|t| {..}); });
ui.collapsible(title).default_open(true).children(|ui| {..}); ui.accordion().children(|a| { a.item(t).children(|ui| {..}); });
// 反馈与弹层
ui.alert(x).title(..).danger()/.success()/.warning(); ui.badge(x).success(); ui.kbd("Ctrl K"); ui.spinner(); ui.progress(f);
ui.empty(title).icon(..).description(..).children(|ui| {..});
ui.toast(x).success().description(..);  ui.open_dialog(key); ui.dialog(key).title(..).children(|ui| {..});
ui.alert_dialog(key, title).description(..).confirm(..).danger().confirmed();
let r = ui.button("…").response(); ui.popover(&r).children(|ui| {..}); ui.dropdown_menu(&r).children(|ui| { ui.menu_item("..").icon(..); });
// 系统
ui.theme(); ui.set_themes(l, d); ui.set_appearance(a); ui.set_language("zh-CN"); ui.set_title(..);
ui.copy_text(s); ui.clipboard_text(); ui.window_size(); ui.available_width(); ui.dropped_files(); ui.files_hovering();
ui.show_file_dialog(key, FileDialog::open_file().filter("JSON", &["json"])); ui.file_dialog_result(key);
ui.focus(&resp); ui.key(k, |ui| ..); ui.waker(); ui.request_repaint(); ui.set_always_on_top(b); ui.image(&bitmap).size(w,h);
Bitmap::from_rgba(w, h, rgba) / Bitmap::from_png(bytes) / Bitmap::from_jpeg(bytes)
cpui::t!("id", count = n); cpui::i18n::Message::new(dynamic_static_id)  // 动态 id 用 Message
```

## 7. CPUI 易错点（踩坑清单）

1. 链式调用借用 `ui`：**先** `let t = ui.theme();` 再开始链。
2. 控件在语句结束或读取结果时才放置；需要多次使用结果时 `let r = ui.button(..).response();`。
3. 只声明控件的闭包必须是块体：`|ui| { ui.text("…"); }`；`match` 分支声明不同控件同理。
4. `ui()` 一帧可能跑两次；交互结果（`clicked/changed`）只在第一次报告。不要在 `ui()` 中做与交互无关的累加/IO。
5. `w_fill()/h_fill()` 只分配父容器**已有**的空间：从窗口到该节点的每一级祖先都要有 fill 或固定尺寸。
6. `scroll()` 沿滚动方向必须给 `h_fill()`、`h(..)` 或 `max_h(..)`，否则高度为 0。
7. `row()` 默认把子项垂直居中；需要顶部对齐用 `.items_start()`，等高用 `.items_stretch()`。
8. 动态增删的列表项必须 `ui.key(stable_id, |ui| …)`。
9. 剪贴板只在用户操作时读取（粘贴按钮、启动时一次检测），**禁止每帧读**。
10. 被借用的字段：先拷贝到局部变量绑定控件，结束后写回。
11. `textarea` 没有高度 API，只能 `.multiline(rows)`；`io_split` 已自动让文本框填满可视区，自定义布局用 `widgets::fit_rows(ui, key, panels, min, |ui, rows| …)`（按上一帧实测几何收敛行数），不要手写像素预留。
12. 文本输入无法使用等宽字体；需要等宽展示（如十六进制、对齐表格）时用只读 `ui.text(..).mono().selectable()` 放在 `scroll()` 卡片里。
13. 文件对话框非阻塞：本帧 `show_file_dialog`，之后某帧 `file_dialog_result` 才返回结果，取消则永远无结果。
14. `select/tabs/combobox` 的值类型要求 `PartialEq + Clone`；工具内选项枚举一律 `#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]`。

---

## 8. UI 设计规范（简约 · 现代 · 易用）

- **布局**：默认无边框自定义标题栏（支持在设置中切换回系统边框）+ 左侧可调宽/可折叠侧边栏（展开 208–320，默认 248；折叠 56；分类可折叠并持久化，收藏过的工具只在“收藏”里高亮）+ 右侧内容区（页头 + 可滚动正文，左右内边距 24、区块间距 20、控件间距 8/12）。**搜索只有一个可见入口**：无边框模式下是标题栏居中的 `widgets::search_trigger`，系统边框模式下移到侧边栏顶部（折叠时为图标按钮），均打开 `Ctrl+K` 快速搜索；首页与侧边栏不再另放搜索框。主页首屏 = 剪贴板条（未检测 / 已识别两态同一外框）+ 最近使用（单行）+ 收藏 + 分类网格，不重复品牌大标题。
- **主题**：只用主题 token（`background / surface / muted / border / accent / danger / success / warning …`），
  需要中间色用 `Color::mix`，**禁止硬编码颜色**（唯一例外：`theme.rs` 中的强调色预设与颜色工具预设）。默认 `BaseColor::Zinc`、
  强调色 `Blue`（`#2563EB`）、圆角 `with_radius(8.0)`、字号 14；支持紧凑模式 `compact()`。
- **层次**：页头标题 `ui.heading`（工具/设置页头 = 40px 强调色图标块 + 标题 + 一行描述 + 右侧 `toggle` 操作）；
  区块标题统一 `widgets::block_title`（`text_sm + font_semibold + muted`，输入/输出面板标题同款）；说明文字 `.text_sm().muted()`；
  卡片 = `bg_surface().bordered().rounded_lg()`，**不用重阴影**（仅在可点击卡片悬浮态使用轻阴影）；**不嵌套边框**（卡片里不再放带框的只读输入框）。
- **强调色纪律**：每屏最多一个实心 `primary` 主操作（生成、开始使用、检测横幅首选项）；“已收藏/已置顶/当前项”等状态用
  `ui.toggle(..)` 的按下态或默认 Secondary 按钮表达，不用实心强调色。
- **配置项**：只有 1–3 个简单选项（模式/缩进/开关）的工具用 `widgets::toolbar`：左侧 `tabs` 分段、`inline_field`（图标+小号标签+控件）、
  布尔值用 `ui.toggle(..).icon(..).outline()`，描述放 `tooltip`；右侧放状态与 `send_to_menu`（“发送到…”）。模式切换分两种：**分段控件**（默认 `tabs`）只改变同一布局的处理方式（编码/解码、方向、粒度），
  标签保持一两个词，方向等细节放 `tooltip`；**下划线标签**（`tabs().line()`）切换到不同的布局或子页面（JWT 解码/生成、哈希文本/文件、结果视图）。选项更多时用
  `widgets::group` / `group_section`：一张卡片内多行 `option_row`（左图标 + 标题/描述 + 右侧控件），行间自动细分隔线；工具配置组不加“配置”标题。
- **结果值**（`value_row`）：放进 `group_section`，标签 `text_sm muted` 定宽 + 等宽可选中文本 + 复制图标；空值显示“—”。
- **输入/输出**（`io_split`）：可用宽度 ≥ 840（`WIDE_BREAKPOINT`）时左右并排，否则上下堆叠，文本框自动填满可视高度。面板标题行固定 28 高：标题 + 状态（`IoSpec::stats/validity` → 有效徽标 + `大小 · 行数`）+ 操作；输入面板【粘贴】【打开文件】【清空】，输出面板【复制】【保存】，按钮用 `.ghost().small().icon(..)` 并配 `tooltip`。
- **反馈**：错误用 `ui.alert(..).danger()` 紧贴输出区；复制成功用 `ui.toast(..).success()`；耗时操作按钮 `.loading(true)`。
- **空状态**：无输入时输出区显示占位（placeholder 或 `ui.empty`），不显示错误。
- **图标**：统一用 `IconName`，每个工具一个固定图标（见 `registry.rs`），同类操作同图标（复制=Copy，粘贴=Clipboard，
  清空=Eraser，打开=FileOpen，保存=Save，交换=ArrowLeftRight，收藏=Star，置顶=Pin，设置=Settings）。
- **键盘**：`Ctrl+K` 快速搜索、`Ctrl+,` 打开设置、`Alt+Home` 返回主页、`Ctrl+Shift+C` 复制当前工具输出、`Ctrl+Shift+T` 窗口置顶、`Ctrl+B` 折叠侧边栏；
  按钮通过 `.action(..)` 绑定命令以自动显示快捷键。
- **可访问性**：纯图标按钮必须有 `tooltip`（CPUI 的 `.button(label).icon_only()` 同时作为无障碍标签）。

## 9. i18n 规范

- 源语言 `en-US`（回退语言），必须同时维护 `zh-CN`。文件：`app.ftl`（外壳/设置/通用）与 `tools.ftl`（工具）。
- id 命名：外壳 `app-…`、通用 `common-…`（如 `common-copy`、`common-input`），工具名 `tool-<key>` + `.desc` 属性，
  工具内文案 `<key>-…`（如 `jwt-header`）。
- 动态 id（来自 `ToolMeta`）使用 `crate::i18n::msg(meta.name_id)`；静态 id 用 `cpui::t!`。
- 句子整体翻译，变量用 `{ $name }`，不要拼接片段。语言切换：`ui.set_language(tag)` 并同步 `Settings.language`。

## 10. 代码风格

- `rustfmt`（max_width 100）；`clippy -D warnings`；公开 API 写 `///` 文档注释（英文或中文均可，同一文件保持一致）。
- 不使用 `unwrap()/expect()` 处理用户输入；core 返回 `CoreResult<_>`，UI 把错误显示为 alert。
- 每个文件尽量 < 400 行；工具 UI 文件只写界面与状态，算法放 core。
- 命名：工具 key 用 kebab-case（`json-formatter`），Rust 类型 PascalCase（`JsonFormatterTool`）。

## 11. 测试规范

- core：每个函数都有单测；对随机输出（UUID/密码）测格式与约束而非具体值。
- UI 冒烟测试（`crates/featherkit/tests/smoke.rs`）：用 `FeatherKit::for_test()`（内存设置，不读写磁盘）离屏渲染欢迎页、主页、设置页及 `TOOLS` 中全部工具，覆盖亮/暗、宽/窄与侧边栏展开/折叠。
- i18n 测试：`crates/featherkit/tests/i18n.rs` 验证 `translations().check()` 为空。

## 12. 提交与交付

- 小步提交，提交信息用约定式前缀：`feat(tool-jwt): …`、`fix(shell): …`、`refactor`、`docs`、`test`、`chore`。
- 交付说明中列出：改了什么、如何验证、遗留问题。

## 13. 参考

- CPUI 0.1.3 本地文档与源码：`ref/cpui/docs/`、`ref/cpui/crates/cpui/src/`（以本地 `v0.1.3` 源码为准）
- CPUI 官网：https://cpui.io
