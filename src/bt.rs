//! Battery of Bluetooth headsets as Windows already knows it.
//!
//! The Hands-Free AG device node (`BTHENUM\{0000111E-...}`) carries the level the headset reports over
//! HFP in property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` (byte, percent). That value stays after the
//! headset disconnects, so connection state comes from the Bluetooth device node (`BTHENUM\DEV_<addr>`)
//! in the same device container: `{83DA6326-97A6-4088-9453-A1923F573B29} 15` (bool).

use std::collections::HashMap;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
    SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;
use windows_sys::core::GUID;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headset {
    /// Device container id, stable per paired device.
    pub key: String,
    pub name: String,
    pub percent: u8,
}

const fn key(data1: u32, data2: u16, data3: u16, data4: [u8; 8], pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid: GUID { data1, data2, data3, data4 }, pid }
}
const BATTERY: DEVPROPKEY =
    key(0x104ea319, 0x6ee2, 0x4701, [0xbd, 0x47, 0x8d, 0xdb, 0xf4, 0x25, 0xbb, 0xe5], 2);
const IS_CONNECTED: DEVPROPKEY =
    key(0x83da6326, 0x97a6, 0x4088, [0x94, 0x53, 0xa1, 0x92, 0x3f, 0x57, 0x3b, 0x29], 15);
const CONTAINER_ID: DEVPROPKEY =
    key(0x8c7ed206, 0x3f8a, 0x4827, [0xb3, 0xab, 0xae, 0x9e, 0x1f, 0xae, 0xfc, 0x6c], 2);
const FRIENDLY_NAME: DEVPROPKEY =
    key(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0], 14);

struct Node {
    instance: String,
    container: Option<String>,
    name: Option<String>,
    battery: Option<u8>,
    connected: Option<bool>,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn utf16(buf: &[u8]) -> String {
    let w: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&w).trim_end_matches('\0').to_string()
}

unsafe fn prop(set: HDEVINFO, info: &SP_DEVINFO_DATA, k: &DEVPROPKEY) -> Option<Vec<u8>> {
    let mut ty = 0u32;
    let mut buf = vec![0u8; 512];
    let mut need = 0u32;
    let ok = unsafe {
        SetupDiGetDevicePropertyW(set, info, k, &mut ty, buf.as_mut_ptr(), buf.len() as u32, &mut need, 0)
    };
    if ok == 0 {
        return None;
    }
    buf.truncate(need as usize);
    Some(buf)
}

fn nodes() -> Vec<Node> {
    let mut out = Vec::new();
    unsafe {
        let enumr = wide("BTHENUM");
        let set = SetupDiGetClassDevsW(std::ptr::null(), enumr.as_ptr(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_ALLCLASSES);
        if set == -1 {
            return out;
        }
        let mut i = 0;
        loop {
            let mut info: SP_DEVINFO_DATA = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, i, &mut info) == 0 {
                break;
            }
            i += 1;
            let mut id = [0u16; 512];
            let mut n = 0u32;
            if SetupDiGetDeviceInstanceIdW(set, &info, id.as_mut_ptr(), id.len() as u32, &mut n) == 0 {
                continue;
            }
            let instance = String::from_utf16_lossy(&id[..n.saturating_sub(1) as usize]);
            let s = set;
            out.push(Node {
                container: prop(s, &info, &CONTAINER_ID).filter(|b| b.len() == 16).map(|b| {
                    b.iter().map(|x| format!("{x:02x}")).collect::<String>()
                }),
                name: prop(s, &info, &FRIENDLY_NAME).map(|b| utf16(&b)),
                battery: prop(s, &info, &BATTERY).and_then(|b| b.first().copied()),
                connected: prop(s, &info, &IS_CONNECTED).and_then(|b| b.first().map(|&x| x != 0)),
                instance,
            });
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    out
}

/// Connected Bluetooth devices that report a battery level.
pub fn headsets() -> Vec<Headset> {
    let all = nodes();
    // container -> (device name, connected) from the BTHENUM\DEV_ node
    let mut devs: HashMap<&str, (&str, bool)> = HashMap::new();
    for n in &all {
        if n.instance.to_ascii_uppercase().starts_with("BTHENUM\\DEV_") {
            if let Some(c) = &n.container {
                devs.insert(c, (n.name.as_deref().unwrap_or("Bluetooth"), n.connected.unwrap_or(false)));
            }
        }
    }
    let mut out: Vec<Headset> = Vec::new();
    for n in &all {
        let (Some(pct), Some(c)) = (n.battery, &n.container) else { continue };
        let Some(&(name, true)) = devs.get(c.as_str()) else { continue };
        if out.iter().any(|h| &h.key == c) {
            continue;
        }
        out.push(Headset { key: c.clone(), name: name.to_string(), percent: pct.min(100) });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
