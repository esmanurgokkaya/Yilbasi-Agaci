//! Snow falling over the whole main screen, piling up at the bottom, and Santa's snowplough
//! that keeps clearing it.

use crate::draw::{circle, color};
use crate::images::{self, Swinging};
use crate::layout::*;
use crate::platform::{Desktop, NativeWindow, Platform};
use gpui::{
    Bounds, Context, IntoElement, ParentElement, PathBuilder, Pixels, Render, Styled, Task, Window,
    canvas, div, point, px, size,
};
use std::f32::consts::PI;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub struct Snow {
    desktop: Rc<Desktop>,
    native: Option<NativeWindow>,
    title: String,
    w: f32,
    h: f32,
    plow: Rc<Swinging>,
    rnd: Rnd,
    ground: Vec<f32>,
    flakes: Vec<[f32; 6]>, // x, y, radius, fall speed, sway phase, opacity
    rest: f64,
    next_plow: f64,
    plow_x: Option<f32>,   // left edge of the plough while it is on screen
    pile: f32,             // snow pushed in front of the blade (area, px²)
    spray: Vec<[f32; 5]>,  // x, y, vx, vy, radius: thrown up off the blade
    spray_budget: f32,
    start: Instant,
    last: f64,
    t: f64,
    _animation: Task<()>,
}

impl Snow {
    pub fn new(
        desktop: Rc<Desktop>,
        title: String,
        w: f32,
        h: f32,
        test: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let scale = window.scale_factor();
        let picture = images::load(images::PLOW, PLOW_W, PLOW_H, scale);
        // rocks ±1.5° around the middle of its bottom edge
        let plow = Rc::new(Swinging::new(
            &picture,
            (PLOW_W / 2.0, PLOW_H),
            (PLOW_W + 6.0, PLOW_H + 5.0),
            ((PLOW_W + 6.0) / 2.0, PLOW_H + 2.0),
            1.5,
            0.25,
            scale,
        ));
        let mut rnd = Rnd::new();
        let ground = (0..(w / COL) as usize + 2)
            .map(|_| GROUND_START * (0.7 + rnd.f() * 0.6))
            .collect();
        let n = ((w / FLAKE_EVERY).round() as usize).max(1);
        let mut snow = Snow {
            desktop,
            native: None,
            title,
            w,
            h,
            plow,
            rnd,
            ground,
            flakes: Vec::with_capacity(n),
            rest: if test { PLOW_REST_TEST } else { PLOW_REST },
            next_plow: if test { PLOW_FIRST_TEST } else { PLOW_FIRST },
            plow_x: None,
            pile: 0.0,
            spray: Vec::new(),
            spray_budget: 0.0,
            start: Instant::now(),
            last: 0.0,
            t: 0.0,
            _animation: Task::ready(()),
        };
        for _ in 0..n {
            let y = snow.rnd.f() * h;
            let f = snow.new_flake(y);
            snow.flakes.push(f);
        }
        snow._animation = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(33)).await;
                let alive = this.update(cx, |snow, cx| {
                    snow.step();
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        snow
    }

    fn new_flake(&mut self, y: f32) -> [f32; 6] {
        let r = &mut self.rnd;
        [r.f() * self.w, y, 1.8 + r.f() * 2.8, 25.0 + r.f() * 45.0, r.f() * PI * 2.0, 0.55 + r.f() * 0.4]
    }

    fn ground_at(&self, x: f32) -> f32 {
        let i = ((x / COL).max(0.0) as usize).min(self.ground.len() - 1);
        self.ground[i]
    }

    /// A landed flake: most of it where it fell, some on the columns next to it.
    fn deposit(&mut self, x: f32, radius: f32) {
        let c = (x / COL).floor() as i64;
        let amount = radius * SNOWFALL;
        for (k, share) in [(0, 1.0), (-1, 0.5), (1, 0.5), (-2, 0.25), (2, 0.25)] {
            let i = c + k;
            if i >= 0 && (i as usize) < self.ground.len() {
                let g = &mut self.ground[i as usize];
                *g = (*g + amount * share).min(GROUND_MAX);
            }
        }
    }

    /// Snow slides off steep steps, so the pile stays smooth.
    fn settle(&mut self) {
        let g = &mut self.ground;
        for i in 1..g.len() {
            let d = g[i] - g[i - 1];
            if d.abs() > 1.2 {
                g[i] -= d / 3.0;
                g[i - 1] += d / 3.0;
            }
        }
    }

    /// The mound in front of the blade: the snow lying there plus what the plough pushed.
    fn mound_height(&self) -> f32 {
        let x = self.plow_x.unwrap_or(0.0) + PLOW_BLADE + 10.0;
        self.ground_at(x) + (6.0 + self.pile.sqrt() * 0.5).min(36.0)
    }

    fn step(&mut self) {
        let now = self.start.elapsed().as_secs_f64();
        let dt = (now - self.last).min(0.2) as f32;
        self.last = now;
        self.t = now;

        for i in 0..self.flakes.len() {
            let mut f = self.flakes[i];
            f[1] += f[3] * dt;
            f[4] += 0.9 * dt;
            f[0] += f[4].sin() * 12.0 * dt;
            if f[1] >= self.h - self.ground_at(f[0]) {
                let under_plow = self.plow_x.is_some_and(|x| x <= f[0] && f[0] <= x + PLOW_W);
                if !under_plow {
                    self.deposit(f[0], f[2]);
                }
                f = self.new_flake(-5.0);
            }
            self.flakes[i] = f;
        }
        self.settle();

        if self.plow_x.is_none() && now >= self.next_plow {
            self.plow_x = Some(-PLOW_W);
            self.pile = 0.0;
        }
        if let Some(mut x) = self.plow_x {
            let last = self.ground.len() - 1;
            let start = ((x + PLOW_BLADE - 6.0) / COL).floor().max(0.0) as usize;
            x += PLOW_SPEED * dt;
            self.plow_x = Some(x);
            let stop = (((x + PLOW_BLADE - 6.0) / COL).floor().max(0.0) as usize).min(last);
            for i in start.min(last + 1)..=stop {
                if self.ground[i] > GROUND_LEFT {
                    self.pile += (self.ground[i] - GROUND_LEFT) * COL;
                    self.ground[i] = GROUND_LEFT;
                }
            }
            // Snow thrown up off the blade while it pushes.
            let bx = x + PLOW_BLADE + 6.0;
            if self.pile > 0.0 && bx > 0.0 && bx < self.w {
                self.spray_budget += SPRAY_RATE * dt;
                while self.spray_budget >= 1.0 {
                    self.spray_budget -= 1.0;
                    let top = self.h - self.mound_height();
                    let r = &mut self.rnd;
                    self.spray.push([
                        bx + r.f() * 10.0,
                        top - 2.0 - r.f() * 6.0,
                        40.0 + r.f() * 90.0,
                        -(70.0 + r.f() * 110.0),
                        1.4 + r.f() * 1.8,
                    ]);
                }
            }
            if x > self.w + 60.0 {
                self.plow_x = None;
                self.pile = 0.0;
                self.next_plow = now + self.rest;
            }
        }
        for p in &mut self.spray {
            p[3] += 260.0 * dt;
            p[0] += p[2] * dt;
            p[1] += p[3] * dt;
        }
        let spray = std::mem::take(&mut self.spray);
        self.spray = spray
            .into_iter()
            .filter(|p| p[1] < self.h - self.ground_at(p[0]) && p[0] < self.w + 20.0)
            .collect();
    }
}

impl Render for Snow {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        if self.native.is_none() {
            if let Some(native) = self.desktop.find_window(window, &self.title) {
                // every click goes through to the desktop
                self.desktop.prepare(&native, None, window.scale_factor());
                self.native = Some(native);
            }
        }

        let (w, h, t) = (self.w, self.h, self.t);
        let flakes = self.flakes.clone();
        let ground = self.ground.clone();
        let spray = self.spray.clone();
        let plow = self.plow.clone();
        let plow_x = self.plow_x;
        let mound = self.mound_height();

        div().size_full().child(
            canvas(
                |_, _, _| (),
                move |b: Bounds<Pixels>, _, window, _| {
                    let ox = f32::from(b.origin.x);
                    let oy = f32::from(b.origin.y);
                    let at = |x: f32, y: f32| point(px(ox + x), px(oy + y));

                    for f in &flakes {
                        circle(window, ox + f[0], oy + f[1], f[2], color(1.0, 1.0, 1.0, f[5]));
                    }

                    // The snow on the ground
                    let snow = color(250.0 / 255.0, 252.0 / 255.0, 1.0, 0.96);
                    let edge = color(200.0 / 255.0, 215.0 / 255.0, 235.0 / 255.0, 0.9);
                    let mut fill = PathBuilder::fill();
                    let mut line = PathBuilder::stroke(px(1.2));
                    fill.move_to(at(0.0, h));
                    for (i, g) in ground.iter().enumerate() {
                        let p = at(i as f32 * COL, h - g);
                        fill.line_to(p);
                        if i == 0 { line.move_to(p) } else { line.line_to(p) }
                    }
                    fill.line_to(at(w, h));
                    fill.close();
                    if let Ok(p) = fill.build() {
                        window.paint_path(p, snow);
                    }
                    if let Ok(p) = line.build() {
                        window.paint_path(p, edge);
                    }

                    if let Some(x) = plow_x {
                        // The pushed snow: a mound in front of the blade that grows as it goes.
                        let bx = x + PLOW_BLADE;
                        let pl = mound * 1.7;
                        for stroke in [false, true] {
                            let mut m = if stroke { PathBuilder::stroke(px(1.2)) } else { PathBuilder::fill() };
                            m.move_to(at(bx - 4.0, h));
                            m.cubic_bezier_to(
                                at(bx + pl, h),
                                at(bx - 2.0, h - mound * 1.25),
                                at(bx + pl * 0.55, h - mound * 1.1),
                            );
                            if !stroke {
                                m.close();
                            }
                            if let Ok(p) = m.build() {
                                let paint = if stroke { edge } else { color(250.0 / 255.0, 252.0 / 255.0, 1.0, 0.98) };
                                window.paint_path(p, paint);
                            }
                        }
                        // A happy ride: little hops, rocking back and forth around the wheels.
                        let hop = ((t * HOP).sin().abs() * 3.0) as f32;
                        let angle = ((t * HOP).sin() * 1.5) as f32;
                        let (tx, ty) = (x + PLOW_W / 2.0 - plow.tip.0, h - hop - plow.tip.1);
                        let _ = window.paint_image(
                            Bounds::new(at(tx, ty), size(px(plow.w), px(plow.h))),
                            Default::default(),
                            plow.image.clone(),
                            plow.frame(angle),
                            false,
                        );
                    }
                    for p in &spray {
                        circle(window, ox + p[0], oy + p[1], p[4], color(1.0, 1.0, 1.0, 1.0));
                    }
                },
            )
            .size_full(),
        )
    }
}
