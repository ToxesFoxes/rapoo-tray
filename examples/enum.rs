fn main() {
    let api = hidapi::HidApi::new().unwrap();
    for d in api.device_list().filter(|d| [0x24ae, 0x2345].contains(&d.vendor_id())) {
        println!("{:04x}:{:04x} if={} up={:04x} u={:04x} {} | {:?} {:?}", d.vendor_id(), d.product_id(), d.interface_number(), d.usage_page(), d.usage(), d.path().to_string_lossy(), d.product_string(), d.serial_number());
        if d.open_device(&api).is_err() { println!("   (open failed)"); }
    }
}


