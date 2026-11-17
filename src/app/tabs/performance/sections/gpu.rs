use eframe::egui::{self, Color32};
use hardware_scanner::HardwareInfo;

use crate::app::tabs::{
    PerformanceView,
    performance::{
        Card, GpuHistory, MINI_POINTS, degree_text, gib_text, mhz_text, pcie_text, power_text,
    },
    utils::{percent_text, section_header, stats_ui},
};
const GPU_COLOR: Color32 = Color32::from_rgb(60, 160, 90);

impl PerformanceView {
    pub fn push_gpu(&mut self, info: &HardwareInfo) {
        while self.gpu_histories.len() < info.gpus().len() {
            self.gpu_histories.push(GpuHistory::new());
        }
        for (history, gpu) in self.gpu_histories.iter_mut().zip(info.gpus()) {
            let Some(gpu) = gpu else { continue };
            if let Some(load) = gpu.gpu {
                history.load.push(load);
            }
            if let Some(memory) = gpu.memory_usage {
                history.memory.push(memory);
            }
        }
    }

    pub fn gpu_card(&self, info: &HardwareInfo, i: usize) -> Card {
        let gpu = info.gpus().get(i).and_then(|gpu| gpu.as_ref());
        let mut value = percent_text(gpu.and_then(|gpu| gpu.gpu));
        if let Some(temp) = gpu.and_then(|gpu| gpu.temperature) {
            value.push_str(&format!("  {:.0}\u{b0}C", temp.as_f32()));
        }
        Card {
            title: format!("GPU {i}"),
            value,
            color: GPU_COLOR,
            values: self
                .gpu_histories
                .get(i)
                .map(|history| history.load.recent(MINI_POINTS))
                .unwrap_or_default(),
            max: 100.0,
        }
    }

    /// GPU detail: load and memory graphs, then tiles for temperature, power, clocks and PCIe.
    pub fn gpu_ui(&self, info: &HardwareInfo, index: usize, ui: &mut egui::Ui) {
        let Some(Some(gpu)) = info.gpus().get(index) else {
            return;
        };
        let Some(history) = self.gpu_histories.get(index) else {
            return;
        };
        let facts = self
            .static_info
            .gpus
            .get(index)
            .and_then(|facts| facts.as_ref());

        let name = facts
            .map(|facts| &*facts.name)
            .filter(|name| !name.is_empty())
            .unwrap_or("");
        section_header(ui, &format!("GPU {index}"), name);
        history
            .load
            .plot(ui, format!("plot_gpu_{index}"), "GPU", GPU_COLOR);

        ui.add_space(8.0);
        ui.strong("Memory usage");
        history
            .memory
            .plot(ui, format!("plot_gpu_mem_{index}"), "VRAM", GPU_COLOR);

        ui.add_space(8.0);
        let power_limit = facts.and_then(|facts| facts.power_limit);
        stats_ui(
            ui,
            &[
                ("Utilization", percent_text(gpu.gpu)),
                (
                    "Memory",
                    format!(
                        "{} / {}",
                        gib_text(gpu.memory_used),
                        gib_text(gpu.memory_total)
                    ),
                ),
                (
                    "Temperature",
                    gpu.temperature.map_or("???".into(), degree_text),
                ),
                ("Power", power_text(gpu.power, power_limit)),
                (
                    "Fan",
                    gpu.fan.map_or("n/a".into(), |p| percent_text(Some(p))),
                ),
            ],
        );

        ui.add_space(4.0);
        stats_ui(
            ui,
            &[
                ("Core clock", gpu.core_clock.map_or("???".into(), mhz_text)),
                (
                    "Memory clock",
                    gpu.memory_clock.map_or("???".into(), mhz_text),
                ),
                ("Encoder", percent_text(gpu.decoder)),
                ("Decoder", percent_text(gpu.decoder)),
            ],
        );

        ui.add_space(4.0);
        let (max_gen, max_width) = facts.map_or((None, None), |facts| {
            (facts.pcie_max_gen, facts.pcie_max_width)
        });
        stats_ui(
            ui,
            &[
                ("PCIe now", pcie_text(gpu.pcie_gen, gpu.pcie_width)),
                ("PCIe max", pcie_text(max_gen, max_width)),
                (
                    "Driver",
                    self.static_info
                        .gpu_driver
                        .as_deref()
                        .unwrap_or("???")
                        .to_string(),
                ),
            ],
        );
    }
}
