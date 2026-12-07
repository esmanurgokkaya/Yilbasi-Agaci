//! Small drawing helpers.

use gpui::{Bounds, Hsla, PathBuilder, Rgba, Window, fill, point, px, size};

pub fn color(r: f32, g: f32, b: f32, a: f32) -> Hsla {
    Rgba { r, g, b, a }.into()
}

pub fn hex(rgb: u32, a: f32) -> Hsla {
    color(
        (rgb >> 16) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        a,
    )
}

/// A filled circle (window coordinates).
pub fn circle(window: &mut Window, x: f32, y: f32, r: f32, paint: Hsla) {
    window.paint_quad(
        fill(Bounds::new(point(px(x - r), px(y - r)), size(px(2.0 * r), px(2.0 * r))), paint)
            .corner_radii(px(r)),
    );
}

/// A filled ellipse (window coordinates).
pub fn ellipse(window: &mut Window, cx: f32, cy: f32, rx: f32, ry: f32, paint: Hsla) {
    let mut p = PathBuilder::fill();
    let n = 48;
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let q = point(px(cx + rx * a.cos()), px(cy + ry * a.sin()));
        if i == 0 { p.move_to(q) } else { p.line_to(q) }
    }
    p.close();
    if let Ok(path) = p.build() {
        window.paint_path(path, paint);
    }
}
