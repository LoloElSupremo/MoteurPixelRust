mod shot;
fn main() {
    env_logger::init();
    if let Err(e) = shot::run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
