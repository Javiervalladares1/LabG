use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::math::Vec3;

pub type Face = [usize; 3]; // indices 0-based (triangulated)

fn parse_index_token(tok: &str, vcount: usize) -> Option<isize> {
    // "3", "3/2/1", "3//1", "-1"
    let first_slash = tok.find('/');
    let num = match first_slash {
        Some(i) => &tok[..i],
        None => tok,
    };
    if num.is_empty() { return None; }
    if let Ok(mut idx) = num.parse::<isize>() {
        if idx == 0 { return None; }
        if idx < 0 { idx = vcount as isize + idx + 1; } // negativo = desde el final
        return Some(idx);
    }
    None
}

pub fn load_obj<P: AsRef<Path>>(path: P) -> Result<(Vec<Vec3>, Vec<Face>), String> {
    let f = File::open(&path).map_err(|e| format!("No se pudo abrir OBJ: {e}"))?;
    let reader = BufReader::new(f);

    let mut verts: Vec<Vec3> = Vec::new();
    let mut faces: Vec<Face> = Vec::new();

    for line in reader.lines() {
        let line = line.map_err(|e| format!("Error leyendo OBJ: {e}"))?;
        if line.is_empty() { continue; }
        let mut it = line.split_whitespace();
        if let Some(tag) = it.next() {
            match tag {
                "v" => {
                    let x: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
                    let y: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
                    let z: f32 = it.next().unwrap_or("0").parse().unwrap_or(0.0);
                    verts.push(Vec3::new(x, y, z));
                }
                "f" => {
                    let tokens: Vec<String> = it.map(|s| s.to_string()).collect();
                    if tokens.len() < 3 { continue; }
                    let vcount = verts.len();
                    let mut vidx: Vec<usize> = Vec::with_capacity(tokens.len());
                    for tk in tokens {
                        if let Some(idx1) = parse_index_token(&tk, vcount) {
                            let idx0 = (idx1 - 1) as isize;
                            if idx0 >= 0 && (idx0 as usize) < vcount {
                                vidx.push(idx0 as usize);
                            }
                        }
                    }
                    if vidx.len() < 3 { continue; }
                    // fan: (0, i, i+1)
                    for i in 1..(vidx.len() - 1) {
                        faces.push([vidx[0], vidx[i], vidx[i + 1]]);
                    }
                }
                _ => {}
            }
        }
    }
    Ok((verts, faces))
}
