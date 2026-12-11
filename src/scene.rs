use bloco_leve::{Block, CHUNK, EDGE, HEIGHT, SIDE, World, hash};
use macroquad::prelude::*;

const TILES: u16 = 11;
const TILE: u16 = 16;
const RADIUS: f32 = 36.0;
const GRID: i32 = SIDE / CHUNK;

pub struct Scene {
    atlas: Texture2D,
    chunks: Vec<Vec<Mesh>>,
}

impl Scene {
    pub fn new(world: &World) -> Self {
        let atlas = atlas();
        let chunks = (0..GRID * GRID)
            .map(|i| mesh(world, &atlas, i % GRID, i / GRID))
            .collect();
        Self { atlas, chunks }
    }

    pub fn changed(&mut self, world: &World, p: IVec3) {
        let mut dirty = Vec::with_capacity(4);
        for p in [p, p + IVec3::X, p - IVec3::X, p + IVec3::Z, p - IVec3::Z] {
            if (-EDGE..EDGE).contains(&p.x) && (-EDGE..EDGE).contains(&p.z) {
                let x = (p.x + EDGE) / CHUNK;
                let z = (p.z + EDGE) / CHUNK;
                if !dirty.contains(&(x, z)) {
                    dirty.push((x, z));
                }
            }
        }
        for (x, z) in dirty {
            self.chunks[(z * GRID + x) as usize] = mesh(world, &self.atlas, x, z);
        }
    }

    pub fn draw(&self, eye: Vec3, look: Vec3) {
        // Draw a small view radius and batch only exposed voxel faces.
        let forward = look.xz().normalize_or_zero();
        for (i, meshes) in self.chunks.iter().enumerate() {
            let i = i as i32;
            let chunk_min = vec2(
                (i % GRID * CHUNK - EDGE) as f32,
                (i / GRID * CHUNK - EDGE) as f32,
            );
            let size = Vec2::splat(CHUNK as f32);
            let distance = eye
                .xz()
                .distance_squared(eye.xz().clamp(chunk_min, chunk_min + size));
            let offset = chunk_min + size * 0.5 - eye.xz();
            if distance <= RADIUS * RADIUS && offset.dot(forward) > -(CHUNK as f32) {
                for mesh in meshes {
                    draw_mesh(mesh);
                }
            }
        }
    }
}

const X_FACE: [Vec3; 4] = [Vec3::X, vec3(1.0, 0.0, 1.0), Vec3::ONE, vec3(1.0, 1.0, 0.0)];
const LEFT_FACE: [Vec3; 4] = [Vec3::Z, Vec3::ZERO, Vec3::Y, vec3(0.0, 1.0, 1.0)];
const TOP_FACE: [Vec3; 4] = [Vec3::Y, vec3(1.0, 1.0, 0.0), Vec3::ONE, vec3(0.0, 1.0, 1.0)];
const BOTTOM_FACE: [Vec3; 4] = [Vec3::Z, vec3(1.0, 0.0, 1.0), Vec3::X, Vec3::ZERO];
const Z_FACE: [Vec3; 4] = [vec3(1.0, 0.0, 1.0), Vec3::Z, vec3(0.0, 1.0, 1.0), Vec3::ONE];
const BACK_FACE: [Vec3; 4] = [Vec3::ZERO, Vec3::X, vec3(1.0, 1.0, 0.0), Vec3::Y];

const FACES: [(IVec3, [Vec3; 4], f32); 6] = [
    (IVec3::X, X_FACE, 0.83),
    (IVec3::NEG_X, LEFT_FACE, 0.71),
    (IVec3::Y, TOP_FACE, 1.0),
    (IVec3::NEG_Y, BOTTOM_FACE, 0.55),
    (IVec3::Z, Z_FACE, 0.76),
    (IVec3::NEG_Z, BACK_FACE, 0.89),
];

fn mesh(world: &World, atlas: &Texture2D, chunk_x: i32, chunk_z: i32) -> Vec<Mesh> {
    let mut meshes = Vec::new();
    let mut data = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: Some(atlas.clone()),
    };
    let start_x = chunk_x * CHUNK - EDGE;
    let start_z = chunk_z * CHUNK - EDGE;

    for z in start_z..start_z + CHUNK {
        for x in start_x..start_x + CHUNK {
            for y in 0..HEIGHT {
                let p = ivec3(x, y, z);
                let block = world.block(p);
                if block == Block::Air {
                    continue;
                }
                let variation = 0.91 + (hash(x, z, y as u32) & 31) as f32 * (0.09 / 31.0);
                for (direction, corners, light) in FACES {
                    let next = world.block(p + direction);
                    if (y == 0 && direction.y < 0)
                        || !(next == Block::Air || next == Block::Water && block != Block::Water)
                    {
                        continue;
                    }
                    // Each chunk stays below Macroquad's streaming batch limits.
                    if data.vertices.len() >= 3840 {
                        meshes.push(data);
                        data = Mesh {
                            vertices: Vec::new(),
                            indices: Vec::new(),
                            texture: Some(atlas.clone()),
                        };
                    }
                    let color =
                        Color::new(light * variation, light * variation, light * variation, 1.0);
                    let base = data.vertices.len() as u16;
                    let tile = tile_for(block, direction.y);
                    let width = f32::from(TILE * TILES);
                    let u = (f32::from(tile * TILE) + 0.5) / width;
                    let u2 = (f32::from((tile + 1) * TILE) - 0.5) / width;
                    let v = 0.5 / f32::from(TILE);
                    let uv = [vec2(u, 1.0 - v), vec2(u2, 1.0 - v), vec2(u2, v), vec2(u, v)];
                    for (mut corner, uv) in corners.into_iter().zip(uv) {
                        if block == Block::Water && corner.y == 1.0 && y == bloco_leve::SEA {
                            corner.y = 0.91;
                        }
                        data.vertices
                            .push(Vertex::new2(p.as_vec3() + corner, uv, color));
                    }
                    data.indices.extend_from_slice(&[
                        base,
                        base + 1,
                        base + 2,
                        base,
                        base + 2,
                        base + 3,
                    ]);
                }
            }
        }
    }
    if !data.indices.is_empty() {
        meshes.push(data);
    }
    meshes
}

fn tile_for(block: Block, face_y: i32) -> u16 {
    match block {
        Block::Grass if face_y > 0 => 0,
        Block::Grass if face_y == 0 => 1,
        Block::Grass | Block::Soil => 2,
        Block::Stone => 3,
        Block::Sand => 4,
        Block::Wood if face_y == 0 => 5,
        Block::Wood => 6,
        Block::Leaves => 7,
        Block::Brick => 8,
        Block::Water => 9,
        Block::Bedrock | Block::Air => 10,
    }
}

fn atlas() -> Texture2D {
    let mut image = Image::gen_image_color(TILE * TILES, TILE, WHITE);
    for tile in 0..TILES {
        for y in 0..TILE {
            for x in 0..TILE {
                let (x_seed, y_seed) = (i32::from(x), i32::from(y));
                let n = (hash(x_seed, y_seed, tile.into()) % 25) as i16 - 12;
                let base = match tile {
                    0 => (95, 163, 77),
                    1 if y < 2 + (hash(x_seed, 0, 12) & 3) as u16 => (92, 161, 77),
                    1 | 2 => (147, 103, 68),
                    3 if (y + 3 * x).is_multiple_of(17) => (101, 122, 126),
                    3 => (126, 143, 143),
                    4 => (223, 196, 141),
                    5 if x.is_multiple_of(5) => (115, 77, 54),
                    5 => (157, 109, 72),
                    6 if x.min(15 - x).min(y.min(15 - y)).is_multiple_of(3) => (137, 91, 53),
                    6 => (194, 142, 87),
                    7 => (54, 114, 72),
                    8 if y.is_multiple_of(5) || (x + (y / 5 % 2) * 5).is_multiple_of(10) => {
                        (196, 151, 126)
                    }
                    8 => (164, 83, 67),
                    9 if y.is_multiple_of(6) && (x + 5 * y) % 13 < 5 => (105, 183, 173),
                    9 => (61, 148, 162),
                    _ => (60, 75, 79),
                };
                let rgb = |v: i16| (v + n).clamp(0, 255) as u8;
                image.set_pixel(
                    u32::from(tile * TILE + x),
                    y.into(),
                    Color::from_rgba(rgb(base.0), rgb(base.1), rgb(base.2), 255),
                );
            }
        }
    }
    let atlas = Texture2D::from_image(&image);
    atlas.set_filter(FilterMode::Nearest);
    atlas
}

pub fn sky(look: Vec3) {
    let w = screen_width();
    let h = screen_height();
    let top = Color::from_hex(0x5593a7);
    let low = Color::from_hex(0xd6eac6);
    for row in 0..32 {
        let t = ((row as f32 / 31.0 - 0.20 * look.y) * 1.23).clamp(0.0, 1.0);
        let col = Color::new(
            top.r + (low.r - top.r) * t,
            top.g + (low.g - top.g) * t,
            top.b + (low.b - top.b) * t,
            1.0,
        );
        draw_rectangle(0.0, row as f32 * h / 32.0, w, h / 32.0 + 1.0, col);
    }
}

pub fn clouds() {
    let tint = Color::from_hex(0xc7e3d7);
    for (x, z, w) in [
        (-23.0, 27.0, 8.0),
        (12.0, 38.0, 6.0),
        (29.0, 4.0, 10.0),
        (-25.0, -26.0, 7.0),
        (5.0, -39.0, 9.5),
    ] {
        draw_cube(vec3(x, 26.8, z), vec3(w, 0.55, 2.2), None, tint);
        draw_cube(
            vec3(x - 0.8, 27.32, z - 0.3),
            vec3(w * 0.54, 0.54, 2.55),
            None,
            tint,
        );
    }
}
