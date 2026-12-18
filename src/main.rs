use motion_guide::{
    cli::{self, Command, Common},
    doctor,
    error::Result,
    export::{self, Request},
    helper::{self, Helper, Renderer},
    native,
};
use std::path::PathBuf;

fn helper_for(common: &Common) -> Result<Helper> {
    match (common.renderer, &common.helper) {
        (Renderer::Native, _) => helper::native(),
        (Renderer::Cpp, Some(exe)) => helper::prebuilt(exe),
        (Renderer::Cpp, None) => helper::build(
            &common
                .cache_dir
                .clone()
                .unwrap_or_else(helper::default_cache),
        ),
    }
}

fn run() -> Result<bool> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The exporter launches this executable as its native renderer.
    if args.first().map(String::as_str) == Some(native::COMMAND) {
        native::run(&args[1..])?;
        return Ok(true);
    }
    match cli::parse(args)? {
        Command::Help => print!("{}", cli::USAGE),
        Command::Doctor { common } => {
            let cache = common.cache_dir.unwrap_or_else(helper::default_cache);
            let checks = doctor::run(common.renderer, &cache);
            for check in &checks {
                match &check.outcome {
                    Ok(detail) => println!("ok    {}: {detail}", check.name),
                    Err(error) => println!("FAIL  {}: {error}", check.name),
                }
            }
            return Ok(checks.iter().all(|check| check.outcome.is_ok()));
        }
        Command::Info { common } => {
            let film = helper::film(&helper_for(&common)?)?;
            println!("{} {} fps", helper::FILM, film.fps);
            for shot in &film.shots {
                println!(
                    "{:02}  {:5}  {:4} frames   {}",
                    shot.shot, shot.first, shot.frames, shot.name
                );
            }
        }
        Command::Render {
            common,
            selection,
            pass,
            out,
        } => {
            export::install_signal_cleanup()?;
            let helper = helper_for(&common)?;
            let film = helper::film(&helper)?;
            let resolved = film.resolve(selection)?;
            let destination = out.unwrap_or_else(|| {
                PathBuf::from(format!(
                    "renders/{0}/{0}-{1}{2}.mp4",
                    helper::FILM,
                    pass.name(),
                    film.suffix(&resolved)
                ))
            });
            let sidecar = export::export(
                &helper,
                &Request {
                    film: &film,
                    resolved,
                    pass,
                    destination: &destination,
                },
            )?;
            println!("{}", sidecar.summary(&destination));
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
