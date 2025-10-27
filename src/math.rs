#[derive(Copy, Clone, Debug)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
}

#[derive(Copy, Clone, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }

    pub fn sub(self, other: Vec3) -> Vec3 {
        Vec3 { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
    pub fn add(self, other: Vec3) -> Vec3 {
        Vec3 { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
    pub fn dot(self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    pub fn cross(self, other: Vec3) -> Vec3 {
        Vec3 {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Vec3 {
        let len = self.length();
        if len > 0.0 { Vec3 { x: self.x/len, y: self.y/len, z: self.z/len } } else { self }
    }
}

pub fn rotate_xyz(mut v: Vec3, pitch: f32, yaw: f32, roll: f32) -> Vec3 {
    // yaw (Y), then pitch (X), then roll (Z)
    let (sy, cy) = (yaw.sin(), yaw.cos());
    let (sp, cp) = (pitch.sin(), pitch.cos());
    let (sr, cr) = (roll.sin(), roll.cos());

    // Yaw
    let x1 =  v.x * cy + v.z * sy;
    let z1 = -v.x * sy + v.z * cy;
    v.x = x1; v.z = z1;

    // Pitch
    let y2 =  v.y * cp - v.z * sp;
    let z2 =  v.y * sp + v.z * cp;
    v.y = y2; v.z = z2;

    // Roll
    let x3 =  v.x * cr - v.y * sr;
    let y3 =  v.x * sr + v.y * cr;
    v.x = x3; v.y = y3;

    v
}
