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
pub const LOGO: &[u8] = include_bytes!("../assets/logo.png");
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
