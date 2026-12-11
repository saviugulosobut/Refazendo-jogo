use glam::{IVec3, Vec3, ivec3, vec3};
use std::{collections::BTreeMap, fmt::Write};

pub const SIDE: i32 = 96;
pub const EDGE: i32 = SIDE / 2;
pub const HEIGHT: i32 = 30;
pub const CHUNK: i32 = 12;
pub const SEA: i32 = 6;
pub const REACH: f32 = 6.5;
pub const SAVE_LIMIT: usize = 256 * 1024;
const MAX_EDITS: usize = 14_000;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Block {
    #[default]
    Air,
    Grass,
    Soil,
    Stone,
    Sand,
    Wood,
    Leaves,
    Brick,
    Water,
    Bedrock,
}

pub const PALETTE: [Block; 7] = [
    Block::Grass,
    Block::Soil,
    Block::Stone,
    Block::Sand,
    Block::Wood,
    Block::Leaves,
    Block::Brick,
];

impl Block {
    pub fn solid(self) -> bool {
        !matches!(self, Self::Air | Self::Water)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Air => "Ar",
            Self::Grass => "Grama",
            Self::Soil => "Terra",
            Self::Stone => "Pedra",
            Self::Sand => "Areia",
            Self::Wood => "Madeira",
            Self::Leaves => "Folhas",
            Self::Brick => "Tijolo",
            Self::Water => "Água",
            Self::Bedrock => "Rocha base",
        }
    }

    fn from_edit(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Air),
            1..=7 => Some(PALETTE[usize::from(value - 1)]),
            _ => None,
        }
    }
}

pub struct World {
    cells: Vec<Block>,
    edits: BTreeMap<(i32, i32, i32), Block>,
}

impl World {
    pub fn generated() -> Self {
        let mut world = Self {
            cells: vec![Block::Air; (SIDE * SIDE * HEIGHT) as usize],
            edits: BTreeMap::new(),
        };
        for z in -EDGE..EDGE {
            for x in -EDGE..EDGE {
                let surface = terrain(x, z);
                let beach = surface <= SEA + 1;
                for y in 0..=surface.max(SEA) {
                    let block = if y > surface {
                        Block::Water
                    } else if y == 0 {
                        Block::Bedrock
                    } else if beach && y >= surface - 2 {
                        Block::Sand
                    } else if y == surface {
                        Block::Grass
                    } else if y >= surface - 3 {
                        Block::Soil
                    } else {
                        Block::Stone
                    };
                    world.put(ivec3(x, y, z), block);
                }
            }
        }

        for z in -EDGE + 3..EDGE - 3 {
            for x in -EDGE + 3..EDGE - 3 {
                if x.abs() < 6 && z.abs() < 6 {
                    continue;
                }
                let h = terrain(x, z);
                if h <= SEA + 1 || !hash(x, z, 47).is_multiple_of(55) {
                    continue;
                }
                let trunk = 3 + (hash(x, z, 9) % 3) as i32;
                for y in 1..=trunk {
                    world.put(ivec3(x, h + y, z), Block::Wood);
                }
                for y in trunk - 1..=trunk + 2 {
                    let radius = if y == trunk + 2 { 1_i32 } else { 2_i32 };
                    for dz in -radius..=radius {
                        for dx in -radius..=radius {
                            let p = ivec3(x + dx, h + y, z + dz);
                            if dx.abs() + dz.abs() <= radius + 1 && world.block(p) == Block::Air {
                                world.put(p, Block::Leaves);
                            }
                        }
                    }
                }
            }
        }
        world
    }

    fn index(p: IVec3) -> Option<usize> {
        if (-EDGE..EDGE).contains(&p.x)
            && (-EDGE..EDGE).contains(&p.z)
            && (0..HEIGHT).contains(&p.y)
        {
            Some((((p.y * SIDE) + p.z + EDGE) * SIDE + p.x + EDGE) as usize)
        } else {
            None
        }
    }

    fn put(&mut self, p: IVec3, block: Block) {
        if let Some(i) = Self::index(p) {
            self.cells[i] = block;
        }
    }

    pub fn block(&self, p: IVec3) -> Block {
        Self::index(p).map_or(Block::Air, |i| self.cells[i])
    }

    pub fn spawn(&self) -> Vec3 {
        let y = (1..HEIGHT)
            .rev()
            .find(|&y| self.block(ivec3(0, y, 0)).solid())
            .unwrap_or(0);
        vec3(0.5, y as f32 + 1.02, 0.5)
    }

    pub fn paint(&mut self, p: IVec3, block: Block) -> bool {
        let key = (p.x, p.y, p.z);
        if p.y == 0
            || Self::index(p).is_none()
            || block == self.block(p)
            || Block::from_edit(block as u8).is_none()
            || self.edits.len() >= MAX_EDITS && !self.edits.contains_key(&key)
        {
            return false;
        }
        self.put(p, block);
        self.edits.insert(key, block);
        true
    }

    pub fn save(&self) -> String {
        let mut data = String::from("BLOCO1\n");
        for (&(x, y, z), block) in &self.edits {
            let _ = writeln!(data, "{x},{y},{z},{}", *block as u8);
        }
        data
    }

    pub fn load_edits(&mut self, data: &str) {
        if data.len() > SAVE_LIMIT {
            return;
        }
        let Some(data) = data.strip_prefix("BLOCO1\n") else {
            return;
        };
        for line in data.lines() {
            let mut values = line.split(',');
            let Some(x) = values.next().and_then(|v| v.parse().ok()) else {
                continue;
            };
            let Some(y) = values.next().and_then(|v| v.parse().ok()) else {
                continue;
            };
            let Some(z) = values.next().and_then(|v| v.parse().ok()) else {
                continue;
            };
            let Some(block) = values
                .next()
                .and_then(|v| v.parse().ok())
                .and_then(Block::from_edit)
            else {
                continue;
            };
            if values.next().is_none() {
                self.paint(ivec3(x, y, z), block);
            }
        }
    }
}

pub fn hash(x: i32, z: i32, seed: u32) -> u32 {
    let mut v = (x as u32).wrapping_mul(0x9e37_79b9)
        ^ (z as u32).wrapping_mul(0x85eb_ca6b)
        ^ seed.wrapping_mul(0x27d4_eb2d);
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^ (v >> 16)
}

fn noise(x: f32, z: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let smooth = |v: f32| v * v * (3.0 - 2.0 * v);
    let u = smooth(x - ix as f32);
    let v = smooth(z - iz as f32);
    let n = |x, z| (hash(x, z, seed) >> 8) as f32 / 16_777_216.0;
    let a = n(ix, iz);
    let b = n(ix, iz + 1);
    let top = a + (n(ix + 1, iz) - a) * u;
    let bottom = b + (n(ix + 1, iz + 1) - b) * u;
    top + (bottom - top) * v
}

fn terrain(x: i32, z: i32) -> i32 {
    let x = x as f32;
    let z = z as f32;
    let hills = noise(x / 21.0, z / 21.0, 501) * 11.0 + noise(x / 7.0, z / 7.0, 24) * 3.5;
    let border = (x.abs().max(z.abs()) - 30.0).max(0.0) * 0.54;
    let river = (x - 17.0 - (z * 0.084).sin() * 7.0).abs();
    let valley = (1.0 - river / 13.0).max(0.0) * 9.5;
    let island = (4.0 + hills - border - valley).clamp(2.0, 20.0);
    let clearing = (((x * x + z * z).sqrt() - 3.0) / 10.5).clamp(0.0, 1.0);
    (12.0 + (island - 12.0) * clearing).floor() as i32
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    pub block: IVec3,
    pub neighbor: IVec3,
}

pub fn cast(world: &World, origin: Vec3, direction: Vec3, reach: f32) -> Option<Hit> {
    let direction = direction.try_normalize()?;
    let mut here = origin.floor().as_ivec3();
    let mut previous = here;
    let mut step = IVec3::ZERO;
    let mut next = Vec3::splat(f32::INFINITY);
    let mut delta = next;
    for axis in 0..3 {
        let d = direction[axis];
        if d != 0.0 {
            step[axis] = if d > 0.0 { 1 } else { -1 };
            let boundary = here[axis] as f32 + if d > 0.0 { 1.0 } else { 0.0 };
            next[axis] = (boundary - origin[axis]) / d;
            delta[axis] = d.abs().recip();
        }
    }
    loop {
        if world.block(here).solid() {
            return Some(Hit {
                block: here,
                neighbor: previous,
            });
        }
        let axis = if next.x <= next.y && next.x <= next.z {
            0
        } else if next.y <= next.z {
            1
        } else {
            2
        };
        if next[axis] > reach {
            return None;
        }
        previous = here;
        here[axis] += step[axis];
        next[axis] += delta[axis];
    }
}

pub struct Player {
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    vertical_speed: f32,
    grounded: bool,
}

impl Player {
    pub fn new(feet: Vec3) -> Self {
        Self {
            feet,
            yaw: 0.68,
            pitch: -0.19,
            vertical_speed: 0.0,
            grounded: false,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.feet + Vec3::Y * 1.61
    }

    pub fn look(&self) -> Vec3 {
        vec3(
            self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.cos() * self.pitch.cos(),
        )
    }

    pub fn overlaps(&self, block: IVec3) -> bool {
        let (lo, hi) = bounds(self.feet);
        let block = block.as_vec3();
        lo.cmplt(block + Vec3::ONE).all() && hi.cmpgt(block).all()
    }

    pub fn step(
        &mut self,
        world: &World,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        dt: f32,
    ) {
        let dt = dt.clamp(0.0, 0.05);
        let forward_vector = vec3(self.yaw.sin(), 0.0, self.yaw.cos());
        let right_vector = vec3(-self.yaw.cos(), 0.0, self.yaw.sin());
        let in_water = world.block((self.feet + Vec3::Y * 0.6).floor().as_ivec3()) == Block::Water;
        let speed = if in_water {
            2.6
        } else if sprint {
            7.1
        } else {
            4.6
        };
        let walk =
            (forward_vector * forward + right_vector * side).clamp_length_max(1.0) * speed * dt;
        if jump && (self.grounded || in_water) {
            self.vertical_speed = if in_water { 3.4 } else { 7.1 };
        }
        self.vertical_speed =
            (self.vertical_speed - if in_water { 5.0 } else { 20.0 } * dt).max(-14.0);
        self.move_axis(world, 0, walk.x);
        self.move_axis(world, 2, walk.z);
        self.grounded = false;
        if !self.move_axis(world, 1, self.vertical_speed * dt) {
            self.grounded = self.vertical_speed < 0.0;
            self.vertical_speed = 0.0;
        }
        if self.feet.y < -8.0 {
            *self = Self::new(world.spawn());
        }
    }

    fn move_axis(&mut self, world: &World, axis: usize, amount: f32) -> bool {
        if amount == 0.0 {
            return true;
        }
        let mut candidate = self.feet;
        candidate[axis] += amount;
        let (lo, hi) = bounds(candidate);
        if lo.x < -EDGE as f32 || hi.x > EDGE as f32 || lo.z < -EDGE as f32 || hi.z > EDGE as f32 {
            return false;
        }
        let a = lo.floor().as_ivec3();
        let b = (hi - Vec3::splat(0.0001)).floor().as_ivec3();
        for y in a.y..=b.y {
            for z in a.z..=b.z {
                for x in a.x..=b.x {
                    if world.block(ivec3(x, y, z)).solid() {
                        // Stop flush against the first occupied slab; don't leave a timestep-sized gap.
                        let block = ivec3(x, y, z)[axis] as f32;
                        let surface = if amount < 0.0 { block + 1.0 } else { block };
                        let extent = if axis == 1 {
                            if amount < 0.0 { 0.0 } else { 1.78 }
                        } else if amount < 0.0 {
                            -0.29
                        } else {
                            0.29
                        };
                        self.feet[axis] =
                            surface - extent + if amount < 0.0 { 0.0002 } else { -0.0002 };
                        return false;
                    }
                }
            }
        }
        self.feet = candidate;
        true
    }
}

fn bounds(feet: Vec3) -> (Vec3, Vec3) {
    (
        feet + vec3(-0.29, 0.0, -0.29),
        feet + vec3(0.29, 1.78, 0.29),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_selection_reports_the_placeable_face_and_enforces_range() {
        let mut world = World::generated();
        let p = ivec3(0, 24, 2);
        world.paint(p, Block::Brick);
        let from = vec3(0.5, 24.5, 0.5);
        assert_eq!(cast(&world, from, Vec3::Z, 1.49), None);
        assert_eq!(
            cast(&world, from, Vec3::Z, 1.5),
            Some(Hit {
                block: p,
                neighbor: p - IVec3::Z
            })
        );
        assert_eq!(
            cast(&world, vec3(0.5, 24.5, 4.0), -Vec3::Z, 1.5),
            Some(Hit {
                block: p,
                neighbor: p + IVec3::Z
            })
        );
    }

    #[test]
    fn spawn_settles_and_jumps() {
        let world = World::generated();
        let mut player = Player::new(world.spawn());
        for _ in 0..12 {
            player.step(&world, 0.0, 0.0, false, false, 0.016);
        }
        let ground = player.feet.y;
        player.step(&world, 0.0, 0.0, true, false, 0.016);
        assert!(player.feet.y > ground);
    }

    #[test]
    fn wall_prevents_walking_into_a_block() {
        let mut world = World::generated();
        for y in 24..=25 {
            world.paint(ivec3(0, y, 1), Block::Stone);
        }
        let mut player = Player::new(vec3(0.5, 24.0, 0.4));
        assert!(!player.move_axis(&world, 2, 0.45));
        assert!(player.feet.z <= 0.711);
        assert!(!player.overlaps(ivec3(0, 24, 1)));
    }

    #[test]
    fn edits_round_trip_and_do_not_allow_editing_bedrock() {
        let mut world = World::generated();
        let added = ivec3(1, 24, 2);
        let dug = (world.spawn() - Vec3::Y).floor().as_ivec3();
        assert!(world.paint(added, Block::Brick));
        assert!(world.paint(dug, Block::Air));
        assert!(!world.paint(IVec3::ZERO, Block::Air));
        let mut copy = World::generated();
        copy.load_edits(&(world.save() + "0,0,0,0\nnot valid\n"));
        assert_eq!(copy.block(added), Block::Brick);
        assert_eq!(copy.block(dug), Block::Air);
        assert_eq!(copy.block(IVec3::ZERO), Block::Bedrock);
    }
}
