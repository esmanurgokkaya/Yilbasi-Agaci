//! The pictures: embedded in the program, scaled once to the screen's pixel density.
//!
//! GPUI draws pictures only upright, so whatever swings (the bell, the snowplough) is
//! drawn here once at a row of angles, as the frames of one picture; each frame the nearest
//! angle is shown. The tree's sway is a shear, which the tree view draws in thin strips.

use gpui::RenderImage;
use image::{Frame, RgbaImage, imageops};
use std::sync::Arc;

pub const TREE: &[u8] = include_bytes!("../assets/tree.png");
pub const BELL: &[u8] = include_bytes!("../assets/bell.png");
pub const SIGN: &[u8] = include_bytes!("../assets/sign.png");
pub const GIFTS: &[u8] = include_bytes!("../assets/gifts.png");
pub const PLOW: &[u8] = include_bytes!("../assets/plow.png");

pub const FONT: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
pub const FONT_BOLD: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");
pub const FONT_FAMILY: &str = "DejaVu Sans";

/// Premultiplied RGBA in f32, so scaling and rotating leave no dark fringes at the edges.
struct Premul {
    w: u32,
    h: u32,
    px: Vec<[f32; 4]>,
}

impl Premul {
    fn from(img: &RgbaImage) -> Self {
        let px = img
            .pixels()
            .map(|p| {
                let a = p[3] as f32 / 255.0;
                [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
            })
            .collect();
        Premul { w: img.width(), h: img.height(), px }
    }

    fn get(&self, x: i64, y: i64) -> [f32; 4] {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return [0.0; 4];
        }
        self.px[(y as u32 * self.w + x as u32) as usize]
    }

    /// Bilinear sample at a point given in pixel coordinates (pixel centres at +0.5).
    fn sample(&self, x: f32, y: f32) -> [f32; 4] {
        let x = x - 0.5;
        let y = y - 0.5;
        let x0 = x.floor();
        let y0 = y.floor();
        let fx = x - x0;
        let fy = y - y0;
        let (x0, y0) = (x0 as i64, y0 as i64);
        let a = self.get(x0, y0);
        let b = self.get(x0 + 1, y0);
        let c = self.get(x0, y0 + 1);
        let d = self.get(x0 + 1, y0 + 1);
        let mut out = [0.0; 4];
        for i in 0..4 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            out[i] = top + (bottom - top) * fy;
        }
        out
    }
}

fn unpremul(p: [f32; 4]) -> image::Rgba<u8> {
    let a = p[3].clamp(0.0, 255.0);
    if a < 0.5 {
        return image::Rgba([0, 0, 0, 0]);
    }
    let k = 255.0 / a;
    image::Rgba([
        (p[0] * k).round().clamp(0.0, 255.0) as u8,
        (p[1] * k).round().clamp(0.0, 255.0) as u8,
        (p[2] * k).round().clamp(0.0, 255.0) as u8,
        a.round() as u8,
    ])
}

/// The PNG scaled to its on-screen size in device pixels (sharp on HiDPI screens).
pub fn load(png: &[u8], w: f32, h: f32, scale: f32) -> RgbaImage {
    resize(&decode(png), w, h, scale)
}

fn decode(png: &[u8]) -> RgbaImage {
    image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .expect("embedded picture")
        .into_rgba8()
}

/// The YukaTech logo inside the sign's thin red frame: without the ribbons, the gold border and
/// the white edge, and transparent outside the frame's rounded corners. The frame is found in
/// the picture: going inwards from the outside, the first red line after the gold border.
pub fn logo(w: f32, h: f32, scale: f32) -> RgbaImage {
    let img = decode(SIGN);
    let (iw, ih) = (img.width(), img.height());
    let red = |x: u32, y: u32| is_red(img.get_pixel(x, y));
    // A column left of the ropes, and from top and bottom the first red after something solid
    // (the gold border).
    let first_red = |points: &mut dyn Iterator<Item = (u32, u32)>| {
        let mut solid = false;
        for (x, y) in points {
            if solid && red(x, y) {
                return Some((x, y));
            }
            solid |= img.get_pixel(x, y)[3] > 128 && !red(x, y);
        }
        None
    };
    let col = iw * 12 / 100;
    let found = (|| {
        let (_, top) = first_red(&mut (0..ih).map(|y| (col, y)))?;
        let (_, bottom) = first_red(&mut (0..ih).rev().map(|y| (col, y)))?;
        let mid = (top + bottom) / 2;
        let (left, _) = first_red(&mut (0..iw).map(|x| (x, mid)))?;
        let (right, _) = first_red(&mut (0..iw).rev().map(|x| (x, mid)))?;
        (bottom > top + 8 && right > left + 8).then_some((left, top, right, bottom))
    })();
    let (left, top, right, bottom) = found.unwrap_or((iw / 20, ih * 41 / 100, iw * 19 / 20, ih * 92 / 100));
    let mut cut = imageops::crop_imm(&img, left, top, right - left + 1, bottom - top + 1).to_image();
    // Clear each row outside the frame, which leaves the rounded corners.
    for y in 0..cut.height() {
        let a = (0..cut.width()).find(|&x| is_red(cut.get_pixel(x, y))).unwrap_or(cut.width());
        let b = (0..cut.width()).rev().find(|&x| is_red(cut.get_pixel(x, y))).map_or(0, |x| x + 1);
        for x in (0..a).chain(b.max(a)..cut.width()) {
            cut.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
        }
    }
    let cut = strip_frame(&remove_white(&trim_rows(&cut, crate::layout::LOGO_KEEP)));
    resize(&cut, w, h, scale)
}

/// The thin red frame taken off (its lines and rounded corners), then cut down to what is left.
fn strip_frame(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let run = |pts: &mut dyn Iterator<Item = (u32, u32)>| {
        pts.take_while(|&(x, y)| is_red(img.get_pixel(x, y))).count() as u32
    };
    let cols = [w * 45 / 100, w / 2, w * 55 / 100];
    let t = cols.iter().map(|&x| run(&mut (0..h).map(|y| (x, y)))).min().unwrap_or(0);
    let b = cols.iter().map(|&x| run(&mut (0..h).rev().map(|y| (x, y)))).min().unwrap_or(0);
    let s = run(&mut (0..w).map(|x| (x, h / 2)));
    let e = run(&mut (0..w).rev().map(|x| (x, h / 2)));
    let r = w * 4 / 100; // the rounded corners hold nothing but the frame
    let mut out = img.clone();
    for y in 0..h {
        for x in 0..w {
            let edge = y < t + 1 || y + b + 1 >= h || x < s + 1 || x + e + 1 >= w;
            let corner = (x < r || x + r >= w) && (y < r || y + r >= h) && is_red(img.get_pixel(x, y));
            if edge || corner {
                out.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            }
        }
    }
    let solid = |x: u32, y: u32| out.get_pixel(x, y)[3] > 24;
    let x0 = (0..w).find(|&x| (0..h).any(|y| solid(x, y))).unwrap_or(0);
    let x1 = (0..w).rev().find(|&x| (0..h).any(|y| solid(x, y))).unwrap_or(w - 1);
    let y0 = (0..h).find(|&y| (0..w).any(|x| solid(x, y))).unwrap_or(0);
    let y1 = (0..h).rev().find(|&y| (0..w).any(|x| solid(x, y))).unwrap_or(h - 1);
    if x1 <= x0 || y1 <= y0 {
        return out;
    }
    imageops::crop_imm(&out, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image()
}

fn is_red(p: &image::Rgba<u8>) -> bool {
    p[3] > 128 && p[0] > 140 && p[1] < 110 && p[2] < 110
}

fn is_white(p: &image::Rgba<u8>) -> bool {
    let lo = p[0].min(p[1]).min(p[2]);
    let hi = p[0].max(p[1]).max(p[2]);
    p[3] > 128 && lo > 190 && hi - lo < 45
}

/// The frame made lower: white rows between the frame lines and the letters are dropped, from
/// the middle of each white band so the rounded corners stay whole.
fn trim_rows(img: &RgbaImage, keep: f32) -> RgbaImage {
    let (w, h) = img.dimensions();
    let mid = w / 2;
    let t = (0..h).take_while(|&y| is_red(img.get_pixel(mid, y))).count() as u32;
    let b = (0..h).rev().take_while(|&y| is_red(img.get_pixel(mid, y))).count() as u32;
    if t + b >= h {
        return img.clone();
    }
    let (x0, x1) = (w * 4 / 100, w - w * 4 / 100);
    let busy = |y: u32| {
        (x0..x1).any(|x| {
            let p = img.get_pixel(x, y);
            p[3] > 128 && !is_white(p)
        })
    };
    let Some(c0) = (t..h - b).find(|&y| busy(y)) else { return img.clone() };
    let c1 = (t..h - b).rev().find(|&y| busy(y)).unwrap_or(c0);
    let need = h.saturating_sub((h as f32 * keep).round() as u32);
    let (top_free, bottom_free) = (c0 - t, h - b - 1 - c1);
    let bottom = (need / 2).min(bottom_free);
    let top = (need - bottom).min(top_free);
    let bottom = (need - top).min(bottom_free);
    let top_from = t + (top_free - top) / 2;
    let bottom_from = c1 + 1 + (bottom_free - bottom) / 2;
    let rows: Vec<u32> = (0..h)
        .filter(|&y| !(top_from..top_from + top).contains(&y) && !(bottom_from..bottom_from + bottom).contains(&y))
        .collect();
    let mut out = RgbaImage::new(w, rows.len() as u32);
    for (ny, &y) in rows.iter().enumerate() {
        for x in 0..w {
            out.put_pixel(x, ny as u32, *img.get_pixel(x, y));
        }
    }
    out
}

/// The white of the plate made transparent: every patch of white, except the letters of "Tech",
/// which are white on red. The plate's white is the one big patch; a patch is a letter of
/// "Tech" when what lies around it is mostly red and it does not reach the frame's sides. Pixels at the edge of a cleared patch lose
/// their white the way they were blended with it, so the letters keep smooth edges.
fn remove_white(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let at = |x: u32, y: u32| (y * w + x) as usize;
    let mut seen = vec![false; (w * h) as usize];
    let mut clear = vec![false; (w * h) as usize];
    for sy in 0..h {
        for sx in 0..w {
            if seen[at(sx, sy)] || !is_white(img.get_pixel(sx, sy)) {
                continue;
            }
            seen[at(sx, sy)] = true;
            let mut stack = vec![(sx, sy)];
            let mut patch = Vec::new();
            let (mut red, mut other) = (0u32, 0u32);
            while let Some((x, y)) = stack.pop() {
                patch.push((x, y));
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let (nx, ny) = (nx as u32, ny as u32);
                    let p = img.get_pixel(nx, ny);
                    if is_white(p) {
                        if !seen[at(nx, ny)] {
                            seen[at(nx, ny)] = true;
                            stack.push((nx, ny));
                        }
                    } else if p[3] > 128 {
                        let reddish = p[0] as i32 > p[1] as i32 + 40 && p[0] as i32 > p[2] as i32 + 40;
                        if reddish { red += 1 } else { other += 1 }
                    }
                }
            }
            // white against the frame's sides is plate too (between the frame and the red ends)
            let side = patch.iter().any(|&(x, _)| x < w * 3 / 100 || x >= w - w * 3 / 100);
            if side || patch.len() > (w * h / 8) as usize || other >= red {
                for (x, y) in patch {
                    clear[at(x, y)] = true;
                }
            }
        }
    }
    let mut out = img.clone();
    for y in 0..h {
        for x in 0..w {
            if clear[at(x, y)] {
                out.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
                continue;
            }
            let near = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 && clear[at(nx as u32, ny as u32)]
            });
            let p = out.get_pixel_mut(x, y);
            if near && p[3] > 0 {
                // p = a·c + (1 − a)·white: the least a that gives a colour in range
                let a = (0..3).map(|i| 255 - p[i] as u32).max().unwrap_or(0) as f32 / 255.0;
                if a < 0.02 {
                    *p = image::Rgba([0, 0, 0, 0]);
                } else {
                    for i in 0..3 {
                        p[i] = ((p[i] as f32 - 255.0 * (1.0 - a)) / a).round().clamp(0.0, 255.0) as u8;
                    }
                    p[3] = (p[3] as f32 * a).round() as u8;
                }
            }
        }
    }
    out
}

fn resize(img: &RgbaImage, w: f32, h: f32, scale: f32) -> RgbaImage {
    let tw = (w * scale).round().max(1.0) as u32;
    let th = (h * scale).round().max(1.0) as u32;
    // Scale in premultiplied form: straight alpha would bleed the transparent black in.
    let mut pre = RgbaImage::new(img.width(), img.height());
    for (d, s) in pre.pixels_mut().zip(img.pixels()) {
        let a = s[3] as u32;
        *d = image::Rgba([
            ((s[0] as u32 * a + 127) / 255) as u8,
            ((s[1] as u32 * a + 127) / 255) as u8,
            ((s[2] as u32 * a + 127) / 255) as u8,
            s[3],
        ]);
    }
    let mut out = imageops::resize(&pre, tw, th, imageops::FilterType::Lanczos3);
    for p in out.pixels_mut() {
        let a = p[3] as u32;
        if a == 0 {
            *p = image::Rgba([0, 0, 0, 0]);
        } else {
            for i in 0..3 {
                p[i] = ((p[i] as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

/// A part of a picture loaded with `load`: a rectangle in logical pixels.
pub fn crop(img: &RgbaImage, x: f32, y: f32, w: f32, h: f32, scale: f32) -> RgbaImage {
    let x0 = ((x * scale).round().max(0.0) as u32).min(img.width());
    let y0 = ((y * scale).round().max(0.0) as u32).min(img.height());
    let w = ((w * scale).round() as u32).min(img.width() - x0).max(1);
    let h = ((h * scale).round() as u32).min(img.height() - y0).max(1);
    imageops::crop_imm(img, x0, y0, w, h).to_image()
}

fn to_frame(mut img: RgbaImage) -> Frame {
    // GPUI wants BGRA
    for p in img.pixels_mut() {
        p.0.swap(0, 2);
    }
    Frame::new(img)
}

pub fn single(img: RgbaImage) -> Arc<RenderImage> {
    Arc::new(RenderImage::new(vec![to_frame(img)]))
}

/// A picture that swings around a point (its tip, in logical pixels of the picture), drawn at
/// angles from -max to +max degrees in `step` degree steps.
pub struct Swinging {
    pub image: Arc<RenderImage>,
    /// logical size of every frame and where the tip is in it
    pub w: f32,
    pub h: f32,
    pub tip: (f32, f32),
    max: f32,
    step: f32,
}

impl Swinging {
    /// `canvas` is the frame size and `canvas_tip` where the tip goes in it, in logical pixels:
    /// big enough that the picture fits at every angle.
    pub fn new(
        src: &RgbaImage,
        src_tip: (f32, f32),
        canvas: (f32, f32),
        canvas_tip: (f32, f32),
        max: f32,
        step: f32,
        scale: f32,
    ) -> Self {
        let pre = Premul::from(src);
        let cw = (canvas.0 * scale).round() as u32;
        let ch = (canvas.1 * scale).round() as u32;
        let n = (2.0 * max / step).round() as i32 + 1;
        let mut frames = Vec::with_capacity(n as usize);
        for i in 0..n {
            let a = (-max + i as f32 * step).to_radians();
            let (sin, cos) = a.sin_cos();
            let mut img = RgbaImage::new(cw, ch);
            for (x, y, p) in img.enumerate_pixels_mut() {
                // from the frame back into the picture: undo the rotation around the tip
                let dx = x as f32 + 0.5 - canvas_tip.0 * scale;
                let dy = y as f32 + 0.5 - canvas_tip.1 * scale;
                let sx = dx * cos + dy * sin + src_tip.0 * scale;
                let sy = -dx * sin + dy * cos + src_tip.1 * scale;
                *p = unpremul(pre.sample(sx, sy));
            }
            frames.push(to_frame(img));
        }
        Swinging {
            image: Arc::new(RenderImage::new(frames)),
            w: canvas.0,
            h: canvas.1,
            tip: canvas_tip,
            max,
            step,
        }
    }

    /// The frame for an angle in degrees (clockwise, like the earlier versions).
    pub fn frame(&self, degrees: f32) -> usize {
        let a = degrees.clamp(-self.max, self.max);
        ((a + self.max) / self.step).round() as usize
    }
}
