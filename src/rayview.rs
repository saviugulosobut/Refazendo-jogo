use crate::draw;
use bloco_leve::{Block, World, hash};
use glam::{IVec3, Vec3};

const MAX: f32 = 39.0;
const TAN: f32 = 0.60086;

pub struct RayView {
    rgba: Vec<u8>,
    width: usize,
    height: usize,
    last_draw: f64,
    last_pose: Option<(Vec3, Vec3, Option<IVec3>)>,
}

impl RayView {
    pub fn new() -> Self {
        Self {
            rgba: Vec::new(),
            width: 0,
            height: 0,
            last_draw: f64::NEG_INFINITY,
            last_pose: None,
        }
    }

    pub fn draw(
        &mut self,
        world: &World,
        eye: Vec3,
        view: Vec3,
        target: Option<IVec3>,
        now: f64,
        dirty: bool,
    ) {
        let aspect = draw::screen_width() / draw::screen_height().max(1.0);
        let width = draw::screen_width().clamp(120.0, 338.0) as usize;
        let height = (width as f32 / aspect).clamp(80.0, 270.0) as usize;
        if self.width != width
            || self.height != height
            || (self.last_pose != Some((eye, view, target)) && now - self.last_draw >= 0.026)
            || dirty
        {
            self.width = width;
            self.height = height;
            self.last_draw = now;
            self.last_pose = Some((eye, view, target));
            self.rgba.resize(width * height * 4, 255);
            let right = view.cross(Vec3::Y).normalize();
            let up = right.cross(view);
            for y in 0..height {
                let row = view + (1.0 - 2.0 * (y as f32 + 0.5) / height as f32) * TAN * up;
                for x in 0..width {
                    let direction =
                        row + (2.0 * (x as f32 + 0.5) / width as f32 - 1.0) * TAN * aspect * right;
                    let rgb = sample(world, eye, direction, target);
                    let i = (y * width + x) * 4;
                    self.rgba[i..i + 3].copy_from_slice(&rgb);
                }
            }
        }
        draw::pixels(&self.rgba, width, height);
    }
}

fn sample(world: &World, eye: Vec3, direction: Vec3, target: Option<IVec3>) -> [u8; 3] {
    let sky = blend(
        [207, 234, 213],
        [82, 150, 175],
        (direction.y * 1.6).clamp(0.0, 1.0),
    );
    let mut cell = eye.floor().as_ivec3();
    let step = direction.signum().as_ivec3();
    let delta = direction.abs().recip();
    let position = eye - cell.as_vec3();
    let mut next =
        Vec3::select(direction.cmpge(Vec3::ZERO), Vec3::ONE - position, position) * delta;
    // A ray starting exactly on an axis-aligned boundary can otherwise yield 0*inf.
    for axis in 0..3 {
        if !next[axis].is_finite() {
            next[axis] = f32::INFINITY;
        }
    }

    loop {
        let axis = if next.x <= next.y && next.x <= next.z {
            0
        } else if next.y <= next.z {
            1
        } else {
            2
        };
        let distance = next[axis];
        if distance >= MAX {
            if direction.y > 0.09 {
                let cloud = eye + direction * ((27.0 - eye.y) / direction.y);
                let patch = hash(
                    (cloud.x / 9.0).floor() as i32,
                    (cloud.z / 4.0).floor() as i32,
                    21,
                );
                if patch % 11 < 3 {
                    return blend(sky, [223, 241, 226], 0.82);
                }
            }
            return sky;
        }

        cell[axis] += step[axis];
        next[axis] += delta[axis];
        let tile = world.block(cell);
        if tile == Block::Air {
            continue;
        }

        let hit = eye + direction * distance;
        let (u, v) = match axis {
            0 => (hit.z, hit.y),
            1 => (hit.x, hit.z),
            _ => (hit.x, hit.y),
        };
        let u = u - u.floor();
        let v = v - v.floor();
        let rgb = if target == Some(cell) && u.min(1.0 - u).min(v.min(1.0 - v)) < 0.024 {
            [239, 255, 232]
        } else {
            pixel(tile, axis, step[axis], u, v, cell)
        };
        let fog = ((distance - 13.0) / (MAX - 13.0)).clamp(0.0, 1.0).powi(2);
        return blend(rgb, sky, fog * 0.88);
    }
}

fn pixel(block: Block, axis: usize, step: i32, u: f32, v: f32, cell: IVec3) -> [u8; 3] {
    let x = (u * 16.0) as i32;
    let y = (v * 16.0) as i32;
    let noise = (hash(x, y, (block as u32).wrapping_add(cell.x as u32)) % 25) as i32 - 12;
    let base = match block {
        Block::Grass if axis == 1 && step < 0 => [99, 163, 81],
        Block::Grass if axis != 1 && y >= 12 + (hash(x, 0, 4) & 3) as i32 => [91, 155, 72],
        Block::Grass | Block::Soil => [152, 110, 73],
        Block::Stone if (y + 3 * x).rem_euclid(17) == 0 => [106, 122, 120],
        Block::Stone => [133, 149, 141],
        Block::Sand => [224, 196, 141],
        Block::Wood if axis != 1 && x % 5 == 0 => [108, 72, 49],
        Block::Wood => [167, 120, 76],
        Block::Leaves => [59, 121, 73],
        Block::Brick if y % 5 == 0 || (x + (y / 5 % 2) * 5) % 10 == 0 => [195, 151, 126],
        Block::Brick => [174, 89, 69],
        Block::Water if y % 6 == 0 && (x + 5 * y) % 13 < 5 => [117, 199, 187],
        Block::Water => [69, 150, 163],
        Block::Air | Block::Bedrock => [59, 74, 77],
    };
    let shade = match axis {
        1 if step < 0 => 100,
        1 => 57,
        0 if step < 0 => 83,
        0 => 73,
        2 if step < 0 => 76,
        _ => 88,
    };
    base.map(|v| ((v + noise) * shade / 100).clamp(0, 255) as u8)
}

fn blend(a: [u8; 3], b: [u8; 3], amount: f32) -> [u8; 3] {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * amount) as u8)
}
