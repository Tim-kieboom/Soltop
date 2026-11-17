//! The Performance tab: a list of devices (CPU, memory, disks, network, GPUs) with a mini
//! graph each, and a detail view with big graphs and tiles for the selected one.

use eframe::egui::{self, Align2, Color32, FontId, Mesh, Pos2, Rect, Sense, Shape, Stroke};
use hardware_scanner::{
    HardwareInfo,
    model::{AsF64, Bytes, Degree, DiskKind, Gib, Mhz, NetKind, Percent, StaticInfo, Watts},
};

use crate::app::tabs::{
    performance::history::{DiskHistory, GpuHistory, History, NetHistory},
    utils::{section_header, stats_ui},
};

mod history;
mod sections;

#[cfg(test)]
mod tests;

/// How many of the newest samples the mini graphs in the device list show.
const MINI_POINTS: usize = 60;

/// An entry in the device list. The number is the index into the matching list of
/// [`HardwareInfo`] (`gpus()`, `disks()` or `nets()`).
#[derive(Clone, Copy, PartialEq, Default)]
enum Device {
    #[default]
    Cpu,
    Memory,
    Disk(usize),
    Net(usize),
    Gpu(usize),
}

/// What one entry of the device list shows.
pub(crate) struct Card {
    title: String,
    value: String,
    color: Color32,
    values: Vec<f64>,
    max: f64,
}

/// The Performance tab. Keeps a history per device so the graphs have something to draw, and
/// the static facts that the detail views show next to the live numbers.
pub struct PerformanceView {
    selected: Device,
    static_info: StaticInfo,
    ram_history: History<Gib>,
    cpu_history: History<Percent>,
    gpu_histories: Vec<GpuHistory>,
    net_histories: Vec<NetHistory>,
    disk_histories: Vec<DiskHistory>,
    core_histories: Vec<History<Percent>>,
}
impl PerformanceView {
    /// Starts on the CPU, with empty histories.
    pub fn new() -> Self {
        Self {
            net_histories: Vec::new(),
            gpu_histories: Vec::new(),
            core_histories: Vec::new(),
            disk_histories: Vec::new(),
            selected: Device::default(),
            static_info: StaticInfo::default(),
            ram_history: History::new(1000, 0.0),
            cpu_history: History::new(1000, 100.0),
        }
    }

    /// Called once with the first scan: the RAM graph's upper bound is the machine's total RAM,
    /// and the static hardware facts are kept for the detail views.
    pub fn load_first_info(&mut self, info: &HardwareInfo, static_info: StaticInfo) {
        let ram = info.ram().total.unwrap_or_default().to_gib(5);
        self.ram_history.set_max(ram.as_f64());
        self.static_info = static_info;
    }

    /// Records one scan into the history graphs.
    pub fn push(&mut self, info: &HardwareInfo) {
        self.push_cpu(info);
        self.push_ram(info);
        self.push_gpu(info);
        self.push_disk(info);
        self.push_net(info);
    }

    /// Draws the device list on the left and the selected device's details on the right.
    pub fn ui(&mut self, info: &HardwareInfo, ui: &mut egui::Ui) {
        egui::Panel::left("perf_devices")
            .resizable(false)
            .exact_size(230.0)
            .show(ui, |ui| self.list_ui(info, ui));

        egui::ScrollArea::vertical().show(ui, |ui| match self.selected_device(info) {
            Device::Cpu => self.cpu_ui(info, ui),
            Device::Memory => self.ram_ui(info, ui),
            Device::Disk(i) => self.disk_ui(info, i, ui),
            Device::Net(i) => self.net_ui(info, i, ui),
            Device::Gpu(i) => self.gpu_ui(info, i, ui),
        });
    }

    /// The selected device, falling back to the CPU if its GPU disappeared.
    fn selected_device(&self, info: &HardwareInfo) -> Device {
        match self.selected {
            Device::Gpu(i) if !matches!(info.gpus().get(i), Some(Some(_))) => Device::Cpu,
            Device::Disk(i) if i >= info.disks().len() => Device::Cpu,
            Device::Net(i) if i >= info.nets().len() => Device::Cpu,
            device => device,
        }
    }

    /// The device list; clicking an entry selects it.
    fn list_ui(&mut self, info: &HardwareInfo, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        let selected = self.selected_device(info);

        let mut devices = vec![Device::Cpu, Device::Memory];
        devices.extend((0..info.disks().len()).map(Device::Disk));
        devices.extend((0..info.nets().len()).map(Device::Net));
        devices.extend(
            info.gpus()
                .iter()
                .enumerate()
                .filter(|(_, gpu)| gpu.is_some())
                .map(|(i, _)| Device::Gpu(i)),
        );

        for device in devices {
            let card = self.card(info, device);
            if device_card(ui, &card, device == selected) {
                self.selected = device;
            }
        }
    }

    /// The title, value and mini-graph data of one device-list entry.
    fn card(&self, info: &HardwareInfo, device: Device) -> Card {
        match device {
            Device::Cpu => self.cpu_card(info),
            Device::Memory => self.ram_card(info),
            Device::Disk(i) => self.disk_card(info, i),
            Device::Net(i) => self.net_card(info, i),
            Device::Gpu(i) => self.gpu_card(info, i),
        }
    }
}

/// Bits per second as "1.0 Gbps" or "866 Mbps".
fn link_speed_text(bits_per_second: u64) -> String {
    let bits = bits_per_second as f64;
    if bits >= 1e9 {
        format!("{:.1} Gbps", bits / 1e9)
    } else {
        format!("{:.0} Mbps", bits / 1e6)
    }
}

/// Compact rate for the narrow device cards: "3.4M", "812K", "0".
fn rate_short(rate: Bytes) -> String {
    let bytes = rate.as_u64() as f64;
    if bytes >= 1e6 {
        format!("{:.1}M", bytes / 1e6)
    } else if bytes >= 1e3 {
        format!("{:.0}K", bytes / 1e3)
    } else {
        format!("{bytes:.0}")
    }
}

/// "NVMe", "SSD" or "HDD"; empty when the type is unknown.
fn kind_text(kind: DiskKind) -> &'static str {
    match kind {
        DiskKind::Nvme => "NVMe",
        DiskKind::Ssd => "SSD",
        DiskKind::Hdd => "HDD",
        DiskKind::Unknown => "",
    }
}

/// Decimal units, as disks are sold: "500.1 GB", "2.0 TB".
fn capacity_text(size: Bytes) -> String {
    let bytes = size.as_u64() as f64;
    if bytes >= 1e12 {
        format!("{:.1} TB", bytes / 1e12)
    } else {
        format!("{:.1} GB", bytes / 1e9)
    }
}

/// Transfer rate in bytes per second, "12.3 MB/s".
fn rate_text(rate: Bytes) -> String {
    let bytes = rate.as_u64() as f64;
    if bytes >= 1e9 {
        format!("{:.1} GB/s", bytes / 1e9)
    } else if bytes >= 1e6 {
        format!("{:.1} MB/s", bytes / 1e6)
    } else if bytes >= 1e3 {
        format!("{:.0} KB/s", bytes / 1e3)
    } else {
        format!("{bytes:.0} B/s")
    }
}

/// Gibibytes with one digit, or `???` when unknown.
fn gib_text(size: Option<Bytes>) -> String {
    size.map_or("???".into(), |size| {
        format!("{:.1} GiB", size.to_gib(1).as_f32())
    })
}

/// "1.0 GiB / 8.0 GiB", "None" when no swap is configured, `???` when unknown.
fn swap_text(used: Option<Bytes>, total: Option<Bytes>) -> String {
    match (used, total) {
        (_, Some(total)) if total.as_u64() == 0 => "None".into(),
        (Some(used), Some(total)) => format!("{} / {}", gib_text(Some(used)), gib_text(Some(total))),
        _ => "???".into(),
    }
}

/// "1800 MHz".
fn mhz_text(clock: Mhz) -> String {
    format!("{} MHz", clock.as_u64())
}

/// "60°".
fn degree_text(degree: Degree) -> String {
    format!("{:.0}\u{b0}C", degree.as_f32())
}

/// "85 / 320 W" with a limit, "85 W" without, `???` when there is no reading.
fn power_text(power: Option<Watts>, limit: Option<Watts>) -> String {
    match (power, limit) {
        (Some(power), Some(limit)) => format!("{:.0} / {:.0} W", power.as_f32(), limit.as_f32()),
        (Some(power), None) => format!("{:.0} W", power.as_f32()),
        _ => "???".into(),
    }
}

/// "Gen 4 x16", or `???` when either part is unknown.
fn pcie_text(generation: Option<u32>, width: Option<u32>) -> String {
    match (generation, width) {
        (Some(generation), Some(width)) => format!("Gen {generation} x{width}"),
        _ => "???".into(),
    }
}

/// One clickable entry in the device list: mini graph on the left, title and value on the right.
/// Returns true when it was clicked.
fn device_card(ui: &mut egui::Ui, card: &Card, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 62.0), Sense::click());

    let visuals = ui.visuals();
    let background = if selected {
        visuals.selection.bg_fill.gamma_multiply(0.6)
    } else if response.hovered() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    let title_color = visuals.strong_text_color();
    let value_color = visuals.weak_text_color();

    let painter = ui.painter();
    painter.rect_filled(rect.shrink(1.0), 4.0, background);

    let graph = Rect::from_min_size(
        rect.min + egui::vec2(8.0, 8.0),
        egui::vec2(80.0, rect.height() - 16.0),
    );
    paint_sparkline(painter, graph, &card.values, card.max, card.color);

    let text_x = graph.right() + 10.0;
    painter.text(
        Pos2::new(text_x, rect.top() + 10.0),
        Align2::LEFT_TOP,
        &card.title,
        FontId::proportional(14.0),
        title_color,
    );
    painter.text(
        Pos2::new(text_x, rect.top() + 32.0),
        Align2::LEFT_TOP,
        &card.value,
        FontId::proportional(12.0),
        value_color,
    );

    response.clicked()
}

/// Draws a small filled line graph into `rect`, newest sample on the right.
pub(super) fn paint_sparkline(
    painter: &egui::Painter,
    rect: Rect,
    values: &[f64],
    max: f64,
    color: Color32,
) {
    painter.rect_filled(rect, 0.0, color.gamma_multiply(0.08));
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, color.gamma_multiply(0.6)),
        egui::StrokeKind::Inside,
    );
    if values.len() < 2 || max <= 0.0 {
        return;
    }

    let step = rect.width() / (MINI_POINTS - 1) as f32;
    let x_start = rect.right() - step * (values.len() - 1) as f32;
    let points: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, value)| {
            let ratio = (value / max).clamp(0.0, 1.0) as f32;
            Pos2::new(
                x_start + step * i as f32,
                rect.bottom() - ratio * rect.height(),
            )
        })
        .collect();

    let fill = color.gamma_multiply(0.25);
    let mut mesh = Mesh::default();
    for pair in points.windows(2) {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(pair[0], fill);
        mesh.colored_vertex(pair[1], fill);
        mesh.colored_vertex(Pos2::new(pair[1].x, rect.bottom()), fill);
        mesh.colored_vertex(Pos2::new(pair[0].x, rect.bottom()), fill);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::line(points, Stroke::new(1.0, color)));
}
