//! A fixed-size history of samples, drawn as a graph.

use std::collections::VecDeque;

use eframe::egui::{self, Color32};
use hardware_scanner::model::{AsF64, Bytes, Percent};

/// Graph data for one disk.
pub(super) struct DiskHistory {
    pub active: History<Percent>,
    pub read: History<Bytes>,
    pub write: History<Bytes>,
}
impl DiskHistory {
    pub(super) fn new() -> Self {
        Self {
            active: History::new(1000, 100.0),
            // A max of 0 lets the transfer graphs scale to the data.
            read: History::new(1000, 0.0),
            write: History::new(1000, 0.0),
        }
    }
}

/// Graph data for one network interface.
pub(super) struct NetHistory {
    pub receive: History<Bytes>,
    pub send: History<Bytes>,
}
impl NetHistory {
    pub(super) fn new() -> Self {
        Self {
            // A max of 0 lets the graphs scale to the data.
            receive: History::new(1000, 0.0),
            send: History::new(1000, 0.0),
        }
    }
}

/// Graph data for one GPU.
pub(super) struct GpuHistory {
    pub load: History<Percent>,
    pub memory: History<Percent>,
}
impl GpuHistory {
    pub(super) fn new() -> Self {
        Self {
            load: History::new(1000, 100.0),
            memory: History::new(1000, 100.0),
        }
    }
}

/// The newest `limit` samples of one value, oldest first, plus the value the graph's top edge
/// stands for. A `max` of 0 means "scale to the data".
pub struct History<T: AsF64> {
    max: f64,
    limit: usize,
    queue: VecDeque<T>,
}
impl<T: AsF64> History<T> {
    /// An empty history holding at most `limit` samples.
    pub fn new(limit: usize, max: f64) -> Self {
        Self {
            max,
            limit,
            queue: VecDeque::with_capacity(limit),
        }
    }

    /// Changes the value the graph's top edge stands for.
    pub fn set_max(&mut self, max: f64) {
        self.max = max
    }

    /// The value the graph's top edge stands for; 0 means "scale to the data".
    pub fn max(&self) -> f64 {
        self.max
    }

    /// Adds a sample, dropping the oldest one when the history is full.
    pub fn push(&mut self, value: T) {
        if self.queue.len() >= self.limit {
            _ = self.queue.pop_front();
        }

        self.queue.push_back(value);
    }

    /// The newest `count` samples, oldest first.
    pub fn recent(&self, count: usize) -> Vec<f64> {
        let skip = self.queue.len().saturating_sub(count);
        self.queue.iter().skip(skip).map(|v| v.as_f64()).collect()
    }

    /// Draws the whole history as a filled line graph without axes.
    ///
    /// `id` must be unique per graph on screen, `line_name` labels the line.
    pub fn plot(
        &self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        line_name: &str,
        color: Color32,
    ) {
        let points: Vec<[f64; 2]> = self
            .queue
            .iter()
            .enumerate()
            .map(|(i, v)| [i as f64, v.as_f64()])
            .collect();

        egui_plot::Plot::new(egui::Id::unique(id))
            .height(160.0)
            .include_y(0.0)
            .include_y(self.max)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .show_axes([false, false])
            .show_x(false)
            .show_y(false)
            .show(ui, |plot_ui| {
                plot_ui.line(
                    egui_plot::Line::new(line_name, points)
                        .color(color)
                        .width(1.5)
                        .fill(0.0)
                        .fill_alpha(0.25),
                );
            });
    }
}
