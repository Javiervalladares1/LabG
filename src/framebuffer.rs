use crate::color::Color;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    buf: Vec<u8>, // RGBA8888
}
impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, buf: vec![0u8; width*height*4] }
    }
    pub fn clear(&mut self, color: Color) {
        for y in 0..self.height {
            let row = y * self.width * 4;
            for x in 0..self.width {
                let i = row + x * 4;
                self.buf[i + 0] = color.r;
                self.buf[i + 1] = color.g;
                self.buf[i + 2] = color.b;
                self.buf[i + 3] = color.a;
            }
        }
    }
    #[inline]
    pub fn put_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || y < 0 { return; }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height { return; }
        let i = (y * self.width + x) * 4;
        self.buf[i + 0] = color.r;
        self.buf[i + 1] = color.g;
        self.buf[i + 2] = color.b;
        self.buf[i + 3] = color.a;
    }
    pub fn buffer(&self) -> &[u8] { &self.buf }
    pub fn pitch(&self) -> usize { self.width * 4 }
}
