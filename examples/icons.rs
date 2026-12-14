#[path = "../src/proto.rs"] #[allow(dead_code)] mod proto;
#[path = "../src/icon.rs"] #[allow(dead_code)] mod icon;
use proto::Battery;
fn main() {
    let cases = [(true, Some(Battery{percent:84,charging:false})),(true, Some(Battery{percent:100,charging:true})),(true, Some(Battery{percent:35,charging:false})),(true, Some(Battery{percent:7,charging:false})),(false, None)];
    let mut out = Vec::new();
    for (c,b) in cases { out.extend(icon::rgba(c,b)); }
    std::fs::write(std::env::args().nth(1).unwrap(), out).unwrap();
}
