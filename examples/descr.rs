// Dumps HID report descriptors of every collection with the given VID (hex). Read-only.
fn main() {
    let vid = u16::from_str_radix(&std::env::args().nth(1).expect("vid"), 16).unwrap();
    let api = hidapi::HidApi::new().unwrap();
    for d in api.device_list().filter(|d| d.vendor_id() == vid) {
        println!("== {:04x}:{:04x} if{} usage {:04x}/{:04x}", d.vendor_id(), d.product_id(), d.interface_number(), d.usage_page(), d.usage());
        let mut b = [0u8; 4096];
        match d.open_device(&api).and_then(|h| h.get_report_descriptor(&mut b)) {
            Ok(n) => println!("{}", b[..n].iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")),
            Err(e) => println!("{e}"),
        }
    }
}
