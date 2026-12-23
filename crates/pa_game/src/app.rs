//! The window: surface, devices and frame pacing around `Game`.

use crate::controls::Devices;
use crate::game::Game;
use crate::profile::Profile;
use anyhow::{Context, Result};
use glam::Vec2;
use pa_render::{Gpu, Renderer};
use std::path::PathBuf;
use std::sync::Arc;
use web_time::{Duration, Instant};
use wgpu::{CurrentSurfaceTexture as Got, PresentMode, Surface, SurfaceConfiguration};
use winit::application::ApplicationHandler;
use winit::event::{
    DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

struct Open {
    window: Arc<Window>,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    game: Game,
    grabbed: bool,
    #[cfg(target_arch = "wasm32")]
    wanted: bool,
}

/// What must exist before the event loop starts: a browser hands out its GPU only to code that can wait.
#[cfg(target_arch = "wasm32")]
pub struct Stage {
    pub canvas: web_sys::HtmlCanvasElement,
    pub surface: Surface<'static>,
    pub gpu: Gpu,
}

struct App {
    #[cfg(target_arch = "wasm32")]
    stage: Option<Stage>,
    assets: PathBuf,
    open: Option<Open>,
    devices: Devices,
    pads: Option<gilrs::Gilrs>,
    last: Instant,
    focused: bool,
    error: Option<anyhow::Error>,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run(assets: PathBuf) -> Result<()> {
    let events = EventLoop::new()?;
    events.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(assets);
    events.run_app(&mut app)?;
    app.error.map_or(Ok(()), Err)
}

/// Returns at once; the browser calls the game from then on.
#[cfg(target_arch = "wasm32")]
pub fn run(assets: PathBuf, stage: Stage) -> Result<()> {
    use winit::platform::web::EventLoopExtWebSys;
    let events = EventLoop::new()?;
    events.set_control_flow(ControlFlow::Wait);
    let mut app = App::new(assets);
    app.stage = Some(stage);
    events.spawn_app(app);
    Ok(())
}

impl App {
    fn new(assets: PathBuf) -> App {
        let pads = gilrs::Gilrs::new()
            .map_err(|e| log::warn!("no gamepads: {e}"))
            .ok();
        App {
            #[cfg(target_arch = "wasm32")]
            stage: None,
            assets,
            open: None,
            devices: Devices::default(),
            pads,
            last: Instant::now(),
            focused: true,
            error: None,
        }
    }
}

fn present_mode(vsync: bool, modes: &[PresentMode]) -> PresentMode {
    let order: &[PresentMode] = if vsync {
        &[PresentMode::Fifo]
    } else {
        &[PresentMode::Mailbox, PresentMode::Immediate]
    };
    *order
        .iter()
        .find(|m| modes.contains(m))
        .unwrap_or(&PresentMode::Fifo)
}

/// Whether the browser currently gives the mouse to the game.
#[cfg(target_arch = "wasm32")]
fn mouse_is_held() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.pointer_lock_element().is_some())
}

impl Open {
    #[cfg(target_arch = "wasm32")]
    fn new(el: &ActiveEventLoop, assets: &std::path::Path, stage: Stage) -> Result<Open> {
        use winit::platform::web::WindowAttributesExtWebSys;
        let attrs = Window::default_attributes().with_canvas(Some(stage.canvas));
        let window = Arc::new(el.create_window(attrs)?);
        Open::with(window, stage.surface, stage.gpu, assets, Profile::load())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn new(el: &ActiveEventLoop, assets: &std::path::Path) -> Result<Open> {
        let profile = Profile::load();
        let s = &profile.settings;
        let attrs = Window::default_attributes()
            .with_title("Permanent Autumn")
            .with_inner_size(winit::dpi::LogicalSize::new(1600, 900))
            .with_fullscreen(s.fullscreen.then_some(Fullscreen::Borderless(None)));
        let window = Arc::new(el.create_window(attrs)?);
        let instance = pa_render::gpu::instance();
        let surface = instance.create_surface(window.clone())?;
        let gpu = Gpu::new(instance, Some(&surface))?;
        Open::with(window, surface, gpu, assets, profile)
    }

    fn with(
        window: Arc<Window>,
        surface: Surface<'static>,
        gpu: Gpu,
        assets: &std::path::Path,
        profile: Profile,
    ) -> Result<Open> {
        let s = &profile.settings;
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .or(caps.formats.first().copied())
            .context("the display offers no format")?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .context("the display cannot be drawn to")?;
        // A browser offers no sRGB canvas, only sRGB views of a plain one.
        config.format = format;
        let format = format.add_srgb_suffix();
        if format != config.format {
            config.view_formats = vec![format];
        }
        config.present_mode = present_mode(s.vsync, &caps.present_modes);
        config.desired_maximum_frame_latency = 1;
        surface.configure(&gpu.device, &config);
        let renderer = Renderer::new(gpu, assets, s.quality.clone(), format)?;
        let sounds = crate::sounds::Sounds::new(assets, true);
        Ok(Open {
            window,
            surface,
            config,
            game: Game::new(renderer, profile, sounds),
            grabbed: false,
            #[cfg(target_arch = "wasm32")]
            wanted: false,
        })
    }

    /// A browser may refuse the mouse, and takes it away on Escape without telling the game of the key.
    #[cfg(target_arch = "wasm32")]
    fn grab(&mut self, on: bool, d: &mut Devices) {
        let held = mouse_is_held();
        if on && self.grabbed && !held {
            self.grabbed = false;
            if !d.pressed.iter().any(|k| k == "Escape") {
                d.pressed.push("Escape".into());
            }
            return;
        }
        let fresh = on && !self.wanted;
        self.wanted = on;
        if on && !held && (fresh || d.pressed.iter().any(|k| k.starts_with("Mouse"))) {
            let _ = self.window.set_cursor_grab(CursorGrabMode::Locked);
        } else if !on && held {
            let _ = self.window.set_cursor_grab(CursorGrabMode::None);
        }
        self.window.set_cursor_visible(!on);
        self.grabbed = held && on;
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn grab(&mut self, on: bool, _: &mut Devices) {
        if on != self.grabbed {
            let done = if on {
                self.window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
            } else {
                self.window.set_cursor_grab(CursorGrabMode::None)
            };
            if let Err(e) = done {
                log::warn!("cursor: {e}");
            }
            self.window.set_cursor_visible(!on);
            self.grabbed = on;
        }
    }

    fn reconfigure(&mut self) {
        let gpu = &self.game.renderer.gpu;
        let s = &self.game.profile.settings;
        self.config.present_mode = present_mode(
            s.vsync,
            &self.surface.get_capabilities(&gpu.adapter).present_modes,
        );
        self.surface.configure(&gpu.device, &self.config);
        let want = s.fullscreen;
        if self.window.fullscreen().is_some() != want {
            self.window
                .set_fullscreen(want.then_some(Fullscreen::Borderless(None)));
        }
    }
}

fn poll_pads(pads: &mut gilrs::Gilrs, d: &mut Devices) {
    use gilrs::{Axis, EventType};
    while let Some(e) = pads.next_event() {
        match e.event {
            EventType::ButtonPressed(b, _) => d.press(&format!("Pad{b:?}")),
            EventType::ButtonReleased(b, _) => d.release(&format!("Pad{b:?}")),
            _ => {}
        }
    }
    let round = |v: Vec2| {
        let l = v.length();
        if l < 0.16 {
            Vec2::ZERO
        } else {
            v / l * ((l - 0.16) / 0.84).min(1.0)
        }
    };
    if let Some((_, g)) = pads.gamepads().next() {
        d.stick_move = round(Vec2::new(
            g.value(Axis::LeftStickX),
            g.value(Axis::LeftStickY),
        ));
        d.stick_look = round(Vec2::new(
            g.value(Axis::RightStickX),
            g.value(Axis::RightStickY),
        ));
        if d.stick_move != Vec2::ZERO || d.stick_look != Vec2::ZERO {
            d.pad = true;
        }
    } else {
        d.stick_move = Vec2::ZERO;
        d.stick_look = Vec2::ZERO;
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.open.is_none() {
            #[cfg(target_arch = "wasm32")]
            let made = match self.stage.take() {
                Some(s) => Open::new(el, &self.assets, s),
                None => return,
            };
            #[cfg(not(target_arch = "wasm32"))]
            let made = Open::new(el, &self.assets);
            match made {
                Ok(o) => self.open = Some(o),
                Err(e) => {
                    log::error!("{e:#}");
                    self.error = Some(e);
                    el.exit();
                }
            }
            self.last = Instant::now();
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event
            && self.focused
        {
            self.devices.motion += Vec2::new(delta.0 as f32, delta.1 as f32);
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(o) = &mut self.open else { return };
        let d = &mut self.devices;
        match event {
            WindowEvent::CloseRequested => {
                o.game.keep();
                el.exit();
            }
            WindowEvent::Focused(f) => {
                self.focused = f;
                if !f {
                    d.held.clear();
                    o.grab(false, d);
                    // A page can be closed without a word, so what matters is kept now.
                    if cfg!(target_arch = "wasm32") {
                        o.game.keep();
                    }
                    // Looking away rests the game.
                    if o.game.playing() {
                        d.pressed.push("Escape".into());
                    }
                }
            }
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                o.config.width = s.width;
                o.config.height = s.height;
                o.surface.configure(&o.game.renderer.gpu.device, &o.config);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let name = format!("{code:?}");
                    match event.state {
                        ElementState::Pressed => {
                            if let Some(t) = &event.text {
                                d.typed.push_str(t);
                            }
                            if event.repeat && name == "Backspace" {
                                d.pressed.push(name);
                            } else {
                                d.press(&name);
                            }
                        }
                        ElementState::Released => d.release(&name),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                d.pointer = Vec2::new(position.x as f32, position.y as f32)
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let name = match button {
                    MouseButton::Left => "Mouse1".to_string(),
                    MouseButton::Right => "Mouse2".to_string(),
                    MouseButton::Middle => "Mouse3".to_string(),
                    MouseButton::Back => "Mouse4".to_string(),
                    MouseButton::Forward => "Mouse5".to_string(),
                    MouseButton::Other(n) => format!("Mouse{n}"),
                };
                if state == ElementState::Pressed {
                    d.press(&name)
                } else {
                    d.release(&name)
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                d.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 60.0,
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(p) = &mut self.pads {
                    poll_pads(p, d);
                }
                let limit = o.game.profile.settings.fps_limit;
                if limit > 0 && cfg!(not(target_arch = "wasm32")) {
                    let next = self.last + Duration::from_secs_f64(1.0 / f64::from(limit));
                    let now = Instant::now();
                    if next > now {
                        std::thread::sleep(next - now);
                    }
                }
                let now = Instant::now();
                let dt = (now - self.last).as_secs_f32().min(0.1);
                self.last = now;
                let playing = self.focused && o.game.playing();
                o.grab(playing, d);
                let tex = match o.surface.get_current_texture() {
                    Got::Success(t) | Got::Suboptimal(t) => t,
                    Got::Outdated | Got::Lost => {
                        o.surface.configure(&o.game.renderer.gpu.device, &o.config);
                        return;
                    }
                    _ => return,
                };
                let view = tex.texture.create_view(&wgpu::TextureViewDescriptor {
                    format: Some(o.config.format.add_srgb_suffix()),
                    ..Default::default()
                });
                let wants = o
                    .game
                    .frame(dt, d, &view, (o.config.width, o.config.height));
                o.window.pre_present_notify();
                o.game.renderer.gpu.queue.present(tex);
                d.end_frame();
                if wants.settings_changed {
                    o.reconfigure();
                }
                if wants.quit {
                    o.game.keep();
                    el.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(o) = &self.open {
            o.window.request_redraw();
        }
    }
}
