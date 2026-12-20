#[path = "../src/bt.rs"] mod bt;
fn main() { for h in bt::headsets() { println!("{h:?}"); } }

