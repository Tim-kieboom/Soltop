use eframe::egui::{self, Color32};
use hardware_scanner::{HardwareInfo, model::Bytes};

use crate::app::tabs::{
    PerformanceView,
    performance::{Card, MINI_POINTS, degree_text, gib_text, section_header, stats_ui, swap_text},
};
const RAM_COLOR: Color32 = Color32::from_rgb(139, 18, 174);

impl PerformanceView {
    pub fn push_ram(&mut self, info: &HardwareInfo) {
        if let Some(used) = info.ram().used {
            self.ram_history.push(used.to_gib(5));
        }
    }

    pub fn ram_card(&self, info: &HardwareInfo) -> Card {
        let ram = info.ram();
        let value = match (ram.used, ram.total) {
            (Some(used), Some(total)) => format!(
                "{:.1}/{:.1} GiB ({:.0}%)",
                used.to_gib(1).as_f32(),
                total.to_gib(1).as_f32(),
                used.as_u64() as f32 / total.as_u64().max(1) as f32 * 100.0
            ),
            _ => "???".into(),
        };
        Card {
            title: "Memory".into(),
            value,
            color: RAM_COLOR,
            values: self.ram_history.recent(MINI_POINTS),
            max: self.ram_history.max(),
        }
    }

    /// Memory detail: graph, usage tiles and swap.
    pub fn ram_ui(&self, info: &HardwareInfo, ui: &mut egui::Ui) {
        let ram = info.ram();
        let used = ram.used.unwrap_or_default();
        let total = ram.total.unwrap_or_default();
        let available = ram
            .available
            .unwrap_or_else(|| Bytes::new(total.as_u64().saturating_sub(used.as_u64())));

        section_header(ui, "Memory", &gib_text(ram.total));
        self.ram_history.plot(ui, "plot_ram", "RAM", RAM_COLOR);

        ui.add_space(8.0);
        stats_ui(
            ui,
            &[
                ("In use", gib_text(ram.used)),
                ("Available", gib_text(Some(available))),
                ("Cached", gib_text(ram.cached)),
                (
                    "Temperature",
                    ram.temperature.map_or("???".into(), degree_text),
                ),
            ],
        );

        ui.add_space(4.0);
        stats_ui(
            ui,
            &[
                ("Swap in use", swap_text(ram.swap_used, ram.swap_total)),
                ("Total", gib_text(ram.total)),
            ],
        );
    }
}
