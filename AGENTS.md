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
3. **先查 API，再写代码。** CPUI 版本锁定为 **`=0.2.1`**。以 Cargo 对应版本的源码和 [0.2.1 文档](https://docs.rs/cpui/0.2.1/cpui/) 为准。
   - 用 `cargo metadata --format-version 1 --locked` 找到 `packages` 中 `cpui` 的 `manifest_path`，同级的 `src/ui/` 和 `examples/` 有控件源码与示例。
   - 本地 `ref/cpui` 仍为 v0.1.3，只用于历史对照。迁移时查阅[对应版本的变更记录](https://github.com/DEEIX-AI/cpui/blob/v0.2.1/CHANGELOG.md)。
4. **用户可见文本全部走 i18n。** 禁止在 UI 代码里硬编码中文或英文字符串（日志、调试输出、技术符号如 `JSON`/`SHA-256` 除外）。
   `locales/en-US/` 与 `locales/zh-CN/` 必须同步增删，测试 `translations_are_complete` 必须通过。
5. **每次改动必须通过质量门**（见 §2），并在交付说明里写明跑了哪些命令、结果如何。
6. **`ref/` 只读。** 那里是参考源码（DevToys、CPUI），不参与构建，不得修改、不得被 workspace 引用。
7. **保持轻量。** 新增依赖前先问：标准库或已有依赖能否解决？优先 `default-features = false`；
   禁止 tokio/async 运行时、WebView、Electron 式方案、巨型依赖（如 `image` 全特性）。
8. **不要提交密钥/个人路径**；完成独立且已验证的改动后可自行选择合适的时机本地 `git commit`，但不要在用户未要求时 `git push`。

---

## 1. 技术栈

| 项 | 选择 |
|---|---|
| 语言 | Rust，edition 2024，`rust-version = "1.89"` |
| UI | `cpui = { version = "=0.2.1", features = ["png", "jpeg", "i18n"] }`（`IconName` 等由 `cpui` 直接导出） |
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
│     │  ├─ shell/            # titlebar, window_chrome, sidebar, tabs, status_bar, header, home, welcome, settings_page, dialogs
│     │  ├─ widgets/          # page, option_row, io_panel, fit, copy, send_to, job, modal, search_trigger
│     │  └─ tools/            # mod.rs（Tool trait + create()）及各工具模块
│     └─ tests/
│        ├─ smoke.rs          # Offscreen 冒烟测试（+ FEATHERKIT_SCREENSHOTS=1 截图，=all 再截全部工具）
│        ├─ interaction.rs    # Offscreen 交互测试（模态面板、标签页、侧栏拖动；固定时钟）
│        └─ i18n.rs           # translations().check() 为空
└─ ref/                       # 只读参考：DevToys、CPUI v0.1.3 源码、Winc（界面与配色的参照）
```

---

## 4. 架构约束

- **单一 App 状态与懒加载**：根状态在 `crates/featherkit/src/app.rs`（`FeatherKit`），工具通过 `tools::create(id)` 懒加载并缓存，切换页面保留状态。
- **标签页**：打开过的工具以标签页列在内容卡片顶部（`Settings::open_tabs`，持久化，最多 `MAX_OPEN_TABS` 个）；关闭标签页同时丢弃该工具的状态缓存。
  `Page` 只有 `Home` 与 `Tool(id)`；设置与快速搜索是模态浮层（`settings_open` / `QuickSearchState::open`），不是页面。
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

## 6. CPUI 0.2.1 速查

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
ui.textarea(&mut s).multiline(rows).mono().read_only(); // 默认自动换行，可加 .no_wrap() 横向滚动
ui.textarea(&mut s).h_fill(); // 父级有确定的可用高度时，也可以用 .h(height)
ui.scroll_metrics(&resp); ui.text_selection(&resp); ui.select_text(&resp, start..end);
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
ui.minimize_window(); ui.set_window_maximized(!ui.window_maximized()); ui.request_close();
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
11. `textarea` 支持 `.multiline(rows)`、`.max_rows(n)`、`.h(..)` 和 `.h_fill()`。显式高度会覆盖自动增长。工具正文位于可滚动容器中，沿用 `io_split` / `widgets::fit_rows` 按可视区分配整行。
12. 多行框原生支持滚轮、触控、滚动条、等宽字体和编辑菜单。复用 `input_panel` / `output_panel`，保留自动换行开关；无需再套滚动容器或每帧重设滚动位置。
13. 文件对话框非阻塞，`file_dialog_result` 只返回选中的路径。需要区分取消和不可用时用 `file_dialog_outcome`。
14. `select/tabs/combobox` 的值类型要求 `PartialEq + Clone`；工具内选项枚举一律 `#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]`。
15. `ui.dialog` 固定 512 宽且居中；需要其他尺寸/位置的模态面板用 `widgets::modal`（`ui.overlay(Place::Fill)` + 遮罩 + 卡片，Esc/点外部关闭）。
16. `.overflow_hidden()` 支持圆角裁剪。`Style::radius` 已改为 `Corners`，统一半径仍可用 `.rounded(r)`，分角可用 `.rounded_tl(r)` 等。
17. 过渡（`ui.animate`、弹层淡入）按真实时间推进，每帧最多 1/15 s；离屏测试固定 `ctx.input.time` 或按间隔多画几帧。
18. 0.2 的 `.icon(..)` / `.icon_end(..)` 接受 `impl Into<IconSource>`，直接传 `IconName` 以避免 `.into()` 类型推断歧义。已移除 `Ui::custom` 和 `CustomOptions`，继续遵守 §0 的原生组件约束。
19. 标签中键事件使用 `ui.input().middle_pressed` / `middle_released`。Windows 实时边框切换只对子类化的当前 CPUI 窗口生效，通过 `ui.window_handle()` 获取句柄。

---

## 8. UI 设计规范（参照 Winc：安静、紧凑、层次靠底色而非描边）

> 界面与配色参照同样基于 CPUI 的 Winc 编辑器（`ref/Winc`，只读；`winc-app/src/theme.rs`、`view/settings.rs`、
> `view/workspace/start.rs`）。只借鉴设计（颜色值、尺寸、布局与交互），不复制代码。Winc 是编辑器，FeatherKit 是工具箱：
> 保留了自己的标题栏（品牌 + 居中搜索 + 窗口按钮）和工具页标题，其余按 Winc 的做法。

- **岛式布局**：窗口底色（`theme.background`，比卡片深一档）上浮两张圆角卡片——侧栏卡片与内容卡片（`bg_surface()`，圆角
  `RADIUS_CARD = 10`，四周与卡片间距 `ISLAND_GAP = 6`，**不加描边**）。卡片之上是 40 高的标题栏（直接画在底色上，无边框模式），
  之下是 28 高的状态栏（`shell::status_bar`）。系统边框模式没有标题栏，品牌与搜索入口移到侧栏卡片顶部。
- **侧栏**：默认宽 260（220–360），卡片间的 6px 空隙即拖动条（双击复位；窄窗口时让位给内容）；`Ctrl+B` 整条隐藏（带宽度动画），
  不再有图标栏。分类标题为小号淡色文字 + 右侧箭头，可折叠并持久化；当前项用中性灰（`muted`），**不用强调色**。
  列表滚动使用 `widgets::slim_scroll`：平时隐藏，滚动或悬停右侧 8px 边槽时淡入 4px 半透明滑块（居中贴边、避开卡片圆角）。
- **内容卡片**：顶部 40 高标签栏（`shell::tabs`）——与 Winc 顶栏一致：主页与工具标签均为 26 高无描边胶囊（圆角 8），
  当前标签为 `theme::tab_fill` 实底，其余透明、悬停 `hover_bg`、相邻两枚普通标签间 4px 间距内居中一条 14px 淡竖线（`tab_divider`）；
  圆形 16px 关闭按钮仅在当前或悬停标签上显示（始终预留宽度防文字跳动），支持右键菜单；末标签后紧跟 `+`（打开快速搜索），
  溢出时横向滚轮滚动并将 `+` 与 `⌄` 固定在右端。
  工具页正文（左右 24）顶部是紧凑标题（`ui.heading` + 一行描述 + 收藏切换），不再用 40px 强调色图标块与分隔线。
- **开始页**（主页）：居中一列（最宽 480）：产品名（字号 +13，常规字重）+ 版本；剪贴板识别结果（有结果时才出现）；
  「开始」行（图标 + 文字 + 右侧 `kbd` 快捷键，行高 32、悬停整行淡底）；「最近使用」（右侧「清空」）、「收藏」；都为空时显示「推荐」。
  不再有分类卡片网格（完整目录在侧栏与 `Ctrl+K`）。首次设置同样是居中一列的设置组（语言 / 外观 / 浅色主题 / 深色主题 / 窗口样式）。
- **设置**：`Ctrl+,` 或状态栏齿轮打开的模态卡片（800×580，圆角 12，较深遮罩；`widgets::modal`）。左栏 200 宽、分组底色：搜索框 +
  页面列表；右栏「设置 › 页面」+ 关闭按钮，下面是分组：组标题小号淡色（只重复页面名时省略），组 = `group_bg` 圆角 12 无描边，
  行间内缩细线，**行内不放图标**，名称/说明在左、控件在右。搜索时列出所有页面中匹配的设置项。
- **快速搜索**：模态卡片 560 宽，贴在窗口顶部 56 处（Winc 的快速打开）；结果行 36 高：图标 + 名称 + 淡色描述 + 右侧来源。
- **主题**：内置 Winc 的四套配色——浅色「晴昼」（默认）/「宣纸」，深色「夜航」（默认）/「远山」；设置里分别选浅色主题与深色主题，
  外观模式（跟随系统/浅色/深色）决定用哪一套。每套只定义基本色，其余按统一比例混出（`theme.rs::build`）。
  字号默认 13（12–18），控件高 28/24/34、行高 28、圆角 4/6/10；`compact()` 仍可用。
  只用主题 token 与 `theme.rs` 的派生函数（`group_bg / hover_bg / text_dim / tab_fill / tab_divider / scrollbar / scrollbar_active / accent_line / ink`），
  **禁止硬编码颜色**（唯一例外：`theme.rs` 的配色表与颜色工具的用户数据色）。
- **层次**：没有描边的卡片与分组靠底色区分（卡片 `surface`，分组/面板 `theme::group_bg`，选中 `muted`，悬停 `theme::hover_bg`）；
  区块标题 `widgets::block_title`（`text_sm + font_medium + muted`），分组标题 `widgets::group_caption`（`text_sm` + `text_dim`）；
  说明文字 `.text_sm().muted()`，更次要的提示用 `theme::text_dim`。工具内的预览/结果面板 = `bg(group_bg).rounded(RADIUS_PANEL)`；
  文本框与表格保留自身的细边。**不用重阴影**：只有浮层（设置、快速搜索）带投影与极淡的边。
- **强调色纪律**：强调色只用于每屏最多一个实心主操作、开关/勾选的开启态与当前标签的淡色底；“已收藏/已置顶/当前项”等状态用
  `ui.toggle(..)` 的按下态（中性灰）表达。深色主题里细线、图标与链接用 `theme::accent_line`（更亮），整块铺色用 `accent`。
- **状态栏**：左侧面包屑 `FeatherKit › 分类 › 工具`；右侧当前输出的 `大小 · 行数`、更新提示、窗口置顶、外观切换（跟随系统→浅色→深色）、设置。
- **配置项**：只有 1–3 个简单选项（模式/缩进/开关）的工具用 `widgets::toolbar`：左侧 `tabs` 分段、`inline_field`（图标+小号标签+控件）、
  布尔值用 `ui.toggle(..).icon(..).outline()`，描述放 `tooltip`；右侧放状态与 `send_to_menu`（“发送到…”）。模式切换分两种：**分段控件**（默认 `tabs`）只改变同一布局的处理方式（编码/解码、方向、粒度），
  标签保持一两个词，方向等细节放 `tooltip`；**下划线标签**（`tabs().line()`）切换到不同的布局或子页面（JWT 解码/生成、哈希文本/文件、结果视图）。选项更多时用
  `widgets::group` / `group_section`：一块分组底色内多行 `option_row`（左侧小号淡色图标 + 名称/说明 + 右侧控件），行间自动内缩细线；工具配置组不加“配置”标题。
- **结果值**（`value_row`）：放进 `group_section`，标签 `text_sm muted` 定宽 + 等宽可选中文本 + 复制图标；空值显示“—”。
- **输入/输出**（`io_split`）：可用宽度 ≥ 840（`WIDE_BREAKPOINT`）时左右并排，否则上下堆叠，文本框自动填满可视高度。面板标题行固定 28 高：标题 + 状态（`IoSpec::stats/validity` → 有效徽标 + `大小 · 行数`）+ 操作；输入面板【粘贴】【打开文件】【清空】，输出面板【复制】【保存】，按钮用 `.ghost().small().icon(..)` 并配 `tooltip`。
- **反馈**：错误用 `ui.alert(..).danger()` 紧贴输出区；复制成功用 `ui.toast(..).success()`；耗时操作按钮 `.loading(true)`。
- **空状态**：无输入时输出区显示占位（placeholder 或 `ui.empty`），不显示错误。
- **图标**：统一用 `IconName`，每个工具一个固定图标（见 `registry.rs`），同类操作同图标（复制=Copy，粘贴=Clipboard，
  清空=Eraser，打开=FileOpen，保存=Save，交换=ArrowLeftRight，收藏=Star，置顶=Pin，设置=Settings）。
- **键盘**：`Ctrl+K` 快速搜索、`Ctrl+,` 设置、`Alt+Home` 主页、`Ctrl+W` 关闭标签页、`Ctrl+Tab` / `Ctrl+Shift+Tab` 切换标签页、
  `Ctrl+Shift+C` 复制当前工具输出、`Ctrl+Shift+T` 窗口置顶、`Ctrl+B` 显示/隐藏侧栏；按钮通过 `.action(..)` 绑定命令以自动显示快捷键。
- **可访问性**：纯图标按钮必须有 `tooltip`（CPUI 的 `.button(label).icon_only()` 同时作为无障碍标签）。
  注意：容器里的图标若带 `.tooltip(..)` 会成为可交互控件并抢走点击——可点击的自绘容器内不要给图标加 tooltip，需要提示时改用原生按钮/切换。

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
- UI 冒烟测试（`crates/featherkit/tests/smoke.rs`）：用 `FeatherKit::for_test()`（内存设置，不读写磁盘）离屏渲染首次设置、开始页、设置面板的每一页、快速搜索及 `TOOLS` 中全部工具，覆盖亮/暗、宽/窄与侧边栏显示/隐藏。
  截图：`FEATHERKIT_SCREENSHOTS=1`（`=all` 另截全部工具到 `target/screenshots/tools/`）；过渡动画按真实时间推进，截图前按 70ms 间隔多画几帧。
- 交互测试（`crates/featherkit/tests/interaction.rs`）：通过 `ctx.input`（指针、按键、快捷键）驱动，并固定 `ctx.input.time` 让动画可复现。
- Winc 参考截图（可选，耗时较长）：在 `ref/Winc` 下运行
  `CARGO_TARGET_DIR=<repo>/target/winc-ref WINC_SNAPSHOT_DIR=<repo>/target/winc-shots cargo test -p winc-app --release --locked -- --ignored snapshot_`，不修改 `ref/`。
- i18n 测试：`crates/featherkit/tests/i18n.rs` 验证 `translations().check()` 为空。

## 12. 提交与交付

- Agent 在完成独立、明确且已通过质量门的改动后，可自行选择合适的时机执行本地 `git commit`（仅暂存本次相关文件，避免混入无关工作区改动）；`git push` 仍需用户明确要求。
- 小步提交，提交信息用约定式前缀：`feat(tool-jwt): …`、`fix(shell): …`、`refactor`、`docs`、`test`、`chore`。
- 交付说明中列出：改了什么、如何验证、遗留问题。

## 13. 参考

- [CPUI 0.2.1 文档与源码](https://docs.rs/cpui/0.2.1/cpui/) 和 [版本变更记录](https://github.com/DEEIX-AI/cpui/blob/v0.2.1/CHANGELOG.md)
- CPUI 官网：https://cpui.io
