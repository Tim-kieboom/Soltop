//! The Pins tab: type a piece of a command line, pin it, and watch the summed CPU and memory of
//! everything that matches over the last hour.

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32};
use hardware_scanner::{
    HardwareInfo,
    model::{Bytes, Pid},
};

use crate::app::tabs::{
    pins::{HISTORY_WINDOW, MAX_PINS, Pin, Pins},
    utils::{section_header, stats_ui},
};

const CPU_COLOR: Color32 = Color32::from_rgb(17, 125, 187);
const RAM_COLOR: Color32 = Color32::from_rgb(139, 18, 174);
const PLOT_HEIGHT: f32 = 110.0;

/// The Pins tab: the pins, the text box for a new one and the last refusal message.
pub struct PinsView {
    pins: Pins,
    input: String,
    error: Option<String>,
    started: Instant,
    own_pid: Pid,
}
impl PinsView {
    /// No pins yet. Sample times are measured from now.
    pub fn new() -> Self {
        Self {
            pins: Pins::new(),
            input: String::new(),
            error: None,
            started: Instant::now(),
            own_pid: Pid::from_u32(std::process::id()),
        }
    }

    /// Records one scan into every pin. Called for every scan, whichever tab is showing.
    pub fn push(&mut self, info: &HardwareInfo) {
        self.pins
            .record(self.started.elapsed(), info.processes(), self.own_pid);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Pins");
        self.input_ui(ui);
        ui.add_space(4.0);
        ui.small(
            "Sums every process whose command line contains the text (ignoring case). \
             Memory is approximate: shared pages count once per process. \
             A process's first scan reads 0% CPU.",
        );
        ui.separator();

        let now = self.started.elapsed();
        let mut remove = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.pins.pins().is_empty() {
                ui.label("Nothing pinned yet.");
            }
            for (index, pin) in self.pins.pins().iter().enumerate() {
                if pin_ui(ui, index, pin, now) {
                    remove = Some(index);
                }
                ui.separator();
            }
        });

        if let Some(index) = remove {
            _ = self.pins.remove(index);
            self.error = None;
        }
    }

    /// The text box and the Pin button; Enter pins too. A refusal shows in red below.
    fn input_ui(&mut self, ui: &mut egui::Ui) {
        let mut submit = false;
        ui.horizontal(|ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .hint_text("command line contains...")
                    .desired_width(260.0),
            );
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            submit = ui.button("Pin").clicked() || enter;
            ui.small(format!("{}/{MAX_PINS}", self.pins.pins().len()));
        });

        if submit {
            match self.pins.add(&self.input) {
                Ok(()) => {
                    self.input.clear();
                    self.error = None;
                }
                Err(err) => self.error = Some(err.to_string()),
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }
}

/// One pin: query, match count, latest sums and the two graphs. Returns true when "Unpin" was
/// clicked.
fn pin_ui(ui: &mut egui::Ui, index: usize, pin: &Pin, now: Duration) -> bool {
    let latest = pin.history.samples().last();
    let count_text = match latest {
        None => "waiting for a scan".to_owned(),
        Some(s) if s.matched.count == 1 => "1 proc".to_owned(),
        Some(s) => format!("{} procs", s.matched.count),
    };

    section_header(ui, pin.query(), &count_text);

    let (cpu, ram) = match latest {
        Some(s) => (
            format!("{:.1}%", s.matched.cpu),
            format!("≈ {:.2} GiB", Bytes::new(s.matched.memory).to_gib(2).as_f32()),
        ),
        None => ("???".to_owned(), "???".to_owned()),
    };
    stats_ui(ui, &[("CPU", cpu), ("Memory (approx)", ram)]);

    let segments = pin.history.segments();
    ui.columns(2, |columns| {
        plot(
            &mut columns[0],
            ("pin_cpu", index),
            &segments,
            now,
            CPU_COLOR,
            |s| s.matched.cpu as f64,
            Some(100.0),
        );
        plot(
            &mut columns[1],
            ("pin_ram", index),
            &segments,
            now,
            RAM_COLOR,
            |s| s.matched.memory as f64 / 1_073_741_824.0,
            None,
        );
    });
    ui.horizontal(|ui| {
        ui.small("1 h ago");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.small("now");
        });
    });

    ui.button("Unpin").clicked()
}

/// One graph: every run of samples is its own line, so a gap is a break and not a slope. The
/// x axis is always the last hour, with "now" at the right edge.
fn plot(
    ui: &mut egui::Ui,
    id: (&str, usize),
    segments: &[Vec<super::pins::Sample>],
    now: Duration,
    color: Color32,
    value: impl Fn(&super::pins::Sample) -> f64,
    max: Option<f64>,
) {
    egui_plot::Plot::new(id)
        .height(PLOT_HEIGHT)
        .include_x(-HISTORY_WINDOW.as_secs_f64())
        .include_x(0.0)
        .include_y(0.0)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .show_axes([false, false])
        .show_x(false)
        .show_y(false)
        .show(ui, |plot_ui| {
            if let Some(max) = max {
                plot_ui.set_plot_bounds_y(0.0..=max);
            }
            for (i, run) in segments.iter().enumerate() {
                let points: Vec<[f64; 2]> = run
                    .iter()
                    .map(|s| [-(now.saturating_sub(s.at)).as_secs_f64(), value(s)])
                    .collect();
                plot_ui.line(
                    egui_plot::Line::new(format!("run {i}"), points)
                        .color(color)
                        .width(1.5)
                        .fill(0.0)
                        .fill_alpha(0.25),
                );
            }
        });
}
