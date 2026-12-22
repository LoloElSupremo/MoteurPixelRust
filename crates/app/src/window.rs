//! La fenêtre : écran, souris, doigts et clavier.

use crate::menu::{rgb, Menu};
use crate::visit::Visit;
use pixel_engine::render::{Blit, Gpu, Layer, Renderer};
use pixel_engine::studio::STUDIO;
use pixel_engine::wgpu;
use pixel_worlds::WORLDS;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{CursorIcon, Fullscreen, Theme, Window, WindowId};

const TITLE: &str = "Moteur Pixel";
const MOUSE: u64 = u64::MAX;

/// Ouvre la fenêtre, sur le menu ou directement sur un monde.
pub fn run(world: Option<usize>, still: bool) -> Result<(), String> {
    let events = EventLoop::new().map_err(|e| format!("pas d'écran : {e}"))?;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(events.owned_display_handle())));
    let mut app = App { instance, start: world, still, open: None, error: None };
    events.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}

struct App {
    instance: wgpu::Instance,
    start: Option<usize>,
    still: bool,
    open: Option<Open>,
    error: Option<String>,
}
struct Open {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    blit: Blit,
    visit: Visit,
    menu: Menu,
    /// Dernière image du menu.
    sheet: Option<wgpu::Texture>,
    born: Instant,
    last: Instant,
    pointer: [f64; 2],
    /// Doigt posé sur le menu : départ et dernière position.
    swipe: Option<(u64, [f64; 2], [f64; 2])>,
    /// Touches de marche enfoncées : avant, gauche, arrière, droite.
    steps: [bool; 4],
}

impl App {
    fn create(&self, events: &ActiveEventLoop) -> Result<Open, String> {
        let look = Window::default_attributes()
            .with_title(TITLE)
            .with_inner_size(LogicalSize::new(1440.0, 860.0))
            .with_min_inner_size(LogicalSize::new(360.0, 360.0))
            .with_theme(Some(Theme::Dark));
        let window = Arc::new(events.create_window(look).map_err(|e| e.to_string())?);
        let surface = self.instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let gpu = pollster::block_on(Gpu::new(self.instance.clone(), Some(&surface)))?;
        let size = window.inner_size();
        let mut config = surface.get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1)).ok_or("la carte graphique ne sait pas dessiner dans cette fenêtre")?;
        // les images sont déjà en sRGB
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        if let Some(f) = formats.into_iter().find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm)) {
            config.format = f;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&gpu.device, &config);
        let blit = Blit::new(&gpu, config.format);
        let now = Instant::now();
        let visit = Visit::new(Renderer::new(Arc::new(gpu)), self.still);
        let mut open = Open { window, surface, config, blit, visit, menu: Menu::new(), sheet: None, born: now, last: now, pointer: [0.0; 2], swipe: None, steps: [false; 4] };
        open.resize(size);
        if let Some(i) = self.start {
            open.menu.alpha = 0.0;
            open.enter(i);
        }
        Ok(open)
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.open.is_none() {
            match self.create(events) {
                Ok(o) => {
                    o.window.request_redraw();
                    self.open = Some(o);
                }
                Err(e) => {
                    self.error = Some(e);
                    events.exit();
                }
            }
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(o) = &mut self.open else { return };
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(e) = o.draw() {
                    self.error = Some(e);
                    events.exit();
                }
            }
            event => {
                o.handle(event);
                if !o.asleep() {
                    o.window.request_redraw();
                }
            }
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        // derrière un menu immobile, il n'y a rien à redessiner
        let Some(o) = &self.open else { return };
        events.set_control_flow(ControlFlow::Wait);
        if !o.asleep() {
            o.window.request_redraw();
        }
    }
}

impl Open {
    fn now(&self) -> f64 {
        self.born.elapsed().as_secs_f64()
    }
    fn asleep(&self) -> bool {
        self.config.width == 0 || (!self.visit.awake() && !self.menu.moving() && self.menu.missing().is_none() && self.sheet.is_some())
    }
    fn resize(&mut self, s: PhysicalSize<u32>) {
        (self.config.width, self.config.height) = (s.width, s.height);
        if s.width == 0 || s.height == 0 {
            self.config.width = 0; // fenêtre réduite
            return;
        }
        let dpr = self.window.scale_factor();
        self.surface.configure(&self.visit.renderer.gpu.device, &self.config);
        self.visit.resize(s.width, s.height, dpr);
        self.menu.resize(s.width, s.height, dpr);
    }
    fn enter(&mut self, i: usize) {
        self.menu.hide();
        self.visit.enter(i);
        self.window.set_title(WORLDS[i].name);
        self.window.set_cursor(CursorIcon::Grab);
        self.menu.focus = None;
        self.swipe = None;
        self.steps = [false; 4];
    }
    fn leave(&mut self) {
        if !self.menu.open {
            self.visit.leave();
            self.menu.show();
            self.menu.point(Some(self.pointer));
            self.window.set_title(TITLE);
            self.window.set_cursor(CursorIcon::Default);
        }
    }

    fn handle(&mut self, event: WindowEvent) {
        let now = self.now();
        match event {
            WindowEvent::Resized(s) => self.resize(s),
            WindowEvent::ScaleFactorChanged { .. } => self.resize(self.window.inner_size()),
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = [position.x, position.y];
                if self.menu.open {
                    let on = self.menu.point(Some(self.pointer)).is_some();
                    self.window.set_cursor(if on { CursorIcon::Pointer } else { CursorIcon::Default });
                } else {
                    self.visit.drag(MOUSE, self.pointer, now);
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.menu.point(None);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed if self.menu.open => self.swipe = Some((MOUSE, self.pointer, self.pointer)),
                ElementState::Pressed => {
                    self.visit.press(MOUSE, self.pointer, now);
                    self.window.set_cursor(CursorIcon::Grabbing);
                }
                ElementState::Released => self.lift(MOUSE, self.pointer),
            },
            WindowEvent::MouseWheel { delta, .. } => {
                // en pixels d'interface, un cran valant cent
                let d = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y as f64 * 100.0,
                    MouseScrollDelta::PixelDelta(p) => p.y / self.window.scale_factor(),
                };
                if self.menu.open {
                    self.menu.scroll_by(-d * self.window.scale_factor());
                } else {
                    self.visit.zoom((d * 0.0013).exp(), self.pointer);
                }
            }
            WindowEvent::PinchGesture { delta, .. } if !self.menu.open && delta.is_finite() => self.visit.zoom((1.0 + delta).max(0.1), self.pointer),
            WindowEvent::Touch(t) => {
                let at = [t.location.x, t.location.y];
                match t.phase {
                    TouchPhase::Started if self.menu.open => self.swipe = Some((t.id, at, at)),
                    TouchPhase::Started => self.visit.press(t.id, at, now),
                    TouchPhase::Moved => {
                        if let Some((id, _, last)) = &mut self.swipe {
                            if *id == t.id {
                                let d = last[1] - at[1];
                                *last = at;
                                self.menu.scroll_by(d);
                            }
                        }
                        self.visit.drag(t.id, at, now);
                    }
                    TouchPhase::Ended => self.lift(t.id, at),
                    TouchPhase::Cancelled => {
                        self.swipe = None;
                        self.visit.release(t.id, now);
                    }
                }
            }
            WindowEvent::KeyboardInput { event: key, .. } => {
                self.step(key.physical_key, key.state == ElementState::Pressed);
                if key.state == ElementState::Pressed {
                    self.key(key.logical_key, key.repeat);
                }
            }
            WindowEvent::Focused(false) => {
                self.visit.release(MOUSE, now);
                self.steps = [false; 4];
                self.visit.stride([0.0; 2]);
            }
            _ => {}
        }
    }
    /// Un doigt ou le bouton se lève : fin du geste, ou clic sur une carte.
    fn lift(&mut self, id: u64, at: [f64; 2]) {
        self.visit.release(id, self.now());
        if !self.menu.open && !self.visit.dragging() {
            self.window.set_cursor(CursorIcon::Grab);
        }
        let Some((_, from, _)) = self.swipe.take_if(|s| s.0 == id) else { return };
        let near = (from[0] - at[0]).hypot(from[1] - at[1]) < 8.0 * self.window.scale_factor();
        if let Some(i) = self.menu.at(at).filter(|i| self.menu.open && near && self.menu.at(from) == Some(*i)) {
            self.enter(i);
        }
    }
    /// Marche au clavier. Les touches comptent par leur place : ZQSD ou WASD selon le clavier.
    fn step(&mut self, key: PhysicalKey, down: bool) {
        let Some(i) = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD].iter().position(|k| key == PhysicalKey::Code(*k)) else { return };
        self.steps[i] = down && !self.menu.open;
        let on = |i: usize| self.steps[i] as i32 as f64;
        self.visit.stride([on(3) - on(1), on(0) - on(2)]);
    }
    fn key(&mut self, key: Key, repeat: bool) {
        use NamedKey::*;
        let menu = self.menu.open;
        match key {
            Key::Named(Escape) if !repeat => self.leave(),
            Key::Named(F11) if !repeat => {
                let full = self.window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                self.window.set_fullscreen(full);
            }
            Key::Named(ArrowLeft) if menu => self.menu.step(-1),
            Key::Named(ArrowRight) if menu => self.menu.step(1),
            Key::Named(ArrowUp) if menu => self.menu.step(-3),
            Key::Named(ArrowDown) if menu => self.menu.step(3),
            Key::Named(Enter | Space) if menu && !repeat => {
                if let Some(i) = self.menu.focus {
                    self.enter(i);
                }
            }
            Key::Named(ArrowLeft) => self.visit.turn(0.26, 0.0),
            Key::Named(ArrowRight) => self.visit.turn(-0.26, 0.0),
            Key::Named(ArrowUp) => self.visit.turn(0.0, 0.13),
            Key::Named(ArrowDown) => self.visit.turn(0.0, -0.13),
            Key::Character(c) if c.eq_ignore_ascii_case("e") && !menu && !repeat => self.visit.event(),
            _ => {}
        }
    }

    fn draw(&mut self) -> Result<(), String> {
        if self.config.width == 0 {
            return Ok(());
        }
        let dt = self.last.elapsed().as_secs_f64().min(0.05);
        self.last = Instant::now();
        let gpu = self.visit.renderer.gpu.clone();

        if self.menu.advance(dt) || (self.sheet.is_none() && self.menu.alpha > 0.0) {
            self.sheet = Some(sheet(&gpu, &self.menu));
        }
        let world = self.visit.awake().then(|| (self.visit.frame(dt), self.visit.view.canvas.px, self.visit.drawn()));

        use wgpu::CurrentSurfaceTexture::*;
        let target = match self.surface.get_current_texture() {
            Success(t) | Suboptimal(t) => t,
            Outdated | Lost => {
                self.surface.configure(&gpu.device, &self.config);
                return Ok(());
            }
            Timeout => return Ok(()),
            Occluded => {
                std::thread::sleep(Duration::from_millis(50)); // fenêtre cachée : inutile de se presser
                return Ok(());
            }
            Validation => return Err("la fenêtre refuse l'image".into()),
        };
        let mut layers = vec![];
        if let Some((image, px, smooth)) = &world {
            layers.push(Layer { image, px: *px, smooth: *smooth, alpha: 1.0 });
        }
        if let Some(image) = self.sheet.as_ref().filter(|_| self.menu.alpha > 0.0) {
            layers.push(Layer { image, px: 1.0, smooth: false, alpha: self.menu.alpha });
        }
        let mut e = gpu.device.create_command_encoder(&Default::default());
        self.blit.draw(&gpu, &mut e, &target.texture.create_view(&Default::default()), rgb(STUDIO.far), &layers);
        gpu.queue.submit([e.finish()]);
        self.window.pre_present_notify();
        gpu.queue.present(target);

        // une vignette par image, quand plus rien ne bouge
        if self.menu.open && !self.visit.awake() && self.menu.alpha == 1.0 {
            if let Some((i, size)) = self.menu.missing() {
                let image = self.visit.cover(i, size);
                self.menu.set_cover(i, image);
            }
        }
        Ok(())
    }
}

/// Envoie l'image du menu à la carte graphique.
fn sheet(gpu: &Gpu, menu: &Menu) -> wgpu::Texture {
    gpu.picture(menu.draw().as_raw(), menu.size.0, menu.size.1)
}
