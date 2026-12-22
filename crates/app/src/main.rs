//! Moteur pixel : la fenêtre, le menu et les captures.

mod menu;
mod shot;
mod visit;
mod window;

use pixel_worlds::WORLDS;

const HELP: &str = "Usage :
  moteur-pixel [--calme] [monde]           ouvre la fenêtre, sur le menu ou sur un monde
  moteur-pixel --screenshot <monde> <dossier> <LxH> <vue>…
                                           captures sans fenêtre ; une vue est un nom connu du monde
                                           ou nom:lacet,tangage,zoom,x,y,z
  moteur-pixel --menu <dossier> <LxH>      capture du menu et de ses vignettes
  moteur-pixel --list                      mondes et vues connus

  --calme : sans intro ni flottement
Variables : T=10 (seconde de la capture), EVENT=70 (images depuis le grand événement),
  HERO=x,z (où envoyer le héros avant la capture),
  RUST_LOG=info, WGPU_BACKEND=vulkan|dx12|metal, PIXEL_SHADERS=<dossier de shaders à essayer>";

fn run(args: &[String]) -> Result<(), String> {
    let known = |id: &str| WORLDS.iter().position(|w| w.id == id).ok_or_else(|| format!("monde inconnu : {id} (voir --list)"));
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--help" | "-h"] => println!("{HELP}"),
        ["--list"] => {
            for w in WORLDS {
                println!("{:12} {:16} {}", w.id, w.name, w.views.iter().map(|v| v.0).collect::<Vec<_>>().join(" "));
            }
        }
        ["--screenshot", ..] => shot::world(&args[1..])?,
        ["--menu", dir, size] => shot::menu(dir, size)?,
        ["--calme"] => window::run(None, true)?,
        ["--calme", id] | [id, "--calme"] => window::run(Some(known(id)?), true)?,
        [] => window::run(None, false)?,
        [id] if !id.starts_with('-') => window::run(Some(known(id)?), false)?,
        _ => return Err(HELP.into()),
    }
    Ok(())
}
fn main() {
    env_logger::init();
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
