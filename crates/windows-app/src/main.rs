use vietkey_core::{Config, ImeEngine};

fn main() {
    let mut engine = ImeEngine::new(Config::default());
    let sample = engine.process_str("Vieetj Nam ");
    println!("VietKey-RS placeholder (Phase 1) - core check: {}", sample);
}
