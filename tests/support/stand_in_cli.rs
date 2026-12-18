//! Test support, not part of the tool: `stand-in-cli RENDERER render ...`
//! runs the real `render` command with the program RENDERER, which speaks the
//! helper protocol, drawing in place of the native renderer.

use motion_guide::{
    cli::{self, Command},
    export, helper,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let renderer = args.next().expect("stand-in renderer path");
    let result = cli::parse(args).and_then(|command| match command {
        Command::Render {
            selection,
            pass,
            out,
        } => export::render_command(&helper::prebuilt(renderer.as_ref())?, selection, pass, out),
        other => panic!("only render is supported, got {other:?}"),
    });
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
