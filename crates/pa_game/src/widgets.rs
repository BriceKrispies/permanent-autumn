//! Buttons, sliders and lists drawn afresh each frame, worked by pointer, keys or gamepad alike.

use crate::controls::Devices;
use crate::hud::{CREAM, DIM, GOLD, INK, Pen, WHITE, fade};
use glam::Vec2;
use pa_render::ui::{Align, Face, Rect};

#[derive(Default)]
pub struct Ui {
    mouse: Vec2,
    down: bool,
    click: bool,
    accept: bool,
    pub back: bool,
    adjust: i32,
    pub wheel: f32,
    focus: Option<Rect>,
    /// Widgets of the last frame and whether they take left and right themselves.
    prev: Vec<(Rect, bool)>,
    now: Vec<(Rect, bool)>,
    drag: Option<Vec2>,
    pub scroll: f32,
    pub sounds: Vec<&'static str>,
    held_nav: f32,
    pub time: f32,
}

fn same(a: Rect, b: Rect) -> bool {
    (a.x - b.x).abs() + (a.y - b.y).abs() < 1.0
}

impl Ui {
    pub fn begin(&mut self, d: &Devices, k: f32, dt: f32) {
        self.time += dt;
        let m = d.pointer / k;
        let moved = m.distance(self.mouse) > 0.5;
        self.mouse = m;
        self.down = d.held.contains("Mouse1");
        self.click = d.pressed.iter().any(|p| p == "Mouse1");
        let hit = |n: &[&str]| d.pressed.iter().any(|p| n.contains(&p.as_str()));
        self.accept = hit(&["Enter", "Space", "NumpadEnter", "PadSouth"]);
        self.back = hit(&["Escape", "PadEast"]);
        self.wheel = d.wheel;
        self.adjust = 0;
        self.prev = std::mem::take(&mut self.now);
        if moved {
            if let Some((r, _)) = self.prev.iter().find(|(r, _)| r.contains(m.x, m.y)) {
                self.set_focus(*r);
            }
        }
        if !self.down {
            self.drag = None;
        }
        let held = |n: &[&str]| n.iter().any(|x| d.held.contains(*x));
        let stick = d.stick_move;
        let mut dir = Vec2::new(
            f32::from(u8::from(
                held(&["ArrowRight", "PadDPadRight"]) || stick.x > 0.6,
            )) - f32::from(u8::from(
                held(&["ArrowLeft", "PadDPadLeft"]) || stick.x < -0.6,
            )),
            f32::from(u8::from(
                held(&["ArrowDown", "PadDPadDown"]) || stick.y < -0.6,
            )) - f32::from(u8::from(held(&["ArrowUp", "PadDPadUp"]) || stick.y > 0.6)),
        );
        if dir == Vec2::ZERO {
            self.held_nav = 0.0;
        } else {
            let first = self.held_nav == 0.0;
            let before = self.held_nav;
            self.held_nav += dt.max(1e-4);
            // Once at first, then repeating.
            if !first && (before < 0.35 || (before * 11.0) as i32 == (self.held_nav * 11.0) as i32)
            {
                dir = Vec2::ZERO;
            }
        }
        if dir != Vec2::ZERO {
            self.steer(dir);
        }
    }

    fn set_focus(&mut self, r: Rect) {
        if !self.focus.is_some_and(|f| same(f, r)) {
            self.sounds.push("ui_move");
        }
        self.focus = Some(r);
    }

    fn steer(&mut self, dir: Vec2) {
        let mid = |r: &Rect| Vec2::new(r.x + r.w / 2.0, r.y + r.h / 2.0);
        let Some(f) = self
            .focus
            .filter(|f| self.prev.iter().any(|(r, _)| same(*r, *f)))
        else {
            if let Some((r, _)) = self.prev.first() {
                self.set_focus(*r);
            }
            return;
        };
        if dir.x != 0.0 && self.prev.iter().any(|(r, s)| *s && same(*r, f)) {
            self.adjust = dir.x as i32;
            return;
        }
        let c = mid(&f);
        let best = self
            .prev
            .iter()
            .filter(|(r, _)| !same(*r, f))
            .filter_map(|(r, _)| {
                let v = mid(r) - c;
                let along = v.dot(dir);
                (along > 4.0).then(|| (along + (v - dir * along).length() * 2.5, *r))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, r)) = best {
            self.set_focus(r);
        }
    }

    /// Where the focus stands, to come back to it.
    pub fn place(&self) -> (Option<Rect>, f32) {
        (self.focus, self.scroll)
    }

    pub fn restore(&mut self, place: (Option<Rect>, f32)) {
        self.reset();
        (self.focus, self.scroll) = place;
    }

    pub fn reset(&mut self) {
        self.focus = None;
        self.scroll = 0.0;
        self.now.clear();
    }

    /// Starts a fresh screen on this widget.
    pub fn prefer(&mut self, r: Rect) {
        if self.focus.is_none() {
            self.focus = Some(r);
        }
    }

    /// Registers an area; returns whether it has the focus.
    pub fn area(&mut self, r: Rect, adjustable: bool) -> bool {
        self.now.push((r, adjustable));
        if self.focus.is_none() {
            self.focus = Some(r);
        }
        self.focus.is_some_and(|f| same(f, r))
    }

    /// Whether the area was chosen this frame.
    pub fn chosen(&mut self, r: Rect, hot: bool) -> bool {
        let yes = hot && (self.accept || self.click && r.contains(self.mouse.x, self.mouse.y));
        if yes {
            self.sounds.push("ui_press");
            self.accept = false;
            self.click = false;
        }
        yes
    }

    pub fn button(&mut self, p: &mut Pen, r: Rect, label: &str, on: bool) -> bool {
        let hot = self.area(r, false);
        p.plate(
            if hot { "plate_hot" } else { "plate" },
            r.x,
            r.y,
            r.w,
            r.h,
            13.0,
            if on { WHITE } else { [0.7, 0.7, 0.74, 1.0] },
        );
        if hot {
            let s = 20.0 + (self.time * 4.0).sin() * 1.5;
            p.turned(
                "diamond",
                r.x + 24.0,
                r.y + r.h / 2.0,
                s,
                0.0,
                if on { GOLD } else { DIM },
            );
        }
        let px = (r.h * 0.46).min(30.0);
        p.text(
            Face::Title,
            px,
            r.x + r.w / 2.0,
            r.y + r.h / 2.0 - px * 0.54,
            Align::Center,
            if !on {
                DIM
            } else if hot {
                GOLD
            } else {
                CREAM
            },
            label,
        );
        self.chosen(r, hot) && on
    }

    fn row(&mut self, p: &mut Pen, r: Rect, label: &str) -> bool {
        let hot = self.area(r, true);
        if hot {
            p.fill(r.x, r.y, r.w, r.h, fade(CREAM, 0.10));
            p.fill(r.x, r.y, 3.0, r.h, GOLD);
        }
        p.text(
            Face::Body,
            21.0,
            r.x + 14.0,
            r.y + r.h / 2.0 - 13.0,
            Align::Left,
            if hot { GOLD } else { CREAM },
            label,
        );
        hot
    }

    pub fn slider(
        &mut self,
        p: &mut Pen,
        r: Rect,
        label: &str,
        v: &mut f32,
        range: (f32, f32),
        show: &str,
    ) -> bool {
        let hot = self.row(p, r, label);
        let (x, w) = (r.x + r.w * 0.52, r.w * 0.34);
        let before = *v;
        let track = Rect::new(x - 10.0, r.y, w + 20.0, r.h);
        if self.click && track.contains(self.mouse.x, self.mouse.y) {
            self.drag = Some(Vec2::new(r.x, r.y));
        }
        if self.drag == Some(Vec2::new(r.x, r.y)) {
            *v = range.0 + ((self.mouse.x - x) / w).clamp(0.0, 1.0) * (range.1 - range.0);
        }
        if hot && self.adjust != 0 {
            *v = (*v + self.adjust as f32 * (range.1 - range.0) / 20.0).clamp(range.0, range.1);
        }
        let t = (*v - range.0) / (range.1 - range.0);
        let y = r.y + r.h / 2.0;
        p.fill(x - 3.0, y - 6.0, w + 6.0, 12.0, INK);
        p.fill(x, y - 3.0, w, 6.0, [0.30, 0.30, 0.40, 1.0]);
        p.bar("fill_resource", x, y - 3.0, w, 6.0, t);
        p.turned(
            "diamond",
            x + w * t,
            y,
            24.0,
            0.0,
            if hot { GOLD } else { WHITE },
        );
        p.text(
            Face::Body,
            19.0,
            r.x + r.w - 12.0,
            y - 12.0,
            Align::Right,
            CREAM,
            show,
        );
        before != *v
    }

    /// Choice among names; left and right or a click move on.
    pub fn cycle(
        &mut self,
        p: &mut Pen,
        r: Rect,
        label: &str,
        at: &mut usize,
        names: &[&str],
    ) -> bool {
        let hot = self.row(p, r, label);
        let step = if self.chosen(r, hot) {
            1
        } else if hot {
            self.adjust
        } else {
            0
        };
        if step != 0 {
            *at = (*at as i32 + step).rem_euclid(names.len() as i32) as usize;
            self.sounds.push("ui_adjust");
        }
        let c = r.x + r.w * 0.76;
        p.text(
            Face::Body,
            21.0,
            c,
            r.y + r.h / 2.0 - 13.0,
            Align::Center,
            if hot { GOLD } else { CREAM },
            names[*at],
        );
        for (s, a) in [(-1.0, std::f32::consts::PI), (1.0, 0.0)] {
            p.turned(
                "map_player",
                c + s * r.w * 0.2,
                r.y + r.h / 2.0,
                14.0,
                a + std::f32::consts::FRAC_PI_2,
                fade(WHITE, if hot { 1.0 } else { 0.5 }),
            );
        }
        step != 0
    }

    pub fn toggle(&mut self, p: &mut Pen, r: Rect, label: &str, v: &mut bool) -> bool {
        let mut i = usize::from(*v);
        let c = self.cycle(p, r, label, &mut i, &["Off", "On"]);
        *v = i == 1;
        c
    }

    /// Scroll offset for content taller than its window, keeping the focused widget in view.
    pub fn scrolled(&mut self, view: Rect, content: f32) -> f32 {
        self.scroll -= self.wheel * 70.0;
        if let Some(f) = self.focus
            && !view.contains(self.mouse.x, self.mouse.y)
            && f.x >= view.x
            && f.x < view.x + view.w
        {
            if f.y < view.y {
                self.scroll -= (view.y - f.y) * 0.4;
                self.focus = Some(f);
            } else if f.y + f.h > view.y + view.h {
                self.scroll += (f.y + f.h - view.y - view.h) * 0.4;
            }
        }
        self.scroll = self.scroll.clamp(0.0, (content - view.h).max(0.0));
        self.scroll
    }
}

/// Titled sheet that menus are written on. Returns its inner area.
pub fn sheet(p: &mut Pen, w: f32, h: f32, title: &str) -> Rect {
    let w = w.min(p.w - 40.0);
    let h = h.min(p.h - 40.0);
    let (x, y) = ((p.w - w) / 2.0, (p.h - h) / 2.0 + 14.0);
    p.plate("panel", x, y, w, h, 22.0, WHITE);
    let tw = p.width(Face::Title, 38.0, title);
    p.plate(
        "plate",
        p.w / 2.0 - tw / 2.0 - 46.0,
        y - 30.0,
        tw + 92.0,
        62.0,
        16.0,
        WHITE,
    );
    p.text(
        Face::Title,
        38.0,
        p.w / 2.0,
        y - 24.0,
        Align::Center,
        CREAM,
        title,
    );
    for s in [-1.0, 1.0] {
        p.turned(
            "diamond",
            p.w / 2.0 + s * (tw / 2.0 + 24.0),
            y + 1.0,
            18.0,
            0.0,
            GOLD,
        );
    }
    Rect::new(x + 30.0, y + 50.0, w - 60.0, h - 76.0)
}
