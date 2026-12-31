// Passive listener: prints reports from the Machenike receiver's vendor collection,
// except the stick stream (opcode 07), which is only counted. Usage: padlisten [seconds]
use std::time::{Duration, Instant};
fn main() {
    let secs = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(10);
    let api = hidapi::HidApi::new().unwrap();
    let info = api.device_list().find(|d| d.vendor_id() == 0x2345 && d.usage_page() == 0xffa0).expect("pad not found");
    let dev = info.open_device(&api).expect("open");
    let t = Instant::now();
    let (mut sticks, mut other) = (0, 0);
    while t.elapsed() < Duration::from_secs(secs) {
        let mut b = [0u8; 128];
        let n = dev.read_timeout(&mut b, 500).unwrap();
        if n == 0 { continue }
        if b[2] == 7 { sticks += 1; continue }
        other += 1;
        println!("{:6} {}", t.elapsed().as_millis(), b[..n].iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" "));
    }
    println!("stick reports {sticks}, other {other}");
}
