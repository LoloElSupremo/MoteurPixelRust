//! Captures sans fenêtre.

use crate::menu::Menu;
use crate::visit::Visit;
use pixel_engine::glam::DVec3;
use pixel_engine::render::{Cut, Gpu, Renderer, Shot};
use pixel_engine::view::{Pose, View};
use pixel_engine::world::Tick;
use pixel_worlds::WORLDS;
use std::sync::Arc;

pub fn open() -> Result<Renderer, String> {
    let instance = pixel_engine::wgpu::Instance::new(pixel_engine::wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let gpu = pollster::block_on(Gpu::new(instance, None))?;
    Ok(Renderer::new(Arc::new(gpu)))
}

fn parse(size: &str) -> Result<(u32, u32), String> {
    size.split_once('x')
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .filter(|&(w, h)| w > 0 && h > 0)
        .ok_or_else(|| "taille attendue : 960x800".into())
}

/// Le menu, puis chaque vignette à part.
pub fn menu(dir: &str, size: &str) -> Result<(), String> {
    let (w, h) = parse(size)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir} : {e}"))?;
    let mut visit = Visit::new(open()?, true);
    let mut menu = Menu::new();
    menu.resize(w, h, 1.0);
    while let Some((i, size)) = menu.missing() {
        let cover = visit.cover(i, size);
        let path = format!("{dir}/{}.png", WORLDS[i].id);
        cover.save(&path).map_err(|e| format!("{path} : {e}"))?;
        menu.set_cover(i, cover);
    }
    let path = format!("{dir}/menu.png");
    menu.draw().save(&path).map_err(|e| format!("{path} : {e}"))?;
    println!("{path}");
    Ok(())
}

pub fn world(args: &[String]) -> Result<(), String> {
    let [world, dir, size, shots @ ..] = args else { return Err("il manque un monde, un dossier ou une taille".into()) };
    let meta = pixel_worlds::find(world).ok_or_else(|| format!("monde inconnu : {world}"))?;
    let (w, h) = parse(size)?;
    let time: f64 = std::env::var("T").ok().and_then(|t| t.parse().ok()).unwrap_or(10.0);
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir} : {e}"))?;

    let mut renderer = open()?;
    let mut world = (meta.build)();
    world.grow(20.0);
    let mut view = View::new();
    view.look_at(world.stage.drawn());
    view.survey(world.stage.zone);
    view.resize(w, h, 1.0);
    // une image pendant l'intro : certaines choses s'arrêtent avec elle
    world.update(Tick { time: 40.2, dt: 0.0, age: 5.9, bob: 0.0, yaw: 0.0, held: true });
    // `HERO=x,z` : le héros s'y rend d'abord, comme si l'on avait cliqué là
    let hero: Option<Vec<f64>> = std::env::var("HERO").ok().and_then(|p| p.split(',').map(|v| v.parse().ok()).collect());
    if let Some([x, z]) = hero.as_deref() {
        world.stage.scene.at(world.stage.root, 0.0, 0.0, 0.0);
        world.life.go(DVec3::new(*x, 40.0, *z), DVec3::NEG_Y);
        for i in 0..900 {
            world.update(Tick { time: i as f64 * 0.05, dt: 0.05, age: 20.0, bob: 0.0, yaw: view.now.yaw, held: true });
        }
    }
    // `EVENT=n` : déclenche le grand événement n images avant la capture
    let event: Option<i32> = std::env::var("EVENT").ok().and_then(|n| n.parse().ok());
    if event.is_some() {
        world.life.event();
    }
    for i in (0..event.unwrap_or(60)).rev() {
        world.stage.scene.at(world.stage.root, 0.0, 0.0, 0.0);
        world.update(Tick { time: time - i as f64 * 0.05 + 40.0, dt: 0.05, age: 20.0, bob: 0.0, yaw: view.now.yaw, held: true });
    }
    for s in shots {
        let (name, v) = s.split_once(':').unwrap_or((s, ""));
        let v: Vec<f64> = match meta.views.iter().find(|m| m.0 == name) {
            Some(m) if v.is_empty() => m.1.to_vec(),
            _ => v.split(',').map(|x| x.parse().map_err(|_| format!("vue mal écrite : {s}"))).collect::<Result<_, _>>()?,
        };
        let [yaw, pitch, zoom, x, y, z] = v[..] else { return Err(format!("vue mal écrite : {s}")) };
        view.jump(Pose { yaw, pitch, zoom }, DVec3::new(x, y, z));
        let shot = Shot { camera: view.camera(time, false), time, age: 20.0, show: 1.0, lamps: 1.0, cut: Cut::No };
        let image = renderer.draw(Some(&world.stage), &shot, view.canvas.w, view.canvas.h);
        save(&renderer.gpu.read(&image), view.canvas.w, view.canvas.h, view.canvas.px as u32, w, h, &format!("{dir}/{name}.png"))?;
        println!("{dir}/{name}.png");
    }
    Ok(())
}

/// Agrandit au pixel près, comme la fenêtre, puis enregistre.
fn save(data: &[u8], cw: u32, _ch: u32, px: u32, w: u32, h: u32, path: &str) -> Result<(), String> {
    let px = px.max(1);
    let img = image::RgbaImage::from_fn(w, h, |x, y| {
        let i = ((y / px * cw + x / px) * 4) as usize;
        image::Rgba([data[i], data[i + 1], data[i + 2], data[i + 3]])
    });
    img.save(path).map_err(|e| format!("{path} : {e}"))
}
