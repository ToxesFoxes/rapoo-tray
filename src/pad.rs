//! Battery of a Machenike G5 Pro gamepad behind its 2.4 GHz receiver (see PROTOCOL.md).
//!
//! The vendor software never asks for it, but the gamepad firmware answers opcode 0x31 with the level it
//! computes for its own LEDs. The handler only reads variables, it changes nothing on the gamepad.

use crate::proto::Battery;
use hidapi::HidApi;
use std::time::{Duration, Instant};

const VID: u16 = 0x2345;
const USAGE_PAGE: u16 = 0xffa0;
const REPORT_OUT: u8 = 0x05;
const REPORT_IN: u8 = 0x04;
const OP_BATTERY: u8 = 0x31;
const REPLY_TIMEOUT: Duration = Duration::from_millis(400);
const TRIES: usize = 3;

/// `04 08 31 01 <charging> 01 <percent> <..>`; the same report also carries a constant stick stream (op 07).
fn parse(r: &[u8]) -> Option<Battery> {
    if r.len() < 7 || r[0] != REPORT_IN || r[1] != 8 || r[2] != OP_BATTERY || r[3] != 1 {
        return None;
    }
    (1..=100).contains(&r[6]).then_some(Battery { percent: r[6], charging: r[4] != 0 })
}

/// `None` when the receiver is unplugged or the gamepad behind it is off.
pub fn battery(api: &mut HidApi) -> Option<Battery> {
    api.refresh_devices().ok()?;
    let dev = api
        .device_list()
        .find(|d| d.vendor_id() == VID && d.usage_page() == USAGE_PAGE)?
        .open_device(api)
        .ok()?;
    let mut req = [0u8; 64];
    req[..4].copy_from_slice(&[REPORT_OUT, 3, OP_BATTERY, 1]);
    for _ in 0..TRIES {
        dev.write(&req).ok()?;
        let end = Instant::now() + REPLY_TIMEOUT;
        while Instant::now() < end {
            let mut buf = [0u8; 64];
            let n = dev.read_timeout(&mut buf, 50).ok()?;
            if let Some(b) = parse(&buf[..n]) {
                return Some(b);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reply_and_ignores_other_reports() {
        let ok = [4, 8, 0x31, 1, 0, 1, 75, 0, 1];
        assert_eq!(parse(&ok), Some(Battery { percent: 75, charging: false }));
        let charging = [4, 8, 0x31, 1, 1, 1, 100, 0, 1];
        assert_eq!(parse(&charging), Some(Battery { percent: 100, charging: true }));
        assert_eq!(parse(&[4, 0x11, 7, 0x80, 0x80, 0x80, 0x80, 0]), None); // stick stream
        assert_eq!(parse(&[4, 8, 0x31, 1, 0, 1, 0, 0, 1]), None); // level not measured yet
        assert_eq!(parse(&[]), None);
    }
}
