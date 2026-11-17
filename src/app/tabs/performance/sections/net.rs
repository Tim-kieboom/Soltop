use eframe::egui::{self, Color32};
use hardware_scanner::{
    HardwareInfo,
    model::{Bytes, NetKind},
};

use crate::app::tabs::{
    Card, PerformanceView,
    performance::{MINI_POINTS, NetHistory, link_speed_text, rate_short, rate_text},
    utils::{section_header, stats_ui},
};
const NET_COLOR: Color32 = Color32::from_rgb(30, 160, 160);

impl PerformanceView {
    pub fn push_net(&mut self, info: &HardwareInfo) {
        while self.net_histories.len() < info.nets().len() {
            self.net_histories.push(NetHistory::new());
        }
        for (history, net) in self.net_histories.iter_mut().zip(info.nets()) {
            if let Some(receive) = net.receive_rate {
                history.receive.push(receive);
            }
            if let Some(send) = net.send_rate {
                history.send.push(send);
            }
        }
    }

    pub fn net_card(&self, info: &HardwareInfo, i: usize) -> Card {
        let net = info.nets().get(i);
        let history = self.net_histories.get(i);
        // One graph for both directions, scaled to its own peak (at least 100 KB/s so
        // idle noise doesn't fill the box).
        let values: Vec<f64> = history.map_or(Vec::new(), |history| {
            let receive = history.receive.recent(MINI_POINTS);
            let send = history.send.recent(MINI_POINTS);
            receive.iter().zip(&send).map(|(r, s)| r + s).collect()
        });
        let max = values.iter().copied().fold(100_000.0, f64::max);
        let rate = |rate: Option<Bytes>| rate.map_or("?".into(), rate_short);
        Card {
            title: self.net_title(info, i),
            value: format!(
                "R {}  S {}",
                rate(net.and_then(|net| net.receive_rate)),
                rate(net.and_then(|net| net.send_rate))
            ),
            color: NET_COLOR,
            values,
            max,
        }
    }

    /// The static facts of the interface at `index`, matched by id.
    pub fn net_static(
        &self,
        info: &HardwareInfo,
        index: usize,
    ) -> Option<&hardware_scanner::model::NetStatic> {
        let id = &info.nets().get(index)?.id;
        self.static_info.nets.iter().find(|facts| facts.id == *id)
    }

    /// Network detail: receive and send graphs, tiles, MAC and IP addresses.
    pub fn net_ui(&self, info: &HardwareInfo, index: usize, ui: &mut egui::Ui) {
        let Some(net) = info.nets().get(index) else {
            return;
        };
        let Some(history) = self.net_histories.get(index) else {
            return;
        };
        let facts = self.net_static(info, index);
        let is_wifi = facts.is_some_and(|facts| facts.kind == NetKind::Wifi);

        section_header(ui, &self.net_title(info, index), &net.id);
        ui.strong("Receive");
        history
            .receive
            .plot(ui, format!("plot_net_rx_{index}"), "Receive", NET_COLOR);
        ui.add_space(8.0);
        ui.strong("Send");
        history
            .send
            .plot(ui, format!("plot_net_tx_{index}"), "Send", NET_COLOR);

        ui.add_space(8.0);
        let mut tiles = vec![
            ("Receive", net.receive_rate.map_or("???".into(), rate_text)),
            ("Send", net.send_rate.map_or("???".into(), rate_text)),
            (
                "Link speed",
                net.link_speed.map_or("???".into(), link_speed_text),
            ),
            (
                "Status",
                if net.connected {
                    "Connected"
                } else {
                    "Disconnected"
                }
                .to_string(),
            ),
        ];
        if is_wifi {
            tiles.push((
                "Signal",
                net.signal_dbm
                    .map_or("???".into(), |dbm| format!("{dbm} dBm")),
            ));
        }
        stats_ui(ui, &tiles);

        ui.add_space(4.0);
        if let Some(mac) = facts.and_then(|facts| facts.mac.as_deref()) {
            stats_ui(ui, &[("MAC address", mac.to_string())]);
        }
        if !net.addresses.is_empty() {
            ui.add_space(4.0);
            ui.strong("IP addresses");
            for address in &net.addresses {
                ui.label(address.to_string());
            }
        }
    }

    /// "Ethernet" or "Wi-Fi", falling back to the interface name.
    fn net_title(&self, info: &HardwareInfo, index: usize) -> String {
        match self.net_static(info, index).map(|facts| facts.kind) {
            Some(NetKind::Ethernet) => "Ethernet".into(),
            Some(NetKind::Wifi) => "Wi-Fi".into(),
            None => format!("Network {index}"),
        }
    }
}
