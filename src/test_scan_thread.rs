use std::{
    sync::{self, mpsc::TryRecvError},
    thread,
    time::{Duration, Instant},
};

use hardware_scanner::HardwareInfo;

use crate::scan_thread::*;

fn info() -> Message {
    Message::Info(HardwareInfo::default())
}

#[test]
fn send_delivers_when_there_is_room() {
    let (sender, receiver) = sync::mpsc::sync_channel(1);

    assert!(!send(&sender, info()));
    assert!(matches!(receiver.try_recv(), Ok(Message::Info(_))));
}

#[test]
fn send_drops_the_tick_when_the_channel_is_full() {
    let (sender, receiver) = sync::mpsc::sync_channel(1);

    assert!(!send(&sender, info()));
    // full now: this one is dropped, and the call neither blocks nor reports a closed channel
    assert!(!send(&sender, info()));

    assert!(matches!(receiver.try_recv(), Ok(Message::Info(_))));
    assert!(matches!(receiver.try_recv(), Err(TryRecvError::Empty)));
}

#[test]
fn send_reports_a_closed_receiver() {
    let (sender, receiver) = sync::mpsc::sync_channel(1);
    drop(receiver);

    assert!(send(&sender, info()));
}

#[test]
fn send_blocking_reports_a_closed_receiver() {
    let (sender, receiver) = sync::mpsc::sync_channel(1);
    drop(receiver);

    assert!(send_blocking(&sender, info()));
}

#[test]
fn send_blocking_waits_for_room_instead_of_dropping() {
    let (sender, receiver) = sync::mpsc::sync_channel(1);
    sender.try_send(info()).unwrap();

    let reader = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        receiver.recv().unwrap();
        receiver
    });

    let start = Instant::now();
    assert!(!send_blocking(&sender, info()));
    assert!(
        start.elapsed() >= Duration::from_millis(50),
        "returned without waiting"
    );

    // the second message was kept, not dropped
    let receiver = reader.join().unwrap();
    assert!(matches!(receiver.try_recv(), Ok(Message::Info(_))));
}

/// Regression test: `First` used to be sent with `try_send`, so right after a GPU note it
/// hit the one-slot channel while it was full and was silently dropped.
#[test]
fn the_first_message_arrives_and_carries_static_info() {
    let scanner_thread = ScannerThread::spawn(Duration::from_millis(50), || {});
    let deadline = Instant::now() + Duration::from_secs(30);

    while Instant::now() < deadline {
        match scanner_thread
            .recieve()
            .expect("the scan thread should be running")
        {
            Some(Message::First { static_info, .. }) => {
                assert!(static_info.cpu.logical_cores > 0);
                return;
            }
            Some(Message::StartupError(error)) => panic!("scanner failed to start: {error}"),
            // a GPU note or an early scan: keep reading
            Some(_) => {}
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
    panic!("no First message within 30 seconds");
}
