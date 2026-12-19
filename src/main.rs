fn main() {
    std::process::exit(motion_guide::app::run(std::env::args().skip(1).collect()));
}
