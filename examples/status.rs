#[path = "../src/proto.rs"] #[allow(dead_code)] mod proto;
fn main() {
    let mut api = hidapi::HidApi::new().unwrap();
    let m = proto::Mouse::open(&mut api).expect("mouse not found");
    println!("battery {:?}", m.battery());
    println!("dpi table {:?}", m.dpi_table());
    println!("dpi index {:?}", m.dpi_index());
}
