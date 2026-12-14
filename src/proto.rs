//! Rapoo MT760 vendor protocol over HID report 0xBA (see PROTOCOL.md).

use hidapi::{HidApi, HidDevice};
use std::thread::sleep;
use std::time::Duration;

const VID: u16 = 0x24ae;
const USAGE_PAGE: u16 = 0xff00;
const USAGE: u16 = 0x000e;
const REPORT_ID: u8 = 0xba;
const DEV_ID: u8 = 0xa5;

const OP_READ: u8 = 0xa4;
const OP_WRITE: u8 = 0xa5;
const OP_BATTERY: u8 = 0xaa;

const ADDR_DPI_TABLE: u32 = 0x638;
const ADDR_DPI_INDEX: u32 = 0x648;

pub struct Mouse {
    dev: HidDevice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

impl Mouse {
    pub fn open(api: &mut HidApi) -> Option<Mouse> {
        api.refresh_devices().ok()?;
        let info = api
            .device_list()
            .find(|d| d.vendor_id() == VID && d.usage_page() == USAGE_PAGE && d.usage() == USAGE)?;
        let dev = info.open_device(api).ok()?;
        Some(Mouse { dev })
    }

    fn xfer(&self, op: u8, len: u8, addr: u32, data: &[u8]) -> Option<[u8; 33]> {
        let mut pkt = [0u8; 32];
        pkt[0] = REPORT_ID;
        pkt[1] = DEV_ID;
        pkt[2] = op;
        pkt[3] = len;
        pkt[4..8].copy_from_slice(&addr.to_le_bytes());
        pkt[8..8 + data.len()].copy_from_slice(data);
        self.dev.write(&pkt).ok()?;
        for _ in 0..12 {
            sleep(Duration::from_millis(50));
            let mut buf = [0u8; 33];
            buf[0] = REPORT_ID;
            self.dev.get_input_report(&mut buf).ok()?;
            match buf[0] {
                0x01 => return Some(buf),
                0x02 => continue, // not ready yet
                _ => continue,
            }
        }
        None
    }

    fn read(&self, addr: u32, len: u8) -> Option<Vec<u8>> {
        let r = self.xfer(OP_READ, len, addr, &[])?;
        Some(r[4..4 + len as usize].to_vec())
    }

    pub fn battery(&self) -> Option<Battery> {
        let r = self.xfer(OP_BATTERY, 0, 0, &[])?;
        if r[1] == 0 {
            return None; // mouse not reachable (asleep / off)
        }
        Some(Battery { percent: r[2].min(100), charging: r[1] == 2 })
    }

    /// DPI levels in DPI units (zeros dropped).
    pub fn dpi_table(&self) -> Option<Vec<u32>> {
        let d = self.read(ADDR_DPI_TABLE, 14)?;
        let v: Vec<u32> = d
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]) as u32 * 50)
            .filter(|&x| x > 0 && x < 50_000)
            .collect();
        (!v.is_empty()).then_some(v)
    }

    pub fn dpi_index(&self) -> Option<u8> {
        self.read(ADDR_DPI_INDEX, 8).map(|d| d[0])
    }

    /// Same read-modify-write as the official setDpiIndex.
    pub fn set_dpi_index(&self, idx: u8) -> bool {
        if idx > 7 {
            return false;
        }
        let Some(cur) = self.read(ADDR_DPI_INDEX, 8) else { return false };
        self.xfer(OP_WRITE, 4, ADDR_DPI_INDEX, &[idx, cur[1], cur[2], cur[3]]).is_some()
    }
}
