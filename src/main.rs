use motion_guide::{
    cli::{self, Command},
    doctor,
    error::Result,
    export, helper, native,
};

fn run() -> Result<bool> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The exporter launches this executable as its native renderer.
    if args.first().map(String::as_str) == Some(native::COMMAND) {
        native::run(&args[1..])?;
        return Ok(true);
    }
    match cli::parse(args)? {
        Command::Help => print!("{}", cli::USAGE),
        Command::Doctor => {
            let checks = doctor::run();
            for check in &checks {
                match &check.outcome {
                    Ok(detail) => println!("ok    {}: {detail}", check.name),
                    Err(error) => println!("FAIL  {}: {error}", check.name),
                }
            }
            return Ok(checks.iter().all(|check| check.outcome.is_ok()));
        }
        Command::Info => {
            let film = helper::film(&helper::native()?)?;
            println!("{} {} fps", helper::FILM, film.fps);
            for shot in &film.shots {
                println!(
                    "{:02}  {:5}  {:4} frames   {}",
                    shot.shot, shot.first, shot.frames, shot.name
                );
            }
        }
        Command::Render {
            selection,
            pass,
            out,
        } => {
            export::render_command(&helper::native()?, selection, pass, out)?;
        }
    }
    Ok(true)
}

fn main() {
    match run() {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
