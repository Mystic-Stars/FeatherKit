//! IPv4 and IPv6 CIDR subnet calculator, containment checker, and subnet splitter.

use cpui::{IconName, TableColumn, Ui, t};
use featherkit_core::convert::ip_cidr::{
    CidrInfo, IpClass, SubnetRow, cidr_contains, parse_cidr, split_subnets,
};

use crate::i18n;
use crate::tools::{Tool, ToolCx};
use crate::widgets as w;

/// UI state for the IP / CIDR Calculator tool.
pub struct IpCidrTool {
    input: String,
    info: Option<CidrInfo>,
    error: Option<String>,
    test_ip: String,
    contains_result: Option<Result<bool, String>>,
    split_prefix: i64,
    split_rows: Vec<SubnetRow>,
    split_total: String,
    summary_cache: String,
    dirty: bool,
}

impl Default for IpCidrTool {
    fn default() -> Self {
        let mut tool = Self {
            input: "192.168.10.42/24".to_owned(),
            info: None,
            error: None,
            test_ip: "192.168.10.100".to_owned(),
            contains_result: None,
            split_prefix: 26,
            split_rows: Vec::new(),
            split_total: String::new(),
            summary_cache: String::new(),
            dirty: false,
        };
        tool.recompute();
        tool
    }
}

impl IpCidrTool {
    fn recompute(&mut self) {
        self.error = None;
        self.contains_result = None;
        self.split_rows.clear();
        self.split_total.clear();

        if self.input.trim().is_empty() {
            self.info = None;
            self.summary_cache.clear();
            return;
        }
        match parse_cidr(&self.input) {
            Ok(info) => {
                let min_split = i64::from(info.prefix) + 1;
                let max_split = i64::from(info.max_prefix);
                if min_split <= max_split {
                    self.split_prefix = self.split_prefix.clamp(min_split, max_split);
                    if let Ok((rows, total)) = split_subnets(&info, self.split_prefix as u8) {
                        self.split_rows = rows;
                        self.split_total = total;
                    }
                }
                if !self.test_ip.trim().is_empty() {
                    self.contains_result =
                        Some(cidr_contains(&info, &self.test_ip).map_err(|e| e.to_string()));
                }
                self.summary_cache = format_summary(&info);
                self.info = Some(info);
            }
            Err(err) => {
                self.info = None;
                self.summary_cache.clear();
                self.error = Some(err.to_string());
            }
        }
    }
}

fn format_summary(info: &CidrInfo) -> String {
    let mut lines = vec![
        format!("CIDR: {}", info.canonical_cidr),
        format!("Network: {}", info.network),
    ];
    if let Some(bcast) = info.broadcast {
        lines.push(format!("Broadcast: {bcast}"));
    }
    lines.push(format!(
        "Range: {} - {}",
        info.first_usable, info.last_usable
    ));
    lines.push(format!("Mask: {}", info.netmask));
    lines.push(format!("Usable: {}", info.usable_hosts));
    lines.join("\n")
}

fn class_label_id(class: IpClass) -> &'static str {
    match class {
        IpClass::Loopback => "ipcidr-class-loopback",
        IpClass::Private => "ipcidr-class-private",
        IpClass::LinkLocal => "ipcidr-class-link-local",
        IpClass::Cgnat => "ipcidr-class-cgnat",
        IpClass::Documentation => "ipcidr-class-doc",
        IpClass::Multicast => "ipcidr-class-multicast",
        IpClass::Broadcast => "ipcidr-class-broadcast",
        IpClass::Unspecified => "ipcidr-class-unspecified",
        IpClass::UniqueLocal => "ipcidr-class-ula",
        IpClass::Public => "ipcidr-class-public",
    }
}

impl Tool for IpCidrTool {
    fn ui(&mut self, ui: &mut Ui<'_>, _cx: &mut ToolCx<'_>) {
        w::section(ui, t!("ipcidr-input"), |ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(&mut self.input)
                    .placeholder(t!("ipcidr-input-placeholder"))
                    .clearable()
                    .w_fill()
                    .changed()
                {
                    self.dirty = true;
                }
                for preset in ["192.168.1.0/24", "10.0.0.0/16", "2001:db8::/64"] {
                    if ui.button(preset).outline().small().clicked() {
                        self.input = preset.to_owned();
                        self.dirty = true;
                    }
                }
            });
        });

        if let Some(ref err) = self.error {
            ui.alert(err).title(t!("common-error")).danger();
        }

        if let Some(ref info) = self.info {
            let version_tag = if info.is_ipv6 { "IPv6" } else { "IPv4" };
            ui.flow().w_fill().gap(8).items_center().children(|ui| {
                ui.badge(version_tag).primary();
                ui.badge(format!("/{}", info.prefix));
                ui.badge(i18n::msg(class_label_id(info.class))).success();
            });

            let range = format!("{} – {}", info.first_usable, info.last_usable);
            w::group_section(ui, t!("ipcidr-overview"), |ui| {
                w::value_row(ui, t!("ipcidr-canonical"), &info.canonical_cidr);
                w::value_row(ui, t!("ipcidr-network"), &info.network.to_string());
                if let Some(bcast) = info.broadcast {
                    w::value_row(ui, t!("ipcidr-broadcast"), &bcast.to_string());
                }
                w::value_row(ui, t!("ipcidr-usable-range"), &range);
                w::value_row(ui, t!("ipcidr-netmask"), &info.netmask);
                if let Some(ref wild) = info.wildcard {
                    w::value_row(ui, t!("ipcidr-wildcard"), wild);
                }
                w::value_row(ui, t!("ipcidr-usable"), &info.usable_hosts);
                w::value_row(ui, t!("ipcidr-total"), &info.total_addresses);
                w::value_row(ui, t!("ipcidr-integer"), &info.ip_integer);
                if let Some(ref bin_ip) = info.binary_ip {
                    w::value_row(ui, t!("ipcidr-binary-ip"), bin_ip);
                }
                if let Some(ref bin_mask) = info.binary_mask {
                    w::value_row(ui, t!("ipcidr-binary-mask"), bin_mask);
                }
            });

            // IP containment tester
            w::section(ui, t!("ipcidr-contains-section"), |ui| {
                ui.row().w_fill().gap(8).items_center().children(|ui| {
                    if ui
                        .text_input(&mut self.test_ip)
                        .placeholder(t!("ipcidr-contains-placeholder"))
                        .clearable()
                        .w_fill()
                        .changed()
                    {
                        self.dirty = true;
                    }
                    match &self.contains_result {
                        Some(Ok(true)) => {
                            ui.badge(t!("ipcidr-contains-yes"))
                                .success()
                                .icon(IconName::Check);
                        }
                        Some(Ok(false)) => {
                            ui.badge(t!("ipcidr-contains-no"))
                                .danger()
                                .icon(IconName::Close);
                        }
                        Some(Err(_)) => {
                            ui.badge(t!("common-invalid"))
                                .warning()
                                .icon(IconName::Error);
                        }
                        None => {}
                    }
                });
            });

            // Subnet splitter
            if info.prefix < info.max_prefix {
                let min_p = i64::from(info.prefix) + 1;
                let max_p = i64::from(info.max_prefix);
                w::section(ui, t!("ipcidr-split-section"), |ui| {
                    ui.row().w_fill().gap(12).items_center().children(|ui| {
                        w::inline_field(ui, IconName::GitBranch, t!("ipcidr-split-prefix"), |ui| {
                            if ui
                                .number_input(&mut self.split_prefix, min_p..=max_p)
                                .step(1)
                                .w(90)
                                .changed()
                            {
                                self.dirty = true;
                            }
                        });
                        if !self.split_rows.is_empty() {
                            ui.text(t!(
                                "ipcidr-split-summary",
                                total = self.split_total.as_str(),
                                shown = self.split_rows.len()
                            ))
                            .text_sm()
                            .muted();
                            ui.spacer();
                            let all_cidrs: String = self
                                .split_rows
                                .iter()
                                .map(|r| r.cidr.as_str())
                                .collect::<Vec<_>>()
                                .join("\n");
                            if ui
                                .button(t!("common-copy-all"))
                                .ghost()
                                .small()
                                .icon(IconName::Copy)
                                .clicked()
                            {
                                ui.copy_text(&all_cidrs);
                                ui.toast(t!("common-copied")).success();
                            }
                        }
                    });

                    if !self.split_rows.is_empty() {
                        let c1 = t!("ipcidr-col-cidr").to_string();
                        let c2 = t!("ipcidr-col-range").to_string();
                        let c3 = t!("ipcidr-col-broadcast").to_string();
                        let cols = [
                            TableColumn::new(&c1).w(180),
                            TableColumn::new(&c2).w_fill(),
                            TableColumn::new(&c3).w(150),
                        ];
                        let h = (self.split_rows.len() as f32 * 30.0 + 36.0).clamp(96.0, 280.0);
                        ui.table(&cols, self.split_rows.len()).h(h).show(|row, i| {
                            let item = &self.split_rows[i];
                            row.text(&item.cidr).mono();
                            row.text(&item.range).mono();
                            row.text(&item.broadcast).mono();
                        });
                    }
                });
            }
        }

        if self.dirty {
            self.recompute();
            self.dirty = false;
        }
    }

    fn receive(&mut self, text: &str) {
        self.input = text.trim().to_owned();
        self.dirty = true;
    }

    fn output_text(&self) -> Option<&str> {
        (!self.summary_cache.is_empty()).then_some(self.summary_cache.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_summary_is_populated() {
        let tool = IpCidrTool::default();
        assert!(tool.output_text().unwrap().contains("192.168.10.0/24"));
    }
}
