#[path = "../src/proto.rs"] #[allow(dead_code)] mod proto;
#[path = "../src/icon.rs"] #[allow(dead_code)] mod icon;
use icon::Kind;
use proto::Battery;
fn main() {
    let b = |percent, charging| Some(Battery { percent, charging });
    let cases = [
        (Kind::Mouse, true, b(84, false)),
        (Kind::Mouse, true, b(100, true)),
        (Kind::Mouse, false, None),
        (Kind::Headphones, true, b(70, false)),
        (Kind::Headphones, true, b(35, false)),
        (Kind::Headphones, true, b(10, false)),
        (Kind::Gamepad, true, b(75, false)),
        (Kind::Gamepad, true, b(100, true)),
        (Kind::Gamepad, true, b(10, false)),
    ];
    let mut out = Vec::new();
    for (k, c, b) in cases { out.extend(icon::rgba(k, c, b)); }
    std::fs::write(std::env::args().nth(1).expect("out path"), out).unwrap();
}
