// Sends one request to the Machenike receiver and prints everything except the idle stick stream.
// Usage: padquery <op hex> [payload hex...]. Only use query opcodes listed in PROTOCOL.md.
use std::time::{Duration, Instant};
fn main() {
    let a: Vec<u8> = std::env::args().skip(1).map(|s| u8::from_str_radix(&s, 16).unwrap()).collect();
    let api = hidapi::HidApi::new().unwrap();
    let info = api.device_list().find(|d| d.vendor_id() == 0x2345 && d.usage_page() == 0xffa0).expect("pad not found");
    let dev = info.open_device(&api).expect("open");
    let mut p = [0u8; 64];
    p[0] = 5;
    p[1] = 2 + a.len() as u8;
    p[2..2 + a.len()].copy_from_slice(&a);
    p[2 + a.len()] = 1; // the vendor DLL terminates the frame with 01
    println!("> {:02x?} {:?}", &p[..8], dev.write(&p));
    let t = Instant::now();
    let mut idle = 0;
    while t.elapsed() < Duration::from_millis(700) {
        let mut b = [0u8; 128];
        let n = dev.read_timeout(&mut b, 100).unwrap();
        if n == 0 { continue }
        if b[2] == 7 { idle += 1; continue }
        println!("< {:4}ms {}", t.elapsed().as_millis(), b[..n].iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" "));
    }
    println!("idle stream reports: {idle}");
}
