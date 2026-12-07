//! The tree window: the tree swaying in the wind with its blinking lights and glowing star,
//! presents, a little snow, the YukaTech logo under it, the bell under the pointer, and the
//! countdown box, which is also the handle to drag the tree along the bottom of the screen.

use crate::draw::{circle, color, ellipse, hex};
use crate::images::{self, Swinging};
use crate::layout::*;
use crate::platform::{self, Area, Desktop, NativeWindow, Platform, SavedPlace};
use chrono::{Local, NaiveDateTime};
use gpui::{
    Bounds, ContentMask, Context, CursorStyle, FontWeight, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, Render, RenderImage, SharedString, Styled, Task,
    Window, canvas, div, point, px, size,
};
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

const STRIP: f32 = 2.0; // the sway is drawn in strips this tall

pub struct Tree {
    desktop: Rc<Desktop>,
    native: Option<NativeWindow>,
    title: String,
    year: i32, // the year counted down to
    target: NaiveDateTime,
    end: NaiveDateTime,
    installed: bool, // remembers its place and removes itself at the end (not in the trial)
    caption: SharedString,
    clock: SharedString,
    last_second: i64,

    tree: Arc<RenderImage>,
    gifts: Arc<RenderImage>,
    bell: Rc<Swinging>,
    star: Arc<RenderImage>,
    logo: Arc<RenderImage>,
    lights: Rc<Vec<(f32, f32, f64)>>, // x, y, phase

    rnd: Rnd,
    flakes: Vec<[f32; 6]>, // x, y, radius, fall speed, sway phase, opacity
    drops: Vec<[f32; 5]>,  // x, y, vx, vy, radius: snow knocked off the branches
    shake: f32,            // extra sway from the mouse, in degrees
    drop_budget: f32,      // fractional drops carried to the next frame
    last_mouse: Option<(f32, f32, f64)>,
    next_mouse_read: f64,
    bell_at: Option<(f32, f32)>, // pointer position while it is on the tree

    start: Instant,
    last: f64,
    t: f64,

    scale: f32,
    position: (f32, f32), // window position on the screen
    grab_x: Option<f32>,  // dragging: where in the window the box was grabbed
    _animation: Task<()>,
}

/// Bottom edge of a work area, left-right as close to `x` as fits.
pub fn on_bottom(a: Area, x: f32) -> (f32, f32) {
    let x = x.min(a.x + a.w - W).max(a.x).round();
    (x, (a.y + a.h - H - CORNER).round())
}

/// Where the tree starts: where the user last left it, on whichever monitor that was;
/// otherwise the bottom-right corner of the main screen.
pub fn start_position(areas: &[Area], installed: bool) -> (f32, f32) {
    let main = areas[0];
    match if installed { Desktop::load_place() } else { None } {
        Some(SavedPlace::At(x, y)) => {
            on_bottom(platform::area_at(areas, x, y).unwrap_or(main), x - W / 2.0)
        }
        Some(SavedPlace::FromRight(o)) => on_bottom(main, main.x + main.w - W - o),
        None => on_bottom(main, main.x + main.w - W - CORNER),
    }
}

impl Tree {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        desktop: Rc<Desktop>,
        title: String,
        year: i32,
        target: NaiveDateTime,
        end: NaiveDateTime,
        installed: bool,
        position: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let s = window.scale_factor();
        let bell = images::load(images::BELL, BELL_W, BELL_H, s);
        let logo = images::load(images::LOGO, LOGO_W, LOGO_H, s);
        // The star, cut out of a bigger copy of the tree.
        let big = images::load(images::TREE, TREE_W * STAR_SCALE, TREE_H * STAR_SCALE, s);
        let (rx, ry, rw, rh) = STAR_RECT;
        let k = STAR_SCALE;
        let star = images::crop(&big, rx * k, ry * k, rw * k, rh * k, s);
        let lights = LIGHTS
            .chunks_exact(2)
            .enumerate()
            .map(|(n, xy)| (xy[0], xy[1], (n % 3) as f64 * 2.0 * PI / 3.0 + (n as f64 * 0.37) % 0.6))
            .collect();
        let mut rnd = Rnd::new();
        let flakes = (0..30)
            .map(|_| {
                [
                    rnd.f() * W,
                    rnd.f() * GROUND_Y,
                    1.0 + rnd.f() * 1.5,
                    10.0 + rnd.f() * 23.0,
                    rnd.f() * std::f32::consts::TAU,
                    (150.0 + rnd.f() * 100.0) / 255.0,
                ]
            })
            .collect();

        let mut tree = Tree {
            desktop,
            native: None,
            title,
            year,
            target,
            end,
            installed,
            caption: "".into(),
            clock: "".into(),
            last_second: -1,
            tree: images::single(images::load(images::TREE, TREE_W, TREE_H, s)),
            gifts: images::single(images::load(images::GIFTS, GIFTS_W, GIFTS_H, s)),
            // the bell swings up to 12° + 3° per degree of shake (at most 8): ±36°
            bell: Rc::new(Swinging::new(&bell, BELL_TIP, (108.0, 70.0), (54.0, 15.0), 36.0, 1.5, s)),
            star: images::single(star),
            logo: images::single(logo),
            lights: Rc::new(lights),
            rnd,
            flakes,
            drops: Vec::new(),
            shake: 0.0,
            drop_budget: 0.0,
            last_mouse: None,
            next_mouse_read: 0.0,
            bell_at: None,
            start: Instant::now(),
            last: 0.0,
            t: 0.0,
            scale: s,
            position,
            grab_x: None,
            _animation: Task::ready(()),
        };
        tree.update_clock(cx);
        tree._animation = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(33)).await;
                let alive = this.update(cx, |tree, cx| {
                    tree.step(cx);
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        tree
    }

    fn place_on(&mut self, a: Area, x: f32) {
        let p = on_bottom(a, x);
        if p != self.position {
            self.position = p;
            if let Some(native) = &self.native {
                self.desktop.move_to(native, p.0, p.1, self.scale);
            }
        }
    }

    fn step(&mut self, cx: &mut Context<Self>) {
        let now = self.start.elapsed().as_secs_f64();
        let dt = (now - self.last).min(0.2) as f32;
        self.last = now;
        self.t = now;
        self.update_clock(cx);
        self.follow_mouse(dt);

        for d in &mut self.drops {
            d[3] += 260.0 * dt;
            d[0] += d[2] * dt;
            d[1] += d[3] * dt;
        }
        self.drops.retain(|d| d[1] <= GROUND_Y - 2.0);
        for i in 0..self.flakes.len() {
            let f = &mut self.flakes[i];
            f[1] += f[3] * dt;
            f[4] += 0.83 * dt;
            f[0] += f[4].sin() * 6.7 * dt;
            if f[1] > GROUND_Y {
                f[1] = -6.0;
                f[0] = self.rnd.f() * W;
            }
        }
    }

    /// The pointer is read from the system, so this works while clicks pass through.
    /// Far from the tree it is read 5 times a second, close to it on every frame.
    fn follow_mouse(&mut self, dt: f32) {
        let scale = self.scale;
        let now = self.last;
        self.shake *= (-1.8 * dt).exp();

        if let Some(grab) = self.grab_x {
            // Dragging the box: the tree follows the pointer along the bottom of the screen,
            // onto another monitor too.
            match self.desktop.pointer(scale) {
                Some(m) if m.left => {
                    let areas = self.desktop.work_areas(scale);
                    if let Some(a) = platform::area_at(&areas, m.x, m.y) {
                        self.place_on(a, m.x - grab);
                    }
                }
                _ => {
                    self.grab_x = None;
                    if self.installed {
                        Desktop::save_place(self.position.0 + W / 2.0, self.position.1 + H / 2.0);
                    }
                }
            }
        }

        if now < self.next_mouse_read {
            return;
        }
        let Some(m) = self.desktop.pointer(scale) else { return };
        let (mx, my) = (m.x - self.position.0, m.y - self.position.1);
        let mut speed = 0.0;
        if let Some((lx, ly, lt)) = self.last_mouse {
            if now > lt {
                speed = ((mx - lx).hypot(my - ly) / (now - lt) as f32).min(3000.0);
            }
        }
        self.last_mouse = Some((mx, my, now));
        let near = mx > -60.0 && mx < W + 60.0 && my > -60.0 && my < H + 60.0;
        self.next_mouse_read = if near { now } else { now + 0.2 };
        // Only the countdown box takes clicks, and only while the pointer is on it. On macOS
        // the whole window does, so a click that lands on the box as the pointer gets there
        // is not lost between two reads; dragging still starts only on the box.
        let takes_clicks = if cfg!(target_os = "macos") {
            (0.0..W).contains(&mx) && (0.0..H).contains(&my)
        } else {
            on_box(mx, my)
        };
        if let Some(native) = &self.native {
            self.desktop.set_click_through(native, self.grab_x.is_none() && !takes_clicks);
        }
        self.bell_at = on_crown(mx, my).then_some((mx, my));
        if self.bell_at.is_none() {
            return;
        }
        // Hovering knocks a little snow loose; shaking the mouse bends the tree and sheds more.
        self.shake = (self.shake + speed * dt * 0.012).min(8.0);
        self.drop_budget += (2.0 + (speed * 0.04).min(60.0)) * dt;
        while self.drop_budget >= 1.0 {
            self.drop_budget -= 1.0;
            let x = mx + (self.rnd.f() - 0.5) * 28.0;
            let y = my + (self.rnd.f() - 0.5) * 16.0;
            self.add_drop(x, y);
        }
        if self.shake > 1.0 && self.rnd.f() < self.shake * 4.0 * dt {
            // A shaken tree also drops snow from other branches.
            let y = CROWN_TOP + self.rnd.f() * (CROWN_BOTTOM - CROWN_TOP);
            let half = CROWN_HALF * (y - CROWN_TOP) / (CROWN_BOTTOM - CROWN_TOP);
            let x = TREE_X + TREE_W / 2.0 + (self.rnd.f() * 2.0 - 1.0) * half;
            self.add_drop(x, y);
        }
    }

    fn add_drop(&mut self, x: f32, y: f32) {
        if self.drops.len() < 200 {
            let r = &mut self.rnd;
            self.drops.push([x, y, (r.f() - 0.5) * 30.0, r.f() * 30.0, 2.0 + r.f() * 1.8]);
        }
    }

    /// The countdown to 1 January, then "Mutlu Yıllar!"; at the end the tree closes (and the
    /// installed one removes itself).
    fn update_clock(&mut self, cx: &mut Context<Self>) {
        let now = Local::now().naive_local();
        let second = now.and_utc().timestamp();
        if second == self.last_second {
            return;
        }
        self.last_second = second;
        let left = (self.target - now).num_seconds();
        if left > 0 {
            self.caption = format!("{} Yılına", self.year).into();
            self.clock = format!(
                "{} Gün {:02}:{:02}:{:02} Kaldı",
                left / 86400,
                left % 86400 / 3600,
                left % 3600 / 60,
                left % 60
            )
            .into();
        } else {
            self.caption = self.year.to_string().into();
            self.clock = "Mutlu Yıllar!".into();
            if now >= self.end {
                if self.installed {
                    Desktop::uninstall();
                }
                cx.quit();
            }
        }
    }
}

impl Render for Tree {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.scale = window.scale_factor();
        if self.native.is_none() {
            if let Some(native) = self.desktop.find_window(window, &self.title) {
                let clickable = Area { x: (W - BOX_W) / 2.0, y: BOX_Y, w: BOX_W, h: BOX_H };
                self.desktop.prepare(&native, Some(clickable), self.scale);
                self.desktop.move_to(&native, self.position.0, self.position.1, self.scale);
                self.native = Some(native);
            }
        }

        let t = self.t;
        let shake = self.shake as f64;
        let tree = self.tree.clone();
        let gifts = self.gifts.clone();
        let star = self.star.clone();
        let logo = self.logo.clone();
        let lights = self.lights.clone();
        let flakes = self.flakes.clone();
        let drops = self.drops.clone();
        let bell = self.bell.clone();
        let bell_at = self.bell_at;

        let scene = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let ox = f32::from(b.origin.x);
                let oy = f32::from(b.origin.y);
                let at = |x: f32, y: f32| point(px(ox + x), px(oy + y));

                for f in &flakes {
                    circle(window, ox + f[0], oy + f[1], f[2], color(1.0, 1.0, 1.0, f[5]));
                }
                // Snow under the tree
                ellipse(window, ox + W / 2.0, oy + GROUND_Y, TREE_W / 2.0 + 10.0, 10.0, color(1.0, 1.0, 1.0, 235.0 / 255.0));

                // The tree bends in the wind around the middle of its base: a shear, drawn in
                // thin strips, each moved sideways by its height above the base.
                let angle = 1.6 * (t * 2.0 * PI / 3.2).sin()
                    + 0.6 * (t * 2.0 * PI / 1.3).sin()
                    + shake * (t * 2.0 * PI / 0.45).sin();
                let tan = angle.to_radians().tan() as f32;
                let base = TREE_Y + TREE_H;
                let shift = |y: f32| tan * (y - base);
                let mut y = TREE_Y;
                while y < base {
                    let h = STRIP.min(base - y);
                    let mask = ContentMask { bounds: Bounds::new(at(0.0, y), size(px(W), px(h))) };
                    let dx = shift(y + h / 2.0);
                    window.with_content_mask(Some(mask), |window| {
                        let _ = window.paint_image(
                            Bounds::new(at(TREE_X + dx, TREE_Y), size(px(TREE_W), px(TREE_H))),
                            Default::default(),
                            tree.clone(),
                            0,
                            false,
                        );
                    });
                    y += h;
                }
                // The lights, on the tree so they bend with it: a warm glow when on, dimmed when off.
                for &(x, y, phase) in lights.iter() {
                    let on = light_level(t, phase);
                    let ly = TREE_Y + y;
                    let lx = TREE_X + x + shift(ly);
                    if on < 0.95 {
                        circle(window, ox + lx, oy + ly, 1.8, color(0.08, 0.06, 0.02, 0.6 * (1.0 - on)));
                    }
                    if on > 0.05 {
                        circle(window, ox + lx, oy + ly, 6.0, color(1.0, 0.7, 0.2, 0.22 * on));
                        circle(window, ox + lx, oy + ly, 4.0, color(1.0, 0.85, 0.45, 0.45 * on));
                        circle(window, ox + lx, oy + ly, 2.2, color(1.0, 0.98, 0.85, on));
                    }
                }
                // The star on top, bigger than in the picture, glowing in slow pulses.
                let (cx, cy) = STAR_CENTER;
                let sy = TREE_Y + cy;
                let sx = TREE_X + cx + shift(sy);
                let pulse = (0.5 + 0.5 * (t * 2.0 * PI / STAR_GLOW_PERIOD).sin()) as f32;
                for (r, a) in [(44.0, 0.07), (32.0, 0.11), (22.0, 0.18), (14.0, 0.28)] {
                    let r = r * (0.85 + 0.25 * pulse);
                    circle(window, ox + sx, oy + sy, r, color(1.0, 0.85, 0.35, a * (0.55 + 0.45 * pulse)));
                }
                let (rx, ry, rw, rh) = STAR_RECT;
                let k = STAR_SCALE;
                let _ = window.paint_image(
                    Bounds::new(at(sx - (cx - rx) * k, sy - (cy - ry) * k), size(px(rw * k), px(rh * k))),
                    Default::default(),
                    star,
                    0,
                    false,
                );
                circle(window, ox + sx, oy + sy, 5.0, color(1.0, 1.0, 0.9, 0.3 + 0.4 * pulse));

                // Presents on the snow, in front of the tree
                let _ = window.paint_image(
                    Bounds::new(at(GIFTS_X, GIFTS_Y), size(px(GIFTS_W), px(GIFTS_H))),
                    Default::default(),
                    gifts,
                    0,
                    false,
                );
                for d in &drops {
                    circle(window, ox + d[0], oy + d[1], d[4], color(1.0, 1.0, 1.0, 235.0 / 255.0));
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        // Drawn last, above the countdown box: the bell hangs from the pointer and swings.
        let bell_layer = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let Some((x, y)) = bell_at else { return };
                let ox = f32::from(b.origin.x);
                let oy = f32::from(b.origin.y);
                let angle = (12.0 + 3.0 * shake) * (t * 2.0 * PI / 0.7).sin();
                let _ = window.paint_image(
                    Bounds::new(
                        point(px(ox + x - bell.tip.0), px(oy + y - bell.tip.1)),
                        size(px(bell.w), px(bell.h)),
                    ),
                    Default::default(),
                    bell.image.clone(),
                    bell.frame(angle as f32),
                    false,
                );
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let countdown = div()
            .id("countdown")
            .absolute()
            .left(px((W - BOX_W) / 2.0))
            .top(px(BOX_Y))
            .w(px(BOX_W))
            .h(px(BOX_H))
            .rounded(px(14.0))
            .bg(hex(0x7A0E1E, 205.0 / 255.0))
            .border_1()
            .border_color(hex(GOLD, 160.0 / 255.0))
            .flex()
            .flex_col()
            .items_center()
            .pt(px(8.0))
            .gap(px(2.0))
            .cursor(CursorStyle::ResizeLeftRight)
            .child(div().text_size(px(CAPTION_SIZE)).text_color(hex(GOLD, 1.0)).child(self.caption.clone()))
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px(CLOCK_SIZE))
                    .font_weight(FontWeight::BOLD)
                    .text_color(hex(0xFFFFFF, 1.0))
                    .child(self.clock.clone()),
            )
            .child(
                // the YukaTech logo on a white plate
                div()
                    .mt(px(4.0))
                    .px(px(6.0))
                    .py(px(3.0))
                    .rounded(px(5.0))
                    .bg(hex(0xFFFFFF, 1.0))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |b, _, window, _| {
                                let _ = window.paint_image(b, Default::default(), logo, 0, false);
                            },
                        )
                        .w(px(LOGO_W))
                        .h(px(LOGO_H)),
                    ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, _| {
                    this.grab_x = Some(f32::from(e.position.x));
                }),
            );

        div()
            .size_full()
            .relative()
            .font_family(images::FONT_FAMILY)
            .child(scene)
            .child(countdown)
            .child(bell_layer)
    }
}
