#[derive(Copy, Clone, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self { Self { r, g, b, a } }

    #[inline]
    pub fn scale(&self, k: f32) -> Self {
        fn clamp255(x: f32) -> f32 { x.max(0.0).min(255.0) }
        Color {
            r: clamp255(self.r as f32 * k) as u8,
            g: clamp255(self.g as f32 * k) as u8,
            b: clamp255(self.b as f32 * k) as u8,
            a: self.a,
        }
    }

    pub const WHITE: Color    = Color { r: 255, g: 255, b: 255, a: 255 };
    pub const BLACK: Color    = Color { r: 0,   g: 0,   b: 0,   a: 255 };
    pub const BG_DARK: Color  = Color { r: 18,  g: 18,  b: 22,  a: 255 };
    pub const CYAN_SOFT: Color    = Color { r: 120, g: 180, b: 255, a: 255 };
    pub const MAGENTA_SOFT: Color = Color { r: 200, g: 120, b: 255, a: 255 };
    pub const YELLOW: Color   = Color { r: 255, g: 255, b: 0,   a: 255 };
}
