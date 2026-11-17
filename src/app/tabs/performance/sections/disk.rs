use eframe::egui::{self, Color32};
use hardware_scanner::HardwareInfo;

use crate::app::tabs::{
    PerformanceView,
    performance::{
        Card, DiskHistory, MINI_POINTS, capacity_text, degree_text, kind_text, rate_text,
    },
    utils::{percent_text, section_header, stats_ui},
};
/// Unused part of a volume's usage bar.
const VOLUME_EMPTY_COLOR: Color32 = Color32::from_gray(58);
const DISK_COLOR: Color32 = Color32::from_rgb(214, 148, 0);

impl PerformanceView {
    pub fn push_disk(&mut self, info: &HardwareInfo) {
        while self.disk_histories.len() < info.disks().len() {
            self.disk_histories.push(DiskHistory::new());
        }
        for (history, disk) in self.disk_histories.iter_mut().zip(info.disks()) {
            if let Some(active) = disk.active_time {
                history.active.push(active);
            }
            if let Some(read) = disk.read_rate {
                history.read.push(read);
            }
            if let Some(write) = disk.write_rate {
                history.write.push(write);
            }
        }
    }

    pub fn disk_card(&self, info: &HardwareInfo, i: usize) -> Card {
        let disk = info.disks().get(i);
        let kind = self
            .disk_static(info, i)
            .map_or("", |facts| kind_text(facts.kind));
        let active = percent_text(disk.and_then(|disk| disk.active_time));
        Card {
            title: format!("Disk {i}"),
            value: format!("{kind}  {active}").trim().to_string(),
            color: DISK_COLOR,
            values: self
                .disk_histories
                .get(i)
                .map(|history| history.active.recent(MINI_POINTS))
                .unwrap_or_default(),
            max: 100.0,
        }
    }

    /// The static facts of the disk at `index`, matched by id so a reordered list can't mix them up.
    pub fn disk_static(
        &self,
        info: &HardwareInfo,
        index: usize,
    ) -> Option<&hardware_scanner::model::DiskStatic> {
        let id = &info.disks().get(index)?.id;
        self.static_info.disks.iter().find(|facts| facts.id == *id)
    }

    /// Disk detail: active-time, read and write graphs, tiles and a usage bar per volume.
    pub fn disk_ui(&self, info: &HardwareInfo, index: usize, ui: &mut egui::Ui) {
        let Some(disk) = info.disks().get(index) else {
            return;
        };
        let Some(history) = self.disk_histories.get(index) else {
            return;
        };
        let facts = self.disk_static(info, index);

        let model = facts.map_or("", |facts| &*facts.model);
        section_header(ui, &format!("Disk {index} ({})", disk.id), model);
        history
            .active
            .plot(ui, format!("plot_disk_{index}"), "Active time", DISK_COLOR);

        ui.add_space(8.0);
        ui.strong("Read");
        history
            .read
            .plot(ui, format!("plot_disk_read_{index}"), "Read", DISK_COLOR);
        ui.add_space(8.0);
        ui.strong("Write");
        history
            .write
            .plot(ui, format!("plot_disk_write_{index}"), "Write", DISK_COLOR);

        ui.add_space(8.0);
        stats_ui(
            ui,
            &[
                ("Active time", percent_text(disk.active_time)),
                (
                    "Average response time",
                    disk.response_ms
                        .map_or("???".into(), |ms| format!("{ms:.1} ms")),
                ),
                ("Read speed", disk.read_rate.map_or("???".into(), rate_text)),
                (
                    "Write speed",
                    disk.write_rate.map_or("???".into(), rate_text),
                ),
            ],
        );

        ui.add_space(4.0);
        stats_ui(
            ui,
            &[
                (
                    "Capacity",
                    facts.map_or("???".into(), |facts| capacity_text(facts.size)),
                ),
                (
                    "Type",
                    facts
                        .map_or("???", |facts| kind_text(facts.kind))
                        .to_string(),
                ),
                (
                    "Temperature",
                    disk.temperature.map_or("???".into(), degree_text),
                ),
            ],
        );

        if !disk.volumes.is_empty() {
            ui.add_space(12.0);
            ui.strong("Volumes");
            ui.add_space(4.0);
        }
        for volume in &disk.volumes {
            let used = volume.used.as_u64() as f32;
            let total = volume.total.as_u64().max(1) as f32;
            ui.label(format!(
                "{}  ({})",
                volume.mount.display(),
                volume.file_system
            ));
            // The empty part of a progress bar is drawn with `extreme_bg_color`.
            ui.scope(|ui| {
                ui.visuals_mut().extreme_bg_color = VOLUME_EMPTY_COLOR;
                ui.add(
                    egui::ProgressBar::new(used / total)
                        .fill(DISK_COLOR.gamma_multiply(0.55))
                        .text(format!(
                            "{} / {}",
                            capacity_text(volume.used),
                            capacity_text(volume.total)
                        )),
                );
            });
            ui.add_space(4.0);
        }
    }
}
