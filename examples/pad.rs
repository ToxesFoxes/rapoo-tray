//! Prints the battery of a Machenike G5 Pro behind its 2.4 GHz receiver.
#[allow(dead_code)]
#[path = "../src/pad.rs"]
mod pad;
#[allow(dead_code)]
#[path = "../src/proto.rs"]
mod proto;

fn main() {
    let mut api = hidapi::HidApi::new().unwrap();
    match pad::battery(&mut api) {
        Some(b) => println!("{}%{}", b.percent, if b.charging { ", charging" } else { "" }),
        None => println!("no answer: receiver unplugged or gamepad off"),
    }
}
