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
    let result = cli::parse(args).and_then(|invocation| match invocation.command {
        Command::Render {
            selection,
            pass,
            out,
            ..
        } => export::render_command(
            &helper::prebuilt(renderer.as_ref())?,
            "starter",
            selection,
            pass,
            out,
        ),
        other => panic!("only render is supported, got {other:?}"),
    });
    match result {
        Ok(rendered) => println!("{}", rendered.sidecar.summary(&rendered.destination)),
        Err(error) => {
            eprintln!("{}", error.to_text());
            std::process::exit(error.class().exit_status());
        }
    }
}
