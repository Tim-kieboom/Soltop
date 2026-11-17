use eframe::egui::{self, Align2, Color32, FontId, Sense};
use hardware_scanner::{HardwareInfo, model::Percent};

use crate::app::tabs::{
    PerformanceView, paint_sparkline,
    performance::{Card, MINI_POINTS, history::History},
    utils::{cache_text, ghz_text, percent_text, section_header, stats_ui, uptime_text},
};

const CPU_COLOR: Color32 = Color32::from_rgb(17, 125, 187);
/// Narrowest a per-core tile may get before the grid drops a column.
const CORE_TILE_MIN_WIDTH: f32 = 130.0;
const CORE_TILE_HEIGHT: f32 = 56.0;
const CORE_TILE_SPACING: f32 = 8.0;

impl PerformanceView {
    pub fn cpu_card(&self, info: &HardwareInfo) -> Card {
        Card {
            title: "CPU".into(),
            value: percent_text(info.cpu().total_usage),
            color: CPU_COLOR,
            values: self.cpu_history.recent(MINI_POINTS),
            max: self.cpu_history.max(),
        }
    }

    pub fn push_cpu(&mut self, info: &HardwareInfo) {
        if let Some(usage) = info.cpu().total_usage {
            self.cpu_history.push(usage);
        }

        let cores = &info.cpu().core_usage;
        while self.core_histories.len() < cores.len() {
            self.core_histories.push(History::new(1000, 100.0));
        }
        for (history, usage) in self.core_histories.iter_mut().zip(cores) {
            history.push(*usage);
        }
    }

    /// CPU detail: graph, live and static tiles, cache sizes and per-core tiles.
    pub fn cpu_ui(&self, info: &HardwareInfo, ui: &mut egui::Ui) {
        let cpu = info.cpu();
        let facts = &self.static_info.cpu;
        let name: &str = if facts.name.is_empty() {
            "CPU"
        } else {
            &facts.name
        };
        section_header(ui, "CPU", name);
        self.cpu_history.plot(ui, "plot_cpu", "CPU", CPU_COLOR);

        ui.add_space(8.0);
        stats_ui(
            ui,
            &[
                ("Utilization", percent_text(cpu.total_usage)),
                ("Speed", cpu.frequency.map_or("???".into(), ghz_text)),
                ("Processes", info.processes().len().to_string()),
                ("Up time", cpu.uptime.map_or("???".into(), uptime_text)),
                (
                    "Temperature",
                    cpu.temperature
                        .map_or("???".into(), |t| format!("{:.0}\u{b0}C", t.as_f32())),
                ),
            ],
        );

        ui.add_space(4.0);
        stats_ui(
            ui,
            &[
                (
                    "Base speed",
                    facts.base_clock.map_or("???".into(), ghz_text),
                ),
                ("Max speed", facts.max_clock.map_or("???".into(), ghz_text)),
                (
                    "Cores",
                    facts.physical_cores.map_or("???".into(), |n| n.to_string()),
                ),
                ("Logical processors", facts.logical_cores.to_string()),
            ],
        );

        ui.add_space(4.0);
        stats_ui(
            ui,
            &[
                ("L1 data cache", cache_text(facts.cache.l1_data)),
                (
                    "L1 instruction cache",
                    cache_text(facts.cache.l1_instruction),
                ),
                ("L2 cache", cache_text(facts.cache.l2)),
                ("L3 cache", cache_text(facts.cache.l3)),
            ],
        );

        ui.add_space(12.0);
        ui.strong("Logical processors");
        ui.add_space(4.0);
        self.cores_ui(&cpu.core_usage, ui);
    }

    /// One small live graph per core; the column count adapts to the available width.
    fn cores_ui(&self, cores: &[Percent], ui: &mut egui::Ui) {
        let spacing = CORE_TILE_SPACING;
        let available = ui.available_width();
        let columns =
            (((available + spacing) / (CORE_TILE_MIN_WIDTH + spacing)).floor() as usize).max(1);
        let width = (available - spacing * (columns - 1) as f32) / columns as f32;

        for (row, chunk) in cores.chunks(columns).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                for (offset, usage) in chunk.iter().enumerate() {
                    let index = row * columns + offset;
                    let values = self
                        .core_histories
                        .get(index)
                        .map(|history| history.recent(MINI_POINTS))
                        .unwrap_or_default();
                    core_tile(ui, width, index, *usage, &values);
                }
            });
        }
    }
}

/// One core: a live graph with the core number top-left and its current load top-right.
fn core_tile(ui: &mut egui::Ui, width: f32, index: usize, usage: Percent, values: &[f64]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, CORE_TILE_HEIGHT), Sense::hover());

    let title_color = ui.visuals().strong_text_color();
    let label_color = ui.visuals().weak_text_color();

    let painter = ui.painter();
    paint_sparkline(painter, rect, values, 100.0, CPU_COLOR);
    painter.text(
        rect.left_top() + egui::vec2(6.0, 4.0),
        Align2::LEFT_TOP,
        format!("Core {index}"),
        FontId::proportional(11.0),
        label_color,
    );
    painter.text(
        rect.right_top() + egui::vec2(-6.0, 4.0),
        Align2::RIGHT_TOP,
        format!("{:.0}%", usage.as_f32()),
        FontId::proportional(12.0),
        title_color,
    );
}
