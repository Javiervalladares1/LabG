mod color;
mod framebuffer;
mod triangle;
mod obj;
mod math;
mod line;

use crate::color::Color;
use crate::framebuffer::Framebuffer;
use crate::triangle::draw_triangle;
use crate::obj::load_obj;
use crate::math::{Vec2, Vec3, rotate_xyz};
use crate::line::draw_line;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;

use std::path::Path;
use std::fs;

const SCREEN_WIDTH: usize = 800;
const SCREEN_HEIGHT: usize = 800;
const SCALE_PCT: f32 = 0.80; // porcentaje del viewport a usar por el diámetro 3D

#[inline]
fn to_screen_centered(p: &Vec3, scale: f32) -> Vec2 {
    Vec2::new(
        p.x * scale + (SCREEN_WIDTH as f32) * 0.5,
        p.y * scale + (SCREEN_HEIGHT as f32) * 0.5,
    )
}

fn main() -> Result<(), String> {
    // Ruta del OBJ
    let obj_path = "assets/spaceship_pro.obj";
    let (verts, faces) = load_obj(obj_path)?;
    if verts.is_empty() || faces.is_empty() {
        return Err("El OBJ no tiene vértices o caras.".into());
    }

    // Centro 3D (bbox) y radio 3D para autoescala robusta (caber al rotar)
    let (mut minx, mut maxx) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut miny, mut maxy) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut minz, mut maxz) = (f32::INFINITY, f32::NEG_INFINITY);
    for v in &verts {
        if v.x < minx { minx = v.x; } if v.x > maxx { maxx = v.x; }
        if v.y < miny { miny = v.y; } if v.y > maxy { maxy = v.y; }
        if v.z < minz { minz = v.z; } if v.z > maxz { maxz = v.z; }
    }
    let center3 = Vec3::new((minx + maxx)*0.5, (miny + maxy)*0.5, (minz + maxz)*0.5);
    let mut max_r = 0.0f32;
    for v in &verts {
        let d = v.sub(center3);
        let r = (d.x*d.x + d.y*d.y + d.z*d.z).sqrt();
        if r > max_r { max_r = r; }
    }
    let viewport = (SCREEN_WIDTH.min(SCREEN_HEIGHT) as f32) * SCALE_PCT;
    let base_scale = if max_r > 0.0 { viewport / (2.0 * max_r) } else { 1.0 };

    // Interacción
    let mut user_scale = 1.0f32;
    let mut yaw: f32 = 0.0;   // izquierda/derecha
    let mut pitch: f32 = 0.0; // arriba/abajo
    let mut roll: f32 = 0.0;  // opcional con Q/E
    const ROT_STEP: f32 = 0.08; // ~4.6°

    // Luz para sombreado Lambertiano simple (fija en vista)
    let light_dir = Vec3::new(0.2, 0.6, 1.0).normalize();
    let base_color = Color::CYAN_SOFT;
    let edge_color = Color::WHITE;
    let background = Color::BG_DARK;

    // SDL2 init
    let sdl = sdl2::init().map_err(|e| format!("SDL2 init: {e}"))?;
    let video = sdl.video().map_err(|e| format!("SDL2 video: {e}"))?;
    let window = video
        .window("Software Renderer (Rust)", SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32)
        .position_centered()
        .opengl()
        .build()
        .map_err(|e| format!("Window: {e}"))?;

    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| format!("Canvas: {e}"))?;

    let texture_creator = canvas.texture_creator();
    let mut texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::RGBA8888, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32)
        .map_err(|e| format!("Texture: {e}"))?;

    let mut fb = Framebuffer::new(SCREEN_WIDTH, SCREEN_HEIGHT);
    let mut event_pump = sdl.event_pump().map_err(|e| format!("Event pump: {e}"))?;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'running,

                // Rotación con flechas
                Event::KeyDown { keycode: Some(Keycode::Left), .. } => { yaw -= ROT_STEP; },
                Event::KeyDown { keycode: Some(Keycode::Right), .. } => { yaw += ROT_STEP; },
                Event::KeyDown { keycode: Some(Keycode::Up), .. } => { pitch += ROT_STEP; },
                Event::KeyDown { keycode: Some(Keycode::Down), .. } => { pitch -= ROT_STEP; },

                // Roll opcional
                Event::KeyDown { keycode: Some(Keycode::Q), .. } => { roll -= ROT_STEP; },
                Event::KeyDown { keycode: Some(Keycode::E), .. } => { roll += ROT_STEP; },

                // Zoom con Z / X
                Event::KeyDown { keycode: Some(Keycode::Z), .. } => { user_scale *= 1.06; },
                Event::KeyDown { keycode: Some(Keycode::X), .. } => { user_scale /= 1.06; },

                // Reset
                Event::KeyDown { keycode: Some(Keycode::R), .. } => { user_scale = 1.0; yaw = 0.0; pitch = 0.0; roll = 0.0; },

                // Screenshot
                Event::KeyDown { keycode: Some(Keycode::S), .. } => {
                    if let Err(e) = save_screenshot(&fb) {
                        eprintln!("No se pudo guardar screenshot: {e}");
                    } else {
                        println!("Screenshot guardado en docs/render.png");
                    }
                }
                _ => {}
            }
        }

        fb.clear(background);
        let scale = base_scale * user_scale;

        // Dibuja con rotación
        for f in &faces {
            // Centro -> rotar -> proyectar
            let a0 = verts[f[0]].sub(center3);
            let b0 = verts[f[1]].sub(center3);
            let c0 = verts[f[2]].sub(center3);
            let a = rotate_xyz(a0, pitch, yaw, roll);
            let b = rotate_xyz(b0, pitch, yaw, roll);
            let c = rotate_xyz(c0, pitch, yaw, roll);

            // Normal y shading (usando posiciones rotadas)
            let u = b.sub(a);
            let v = c.sub(a);
            let n = u.cross(v).normalize();
            let shade = n.dot(Vec3::new(0.2, 0.6, 1.0).normalize()).max(0.0);
            let fill = base_color.scale(0.35 + 0.65 * shade);

            // Proyección ortográfica XY y raster
            let a2 = to_screen_centered(&a, scale);
            let b2 = to_screen_centered(&b, scale);
            let c2 = to_screen_centered(&c, scale);
            draw_triangle(&mut fb, a2, b2, c2, fill);

            // Aristas (wireframe)
            draw_line(&mut fb, a2.x as i32, a2.y as i32, b2.x as i32, b2.y as i32, edge_color);
            draw_line(&mut fb, b2.x as i32, b2.y as i32, c2.x as i32, c2.y as i32, edge_color);
            draw_line(&mut fb, c2.x as i32, c2.y as i32, a2.x as i32, a2.y as i32, edge_color);
        }

        texture.update(None, fb.buffer(), fb.pitch()).map_err(|e| format!("Texture update: {e}"))?;
        canvas.clear();
        canvas.copy(&texture, None, None).map_err(|e| format!("Canvas copy: {e}"))?;
        canvas.present();
    }

    Ok(())
}

fn save_screenshot(fb: &Framebuffer) -> Result<(), String> {
    let docs_path = Path::new("docs");
    if !docs_path.exists() {
        fs::create_dir_all(docs_path).map_err(|e| format!("No se pudo crear docs/: {e}"))?;
    }
    let path = docs_path.join("render.png");
    let img = image::RgbaImage::from_raw(
        fb.width as u32,
        fb.height as u32,
        fb.buffer().to_vec()
    ).ok_or("No se pudo crear imagen desde el framebuffer".to_string())?;
    img.save(&path).map_err(|e| format!("No se pudo guardar PNG: {e}"))?;
    Ok(())
}
