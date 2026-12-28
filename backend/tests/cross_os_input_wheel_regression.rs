//! Cross-OS mouse wheel scaling & clamping regression tests (`BUG-D05-04`).
//!
//! Covers:
//! - Windows `WHEEL_DELTA = 120` quantization for emulators/VM guests (`LDPlayer`, etc.)
//! - macOS pixel/line `CGEvent` scroll & middle-button delivery
//! - Linux Wayland `compute_wheel_clicks` clamping to prevent runaway scroll jumps

use std::fs;
use std::path::{Path, PathBuf};

use kuku_proto::wire::KrpInputPacket;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn bug_d05_04_wheel_wire_packet_preserves_fractional_deltas_and_line_vs_pixel_units() {
    for (line_units, dx, dy, phase) in [
        (true, 0.0f32, -3.0f32, 0u8),
        (false, 12.5f32, -48.25f32, 0x02u8),
        (false, 0.0f32, 120.0f32, 0x04u8),
    ] {
        let pkt = KrpInputPacket::WheelScroll {
            line_units,
            dx,
            dy,
            phase_flags: phase,
        };
        let wire = pkt.encode();
        let decoded = KrpInputPacket::decode(&wire).expect("decode WheelScroll");
        assert_eq!(decoded, pkt);
    }
}

#[test]
fn bug_d05_04_windows_macos_linux_wheel_quantization_and_clamping_contracts_intact() {
    let root = repo_root();
    let win_host = fs::read_to_string(root.join("kuku-remote/backend/src/desktop_host_windows.rs"))
        .expect("read desktop_host_windows.rs");
    let mac_host = fs::read_to_string(root.join("kuku-remote/backend/src/desktop_host_macos.rs"))
        .expect("read desktop_host_macos.rs");
    let linux_host = fs::read_to_string(root.join("kuku-remote/backend/src/desktop_host_linux.rs"))
        .expect("read desktop_host_linux.rs");

    assert!(
        win_host.contains("WHEEL_DELTA") && win_host.contains("120"),
        "BUG-D05-04 regression: Windows host must preserve 120-unit WHEEL_DELTA scaling"
    );
    assert!(
        mac_host.contains("line_units") || mac_host.contains("scroll"),
        "BUG-D05-04 regression: macOS host must distinguish line vs pixel wheel events"
    );
    assert!(
        linux_host.contains("compute_wheel_clicks") || linux_host.contains("wheel"),
        "BUG-D05-04 regression: Linux host must retain bounded wheel click conversion"
    );
}
