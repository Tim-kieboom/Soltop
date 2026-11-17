use eframe::egui;
use hardware_scanner::model::{Bytes, Mhz, Percent};

/// A clock as "3.40 GHz".
pub(super) fn ghz_text(clock: Mhz) -> String {
    format!("{:.2} GHz", clock.as_u64() as f32 / 1000.0)
}

/// Binary units, as the kernel reports cache sizes ("32 KB", "32 MB").
pub(super) fn cache_text(size: Option<Bytes>) -> String {
    let Some(size) = size else {
        return "???".into();
    };
    let bytes = size.as_u64();
    if bytes >= 1024 * 1024 {
        format!("{:.0} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", bytes / 1024)
    }
}

/// "d:hh:mm:ss", like Task Manager's Up time.
pub(super) fn uptime_text(uptime: std::time::Duration) -> String {
    let secs = uptime.as_secs();
    format!(
        "{}:{:02}:{:02}:{:02}",
        secs / 86_400,
        secs % 86_400 / 3_600,
        secs % 3_600 / 60,
        secs % 60
    )
}

/// "37%", or `???%` when unknown.
pub(super) fn percent_text(usage: Option<Percent>) -> String {
    usage.map_or("???%".into(), |usage| format!("{:.0}%", usage.as_f32()))
}

/// Large title on the left, current value on the right (Task Manager style).
pub(super) fn section_header(ui: &mut egui::Ui, title: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.heading(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.heading(value);
        });
    });
}

/// A row of "small label over big value" tiles.
pub(super) fn stats_ui(ui: &mut egui::Ui, stats: &[(&str, String)]) {
    ui.horizontal_wrapped(|ui| {
        for (label, value) in stats {
            ui.vertical(|ui| {
                ui.small(*label);
                ui.heading(value);
            });
            ui.add_space(24.0);
        }
    });
}
