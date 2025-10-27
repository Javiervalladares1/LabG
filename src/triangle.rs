use crate::framebuffer::Framebuffer;
use crate::math::Vec2;
use crate::color::Color;

#[inline]
fn edge(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}

pub fn draw_triangle(fb: &mut Framebuffer, a: Vec2, b: Vec2, c: Vec2, color: Color) {
    let min_x = a.x.min(b.x).min(c.x).floor().max(0.0) as i32;
    let min_y = a.y.min(b.y).min(c.y).floor().max(0.0) as i32;
    let max_x = a.x.max(b.x).max(c.x).ceil().min((fb.width - 1) as f32) as i32;
    let max_y = a.y.max(b.y).max(c.y).ceil().min((fb.height - 1) as f32) as i32;

    let area = edge(a, b, c);
    if area == 0.0 { return; }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = Vec2 { x: x as f32 + 0.5, y: y as f32 + 0.5 };
            let w0 = edge(b, c, p);
            let w1 = edge(c, a, p);
            let w2 = edge(a, b, p);
            if (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 && area > 0.0) ||
               (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0 && area < 0.0) {
                fb.put_pixel(x, y, color);
            }
        }
    }
}
