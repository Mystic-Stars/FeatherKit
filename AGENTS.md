# AGENTS.md — FeatherKit 开发指南（给 AI Agent 与人类协作者）

> FeatherKit 是一个**轻量化**的开发者工具箱（DevToys 同类产品），用 Rust + [CPUI](https://cpui.io) 构建，
> CPU 渲染、单文件可执行、低内存、秒开。本文件是所有 vibe coding 会话的**最高约束**，开始任何任务前必须通读。
> 路线图与工具规格见 [`docs/PLAN.md`](docs/PLAN.md)。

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
   禁止 tokio/async 运行时、WebView、Electron 式方案、巨型依赖（如 `image` 全特性）。发布版目标：
   exe ≤ 10 MB，空闲内存 ≤ 60 MB，冷启动 ≤ 300 ms。
8. **不要提交密钥/个人路径**；不要在用户未要求时 `git push`。

---

## 1. 技术栈

| 项 | 选择 |
|---|---|
| 语言 | Rust，edition 2024，`rust-version = "1.89"`（本机 1.94 可用） |
| UI | `cpui = { version = "=0.1.3", features = ["png", "jpeg", "i18n"] }`（`IconName` 等由 `cpui` 直接导出） |
| 国际化 | CPUI 内置 Fluent（`cpui::t!`、`cpui::i18n::{Translations, Message}`） |
| 设置持久化 | `serde` + `toml` + `dirs`（`%APPDATA%\FeatherKit\settings.toml`） |
| 工具逻辑 | 见 `docs/PLAN.md` §3 依赖清单（serde_json、base64、sha2、jiff、regex …） |
| 打包 | `cargo-packager`（Windows NSIS / MSI），`winresource` 嵌入 exe 图标 |

---

## 2. 常用命令与质量门（PowerShell）

```powershell
cargo run -p featherkit                       # 调试运行
cargo run -p featherkit --release             # 发布模式运行（体验真实性能）
cargo fmt --all                               # 格式化
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                        # 单元测试 + UI 冒烟测试 + i18n 完整性测试
cargo build -p featherkit --release           # 发布构建，检查体积：target\release\featherkit.exe
```

**质量门（每次提交前全部通过）：** `fmt` 无变更 → `clippy` 零警告 → `test` 全绿 → `build --release` 成功 →
涉及 UI 的改动需实际 `cargo run` 打开窗口，在**亮色与暗色**、**窄窗口（≈900px）与宽窗口**下各看一遍。

> PowerShell 注意：不要用 `&&`；用 `;` 分隔并检查 `$LASTEXITCODE`。cargo 输出到 stderr 时 PowerShell 可能显示
> `NativeCommandError`，以 `Finished`/`error[...]` 文本和退出码为准。

---

## 3. 目录结构

```
FeatherKit/
├─ AGENTS.md                  # 本文件
├─ README.md
├─ Cargo.toml                 # workspace（members = crates/*，exclude = ref）
├─ rustfmt.toml               # max_width = 100, edition = "2024"
├─ .gitignore                 # target/、ref/
├─ assets/icons/              # 应用图标 png/ico
├─ docs/
│  └─ PLAN.md                 # 路线图、工具规格、阶段验收标准
├─ locales/
│  ├─ en-US/{app,tools}.ftl   # 源语言（回退语言）
│  └─ zh-CN/{app,tools}.ftl
├─ crates/
│  ├─ featherkit-core/        # 纯逻辑，无 cpui 依赖
│  │  └─ src/
│  │     ├─ lib.rs
│  │     ├─ error.rs          # CoreError（thiserror 风格手写 enum 即可）
│  │     ├─ detect.rs         # 智能检测：文本 → 候选工具 id 列表
│  │     ├─ convert/          # json_yaml, timestamp, number_base, cron
│  │     ├─ encode/           # base64, base64_image, url, html, gzip, jwt, qr, escape, cert
│  │     ├─ format/           # json, sql, xml
│  │     ├─ generate/         # hash, uuid, lorem, password
│  │     ├─ graphic/          # color
│  │     ├─ test/             # regex, jsonpath   （模块名用 `testers` 避免与 #[cfg(test)] 混淆）
│  │     └─ text/             # case, stats, diff, list_compare, markdown(→ 块结构)
│  └─ featherkit/             # 界面（lib + 瘦 bin，便于集成测试）
│     ├─ build.rs             # Windows 下嵌入 exe 图标（winresource）
│     ├─ src/
│     │  ├─ main.rs           # 仅：windows_subsystem、安装翻译、加载设置、cpui::run
│     │  ├─ lib.rs            # pub mod …; pub use app::FeatherKit;
│     │  ├─ app.rs            # FeatherKit: impl cpui::App（顶层布局、导航、动作）
│     │  ├─ actions.rs        # cpui::actions! 命令 + 默认 Keymap
│     │  ├─ i18n.rs           # translations()（include_str! 所有 ftl）
│     │  ├─ settings.rs       # Settings（serde），load/save，主题构建
│     │  ├─ theme.rs          # 基于 Settings 生成 light/dark Theme，强调色预设
│     │  ├─ registry.rs       # ToolId、Category、ToolMeta、TOOLS 常量表、搜索
│     │  ├─ shell/            # sidebar.rs, header.rs, home.rs, settings_page.rs, detect_banner.rs
│     │  ├─ widgets/          # 组合型构件：page.rs, option_row.rs, io_panel.rs, copy.rs, job.rs, tool_card.rs
│     │  └─ tools/            # 每个工具一个文件：mod.rs（Tool trait + create()）、base64_text.rs …
│     └─ tests/
│        ├─ smoke.rs          # 用 Offscreen + Context 渲染每个页面/工具若干帧，不得 panic
│        └─ i18n.rs           # translations().check() 为空
└─ ref/                       # 只读参考：DevToys 源码、CPUI v0.1.3 源码
```

---

## 4. 架构速览

- **单一 App 状态**：`FeatherKit { settings, page: Page, tools: HashMap<ToolId, Box<dyn Tool>>, search: String, detect: DetectState, sidebar_w: f32, … }`。
- **导航**：`enum Page { Home, Tool(ToolId), Settings }`，侧边栏用 `ui.sidebar_item(&mut self.page, Page::Tool(id), name)` 直接绑定。
- **工具懒加载**：首次打开时 `tools::create(id)` 创建并缓存，切换工具保留状态（与 DevToys 一致）。
- **工具接口**（`crates/featherkit/src/tools/mod.rs`）：

```rust
pub trait Tool {
    /// 绘制工具主体（页头由 shell 统一绘制）。
    fn ui(&mut self, ui: &mut cpui::Ui<'_>, cx: &mut ToolCx<'_>);
    /// 智能检测 / “发送到”时把文本交给工具（默认忽略）。
    fn receive(&mut self, _text: &str) {}
    /// 窗口收到拖放文件时调用（默认忽略）。
    fn files_dropped(&mut self, _paths: &[std::path::PathBuf]) {}
}

pub struct ToolCx<'a> {
    pub settings: &'a crate::settings::Settings,
    /// 工具请求跳转到别的工具并携带文本，例如 JWT → JSON 格式化。
    pub navigate: &'a mut Option<(crate::registry::ToolId, String)>,
}
```

- **即时模式下的计算纪律**：`ui()` 每帧可能运行两次。**只在输入或选项 `changed()` 时**置 `dirty = true`，
  在本帧末尾 `if self.dirty { self.recompute(); self.dirty = false; }`；禁止每帧重算。
  大输入（> 256 KB）或文件哈希等耗时任务用 `widgets::job::Job<T>`（线程 + `mpsc` + `ui.waker()`）。
- **页面隔离**：绘制工具时包一层 `ui.key(("tool", id), |ui| …)`，避免不同工具同位置控件共享焦点/光标状态。
- **弹窗 key**：对话框/文件对话框 key 必须带工具前缀，如 `("base64", "open")`。

---

## 5. 新增一个工具的标准流程（Recipe）

1. **core**：在 `featherkit-core/src/<category>/<tool>.rs` 写纯函数（输入 `&str`/选项结构体 → `Result<String, CoreError>`），
   在同文件 `#[cfg(test)] mod tests` 覆盖：正常、空输入、非法输入、边界（Unicode/超长/换行）。
2. **registry**：在 `ToolId` 枚举与 `TOOLS` 表中注册（category、`IconName`、i18n key、搜索关键词）。
3. **i18n**：在 `locales/en-US/tools.ftl` 与 `locales/zh-CN/tools.ftl` **同时**添加：
   `tool-<key> = 名称`、`    .desc = 一句话描述`，以及工具内部用到的文案 `<key>-xxx`。
4. **UI**：新建 `featherkit/src/tools/<tool>.rs`，实现 `Tool`；在 `tools::create()` 中加分支。
   布局一律使用 `widgets::page` 系列构件（配置区 `section` + `option_row`，输入/输出区 `io_split`）。
5. **detect**（可选）：在 `featherkit-core/src/detect.rs` 增加识别规则与测试。
6. 跑完 §2 质量门；冒烟测试会自动覆盖新工具（它遍历 `TOOLS`）。
7. 在 `docs/PLAN.md` 中把该工具状态勾选为完成。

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
11. `textarea` 没有高度 API，只能 `.multiline(rows)`；用 `widgets::io_panel::fill_rows(ui, reserved_px)` 根据窗口高度计算行数。
12. 文本输入无法使用等宽字体；需要等宽展示（如十六进制、对齐表格）时用只读 `ui.text(..).mono().selectable()` 放在 `scroll()` 卡片里。
13. 文件对话框非阻塞：本帧 `show_file_dialog`，之后某帧 `file_dialog_result` 才返回结果，取消则永远无结果。
14. `select/tabs/combobox` 的值类型要求 `PartialEq + Clone`；工具内选项枚举一律 `#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]`。

---

## 8. UI 设计规范（简约 · 现代 · 易用）

- **布局**：左侧可调宽侧边栏（默认 248，范围 208–320）+ 右侧内容区。内容区 = 页头（标题/描述/操作）+ 可滚动正文。
  正文最大宽度不限，但左右内边距 24、区块间距 20、控件间距 8/12。
- **主题**：只用主题 token（`background / surface / muted / border / accent / danger / success / warning …`），
  需要中间色用 `Color::mix`，**禁止硬编码颜色**（唯一例外：`theme.rs` 中的强调色预设）。默认 `BaseColor::Zinc`、
  强调色 Indigo `#4F46E5`、圆角 `with_radius(8.0)`、字号 14；支持紧凑模式 `compact()`。
- **层次**：页面标题 `ui.title`；区块标题 `ui.text(..).font_semibold()`；说明文字 `.text_sm().muted()`；
  卡片 = `bg_surface().bordered().rounded_lg()`，**不用重阴影**（最多 `shadow_sm`，且仅悬浮态）。
- **配置项**（option_row）：左图标（`muted` 色）+ 标题/描述两行 + 右侧控件，整行为一张浅卡片，多项垂直间距 6。
- **输入/输出**（io_split）：宽度 ≥ 900 时左右并排，否则上下堆叠。每个面板标题行右侧放工具按钮：
  输入面板【粘贴】【打开文件】【清空】，输出面板【复制】【保存】，按钮用 `.ghost().small().icon(..)` 并配 `tooltip`。
- **反馈**：错误用 `ui.alert(..).danger()` 紧贴输出区；复制成功用 `ui.toast(..).success()`；耗时操作按钮 `.loading(true)`。
- **空状态**：无输入时输出区显示占位（placeholder 或 `ui.empty`），不显示错误。
- **图标**：统一用 `IconName`，每个工具一个固定图标（见 `registry.rs`），同类操作同图标（复制=Copy，粘贴=Clipboard，
  清空=Eraser，打开=FileOpen，保存=Save，交换=ArrowLeftRight，收藏=Star，置顶=Pin，设置=Settings）。
- **键盘**：`Ctrl+K` 聚焦搜索，`Ctrl+,` 打开设置，`Ctrl+Shift+C` 复制当前工具输出，`Esc` 清空搜索；
  按钮通过 `.action(..)` 绑定命令以自动显示快捷键。
- **可访问性**：纯图标按钮必须有 `tooltip` 与 `aria_label`。

## 9. i18n 规范

- 源语言 `en-US`（回退语言），必须同时维护 `zh-CN`。文件：`app.ftl`（外壳/设置/通用）与 `tools.ftl`（工具）。
- id 命名：外壳 `app-…`、通用 `common-…`（如 `common-copy`、`common-input`），工具名 `tool-<key>` + `.desc` 属性，
  工具内文案 `<key>-…`（如 `jwt-header`）。
- 动态 id（来自 `ToolMeta`）使用 `cpui::i18n::Message::new(meta.name_id)`；静态 id 用 `cpui::t!`。
- 句子整体翻译，变量用 `{ $name }`，不要拼接片段。语言切换：`ui.set_language(tag)` 并同步 `Settings.language`。

## 10. 代码风格

- `rustfmt`（max_width 100）；`clippy -D warnings`；公开 API 写 `///` 文档注释（英文或中文均可，同一文件保持一致）。
- 不使用 `unwrap()/expect()` 处理用户输入；core 返回 `Result<_, CoreError>`，UI 把错误显示为 alert。
- 每个文件尽量 < 400 行；工具 UI 文件只写界面与状态，算法放 core。
- 命名：工具 key 用 kebab-case（`json-formatter`），Rust 类型 PascalCase（`JsonFormatterTool`）。

## 11. 测试规范

- core：每个函数都有单测；对随机输出（UUID/密码）测格式与约束而非具体值。
- UI 冒烟测试（`crates/featherkit/tests/smoke.rs`）：用 `cpui::{Context, Offscreen, Theme}` 构造 `FeatherKit::for_test()`
  （内存设置，不读写磁盘），对 Home、Settings 及 `TOOLS` 中每个工具各渲染 3 帧，亮/暗主题各一次，不得 panic。
- i18n 测试：`assert_eq!(featherkit::i18n::translations().check(), Vec::<String>::new())`。

## 12. 提交与交付

- 小步提交，提交信息用约定式前缀：`feat(tool-jwt): …`、`fix(shell): …`、`refactor`、`docs`、`test`、`chore`。
- 每完成 `docs/PLAN.md` 中的一个任务，更新其勾选状态，并在交付说明中列出：改了什么、如何验证、遗留问题。

## 13. 参考

- CPUI 文档：`ref/cpui/docs/`（guide / layout / theming / widgets / i18n / distribution），在线：https://cpui.io
- CPUI 组件实况：https://cpui.io/components/ ，图标：https://cpui.io/icons/ （以 0.1.3 源码为准）
- DevToys 参考：`ref/DevToys/src/app/dev/`（外壳：`DevToys.Blazor/Pages/Index.razor`、设置：`BuiltInTools/Settings/SettingsGuiTool.cs`、
  智能检测：`DevToys.Core/Tools/SmartDetectionService.cs`、`DevToys.Blazor/BuiltInDataTypeDetectors/`）。
  注意：DevToys 2.0 的具体工具实现不在此仓库中，工具行为以 `docs/PLAN.md` 规格为准。
