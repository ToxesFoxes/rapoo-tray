// Read-only probe: sends A4 (read) / A3 requests on report 0xBA and prints responses.
use hidapi::{HidApi, HidDevice};
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{:02x}", x)).collect::<Vec<_>>().join(" ") }
fn xfer(w: &HidDevice, r: &HidDevice, op: u8, len: u8, addr: u16) -> Option<Vec<u8>> {
    let mut pkt = [0u8; 32];
    pkt[0] = 0xba; pkt[1] = 0xa5; pkt[2] = op; pkt[3] = len; pkt[4] = addr as u8; pkt[5] = (addr >> 8) as u8;
    w.write(&pkt).ok()?;
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(60));
        let mut buf = [0u8; 33]; buf[0] = 0xba;
        let n = r.get_input_report(&mut buf).ok()?;
        if buf[1] == 0x01 || buf[0] == 0x01 { return Some(buf[..n].to_vec()); }
    }
    None
}
fn main() {
    let api = HidApi::new().unwrap();
    let devs: Vec<_> = api.device_list().filter(|d| d.vendor_id() == 0x24ae && d.usage_page() >= 0xff00).collect();
    for d in &devs { println!("{:04x}/{:04x} {}", d.usage_page(), d.usage(), d.path().to_string_lossy()); }
    let mode = std::env::args().nth(1).unwrap_or_default();
    for wd in &devs { for rd in &devs {
        let (Ok(w), Ok(r)) = (wd.open_device(&api), rd.open_device(&api)) else { continue };
        let tag = format!("W {:04x}/{:04x} R {:04x}/{:04x}", wd.usage_page(), wd.usage(), rd.usage_page(), rd.usage());
        match xfer(&w, &r, 0xa4, 8, 0x648) {
            Some(v) => println!("{tag}: OK {}", hex(&v)),
            None => { println!("{tag}: no"); continue }
        }
        if mode == "all" {
            for (len, addr) in [(8u8,0x648u16),(8,0x646),(0x18,0x600),(0x18,0x618),(0x18,0x630),(0x18,0x634),(0x18,0x638),(0x18,0x660),(0x18,0x8ac),(0x18,0x20),(0x18,0x23),(0x18,0x34),(8,0x4c)] {
                println!("  A4 {:04x} len {:2}: {}", addr, len, xfer(&w,&r,0xa4,len,addr).map(|v| hex(&v)).unwrap_or("-".into()));
            }
            println!("  AA: {}", xfer(&w,&r,0xaa,0,0).map(|v| hex(&v)).unwrap_or("-".into())); println!("  A3: {}", xfer(&w,&r,0xa3,0,0).map(|v| hex(&v)).unwrap_or("-".into()));
            return;
        }
    }}
}

