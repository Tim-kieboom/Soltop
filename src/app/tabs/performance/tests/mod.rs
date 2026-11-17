mod history;
use std::time::Duration;

use crate::app::tabs::performance::*;
use crate::app::tabs::utils::*;

#[test]
fn link_speed_switches_to_gbps_at_one_gigabit() {
    assert_eq!(link_speed_text(0), "0 Mbps");
    assert_eq!(link_speed_text(100_000_000), "100 Mbps");
    assert_eq!(link_speed_text(866_700_000), "867 Mbps");
    assert_eq!(link_speed_text(1_000_000_000), "1.0 Gbps");
    assert_eq!(link_speed_text(2_500_000_000), "2.5 Gbps");
}

#[test]
fn rate_short_is_compact() {
    assert_eq!(rate_short(Bytes::new(0)), "0");
    assert_eq!(rate_short(Bytes::new(999)), "999");
    assert_eq!(rate_short(Bytes::new(812_000)), "812K");
    assert_eq!(rate_short(Bytes::new(3_400_000)), "3.4M");
}

#[test]
fn rate_text_picks_the_unit() {
    assert_eq!(rate_text(Bytes::new(0)), "0 B/s");
    assert_eq!(rate_text(Bytes::new(12_000)), "12 KB/s");
    assert_eq!(rate_text(Bytes::new(12_300_000)), "12.3 MB/s");
    assert_eq!(rate_text(Bytes::new(2_000_000_000)), "2.0 GB/s");
}

#[test]
fn capacity_uses_decimal_units() {
    assert_eq!(capacity_text(Bytes::new(0)), "0.0 GB");
    assert_eq!(capacity_text(Bytes::new(500_107_862_016)), "500.1 GB");
    assert_eq!(capacity_text(Bytes::new(999_000_000_000)), "999.0 GB");
    assert_eq!(capacity_text(Bytes::new(2_000_000_000_000)), "2.0 TB");
}

#[test]
fn disk_kinds_have_names_except_unknown() {
    assert_eq!(kind_text(DiskKind::Nvme), "NVMe");
    assert_eq!(kind_text(DiskKind::Ssd), "SSD");
    assert_eq!(kind_text(DiskKind::Hdd), "HDD");
    assert_eq!(kind_text(DiskKind::Unknown), "");
}

#[test]
fn gib_text_marks_unknown_sizes() {
    assert_eq!(gib_text(None), "???");
    assert_eq!(gib_text(Some(Bytes::new(1_610_612_736))), "1.5 GiB");
}

#[test]
fn swap_text_distinguishes_no_swap_from_unknown() {
    let gb = |n: u64| Some(Bytes::new(n * 1_073_741_824));
    assert_eq!(swap_text(gb(1), gb(2)), "1.0 GiB / 2.0 GiB");
    assert_eq!(swap_text(gb(0), gb(0)), "None");
    assert_eq!(swap_text(None, gb(0)), "None");
    assert_eq!(swap_text(None, None), "???");
    assert_eq!(swap_text(gb(1), None), "???");
}

#[test]
fn mhz_and_ghz_text() {
    assert_eq!(mhz_text(Mhz::new(1800)), "1800 MHz");
    assert_eq!(ghz_text(Mhz::new(3400)), "3.40 GHz");
    assert_eq!(ghz_text(Mhz::new(800)), "0.80 GHz");
}

#[test]
fn power_text_shows_the_limit_when_known() {
    assert_eq!(
        power_text(Some(Watts::new(85.4)), Some(Watts::new(320.0))),
        "85 / 320 W"
    );
    assert_eq!(power_text(Some(Watts::new(85.6)), None), "86 W");
    assert_eq!(power_text(None, Some(Watts::new(320.0))), "???");
    assert_eq!(power_text(None, None), "???");
}

#[test]
fn pcie_text_needs_both_parts() {
    assert_eq!(pcie_text(Some(4), Some(16)), "Gen 4 x16");
    assert_eq!(pcie_text(Some(4), None), "???");
    assert_eq!(pcie_text(None, Some(16)), "???");
}

#[test]
fn cache_text_uses_binary_units() {
    assert_eq!(cache_text(None), "???");
    assert_eq!(cache_text(Some(Bytes::new(32 * 1024))), "32 KB");
    assert_eq!(cache_text(Some(Bytes::new(32 * 1024 * 1024))), "32 MB");
}

#[test]
fn uptime_is_days_hours_minutes_seconds() {
    assert_eq!(uptime_text(Duration::ZERO), "0:00:00:00");
    assert_eq!(uptime_text(Duration::from_secs(59)), "0:00:00:59");
    assert_eq!(uptime_text(Duration::from_secs(90_061)), "1:01:01:01");
}

#[test]
fn percent_text_rounds_and_marks_unknown() {
    assert_eq!(percent_text(None), "???%");
    assert_eq!(percent_text(Some(Percent::new(37.4))), "37%");
    assert_eq!(percent_text(Some(Percent::new(99.6))), "100%");
}

#[test]
fn a_new_view_starts_on_the_cpu() {
    assert!(PerformanceView::new().selected == Device::Cpu);
}
