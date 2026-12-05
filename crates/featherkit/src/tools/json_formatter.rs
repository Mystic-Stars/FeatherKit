//! JSON Formatter, validator, and native tree browser.

use cpui::{IconName, Ui, t};
use featherkit_core::format::json::{
    JsonIndent, JsonNodeKind, JsonOptions, JsonTreeNode, build_json_tree, format_json, parse_json,
};

use crate::i18n;
use crate::registry::{ToolId, meta};
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

const LARGE_INPUT_THRESHOLD: usize = 256 * 1024;
const MAX_TREE_NODES: usize = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ViewMode {
    #[default]
    Text,
    Tree,
}

struct JsonJobResult {
    output: String,
    tree: Option<(JsonTreeNode, bool)>,
    error: Option<String>,
}

/// UI state for the JSON Formatter tool.
#[derive(Default)]
pub struct JsonFormatterTool {
    indent: JsonIndent,
    sort_keys: bool,
    view: ViewMode,
    input: String,
    output: String,
    tree: Option<(JsonTreeNode, bool)>,
    selected_node: Option<usize>,
    error: Option<String>,
    dirty: bool,
    job: w::Job<JsonJobResult>,
}

impl JsonFormatterTool {
    fn compute_sync(input: &str, opts: JsonOptions, want_tree: bool) -> JsonJobResult {
        if input.trim().is_empty() {
            return JsonJobResult {
                output: String::new(),
                tree: None,
                error: None,
            };
        }
        match format_json(input, opts) {
            Ok(formatted) => {
                let tree = if want_tree {
                    parse_json(&formatted)
                        .ok()
                        .map(|val| build_json_tree(&val, MAX_TREE_NODES))
                } else {
                    None
                };
                JsonJobResult {
                    output: formatted,
                    tree,
                    error: None,
                }
            }
            Err(err) => JsonJobResult {
                output: String::new(),
                tree: None,
                error: Some(err.to_string()),
            },
        }
    }

    fn trigger_recompute(&mut self, ui: &Ui<'_>) {
        let opts = JsonOptions {
            indent: self.indent,
            sort_keys: self.sort_keys,
        };
        let want_tree = self.view == ViewMode::Tree;
        if self.input.len() > LARGE_INPUT_THRESHOLD {
            let input = self.input.clone();
            self.job
                .spawn(ui, move || Self::compute_sync(&input, opts, want_tree));
        } else {
            self.job.cancel();
            let res = Self::compute_sync(&self.input, opts, want_tree);
            self.apply_result(res);
        }
    }

    fn apply_result(&mut self, res: JsonJobResult) {
        self.output = res.output;
        self.tree = res.tree;
        self.error = res.error;
        self.selected_node = None;
    }
}

fn render_tree_node(tree_ui: &mut cpui::TreeUi<'_, '_, usize>, node: &JsonTreeNode, depth: usize) {
    let icon = match node.kind {
        JsonNodeKind::Object => IconName::Braces,
        JsonNodeKind::Array => IconName::Brackets,
        JsonNodeKind::String => IconName::Quote,
        JsonNodeKind::Number => IconName::Hash,
        JsonNodeKind::Bool => IconName::SquareCheck,
        JsonNodeKind::Null => IconName::MinusCircle,
    };
    if node.children.is_empty() {
        tree_ui.item(node.id, &node.label).icon(icon).show();
    } else {
        tree_ui
            .item(node.id, &node.label)
            .icon(icon)
            .default_open(depth < 2)
            .children(|child_ui| {
                for child in &node.children {
                    render_tree_node(child_ui, child, depth + 1);
                }
            });
    }
}

fn find_node_path(node: &JsonTreeNode, target: usize) -> Option<&str> {
    if node.id == target {
        return Some(&node.path);
    }
    for child in &node.children {
        if let Some(p) = find_node_path(child, target) {
            return Some(p);
        }
    }
    None
}

impl Tool for JsonFormatterTool {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ToolCx<'_>) {
        if let Some(res) = self.job.poll() {
            self.apply_result(res);
        }

        w::section(ui, t!("common-config"), |ui| {
            w::option_row(
                ui,
                IconName::Indent,
                t!("common-indent"),
                None::<&str>,
                |ui| {
                    let opts = [
                        (JsonIndent::TwoSpaces, t!("common-indent-2")),
                        (JsonIndent::FourSpaces, t!("common-indent-4")),
                        (JsonIndent::Tab, t!("common-indent-tab")),
                        (JsonIndent::Minify, t!("common-indent-minify")),
                    ];
                    if ui.select(&mut self.indent, &opts).w(150).changed() {
                        self.dirty = true;
                    }
                },
            );
            w::option_row(
                ui,
                IconName::Sort,
                t!("json-sort-keys"),
                Some(t!("json-sort-keys-desc")),
                |ui| {
                    if ui.switch(&mut self.sort_keys, "").changed() {
                        self.dirty = true;
                    }
                },
            );
        });

        // View tabs + cross-tool shortcuts
        ui.row()
            .w_fill()
            .items_center()
            .justify_between()
            .gap(12)
            .children(|ui| {
                let tabs = [
                    (ViewMode::Text, t!("json-view-text")),
                    (ViewMode::Tree, t!("json-view-tree")),
                ];
                if ui.tabs(&mut self.view, &tabs).line().changed()
                    && self.view == ViewMode::Tree
                    && self.tree.is_none()
                    && !self.input.is_empty()
                {
                    self.dirty = true;
                }

                ui.row().gap(8).items_center().children(|ui| {
                    if self.job.running() {
                        ui.spinner();
                    }
                    let has_valid = !self.output.is_empty() && self.error.is_none();
                    let jsonpath_name = i18n::msg(meta(ToolId::JsonPath).name_id).to_string();
                    if ui
                        .button(t!("common-open-in", tool = jsonpath_name))
                        .outline()
                        .small()
                        .icon(IconName::Filter)
                        .disabled(!has_valid)
                        .clicked()
                    {
                        *cx.navigate = Some((ToolId::JsonPath, self.output.clone()));
                    }
                    let yaml_name = i18n::msg(meta(ToolId::JsonYaml).name_id).to_string();
                    if ui
                        .button(t!("common-open-in", tool = yaml_name))
                        .outline()
                        .small()
                        .icon(IconName::ArrowLeftRight)
                        .disabled(!has_valid)
                        .clicked()
                    {
                        *cx.navigate = Some((ToolId::JsonYaml, self.output.clone()));
                    }
                });
            });

        let spec = w::IoSpec::new("json-formatter")
            .save_name("formatted.json")
            .filter("JSON", &["json"])
            .allow_swap(false)
            .reserved_px(400.0);

        match self.view {
            ViewMode::Text => {
                let ev = w::io_split(
                    ui,
                    spec,
                    &mut self.input,
                    &self.output,
                    self.error.as_deref(),
                );
                if ev.input_changed {
                    self.dirty = true;
                }
            }
            ViewMode::Tree => {
                let wide = ui.available_width() >= 840.0;
                let rows = if wide {
                    w::fill_rows(ui, 400.0)
                } else {
                    (w::fill_rows(ui, 400.0) / 2).clamp(6, 16)
                };
                let tree_h = (rows as f32 * ui.theme().font_size * 1.48).max(220.0);
                let mut input_changed = false;

                let draw_tree = |ui: &mut Ui<'_>,
                                 tree: &Option<(JsonTreeNode, bool)>,
                                 selected: &mut Option<usize>,
                                 error: Option<&str>| {
                    ui.column().w_fill().gap(6).children(|ui| {
                        ui.row()
                            .w_fill()
                            .h(24)
                            .items_center()
                            .gap(8)
                            .children(|ui| {
                                ui.text(t!("json-view-tree")).font_semibold();
                                ui.spacer();
                                if let (Some((root, _)), Some(sel)) = (tree, *selected)
                                    && let Some(path) = find_node_path(root, sel)
                                {
                                    ui.badge(path);
                                    w::copy_icon_button(ui, path);
                                }
                            });
                        if let Some((root, truncated)) = tree {
                            if *truncated {
                                ui.alert(t!("json-tree-truncated", limit = MAX_TREE_NODES))
                                    .warning();
                            }
                            ui.scroll()
                                .w_fill()
                                .h(tree_h)
                                .p(8)
                                .bg_surface()
                                .bordered()
                                .rounded_lg()
                                .children(|ui| {
                                    ui.tree(selected).children(|tree_ui| {
                                        render_tree_node(tree_ui, root, 0);
                                    });
                                });
                        } else if let Some(err) = error {
                            ui.alert(err).title(t!("common-error")).danger();
                        } else {
                            ui.column()
                                .w_fill()
                                .h(tree_h)
                                .center()
                                .bg_surface()
                                .bordered()
                                .rounded_lg()
                                .children(|ui| {
                                    ui.empty(t!("json-tree-empty")).icon(IconName::Braces);
                                });
                        }
                    });
                };

                if wide {
                    ui.row().w_fill().gap(12).items_start().children(|ui| {
                        ui.column().w_fill().children(|ui| {
                            input_changed = w::input_panel(
                                ui,
                                &spec,
                                t!("common-input"),
                                &mut self.input,
                                rows,
                            );
                        });
                        ui.column().w_fill().children(|ui| {
                            draw_tree(
                                ui,
                                &self.tree,
                                &mut self.selected_node,
                                self.error.as_deref(),
                            );
                        });
                    });
                } else {
                    ui.column().w_fill().gap(12).children(|ui| {
                        input_changed =
                            w::input_panel(ui, &spec, t!("common-input"), &mut self.input, rows);
                        draw_tree(
                            ui,
                            &self.tree,
                            &mut self.selected_node,
                            self.error.as_deref(),
                        );
                    });
                }

                if input_changed {
                    self.dirty = true;
                }
            }
        }

        if !self.input.is_empty() {
            w::status_badges(ui, Some(self.error.is_none()), &self.output);
        }

        if self.dirty {
            self.trigger_recompute(ui);
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.output.is_empty()).then_some(self.output.as_str())
    }
}
