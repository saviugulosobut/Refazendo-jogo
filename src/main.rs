mod draw;
#[cfg(target_arch = "wasm32")]
mod rayview;
#[cfg(not(target_arch = "wasm32"))]
mod scene;
mod ui;

use bloco_leve::{Block, PALETTE, Player, REACH, World, cast};
use glam::{IVec3, Vec2, Vec3, vec2, vec3};

// Both platform adapters provide these key states to the same game loop.
const W: u32 = 1 << 0;
const S: u32 = 1 << 1;
const A: u32 = 1 << 2;
const D: u32 = 1 << 3;
const SPACE: u32 = 1 << 4;
const SHIFT: u32 = 1 << 5;
const ESCAPE: u32 = 1 << 6;
const ENTER: u32 = 1 << 7;
const RESET: u32 = 1 << 8;
const SLOT_BASE: u32 = 1 << 9;

struct Input {
    held: u32,
    pressed: u32,
    mouse: Vec2,
    movement: Vec2,
    left: bool,
    right: bool,
    wheel: f32,
    locked: bool,
    now: f64,
    dt: f32,
}

struct Game {
    world: World,
    player: Player,
    selected: usize,
    active: bool,
    started: bool,
    was_locked: bool,
    status: Option<(&'static str, f64)>,
}

type Edit = Option<IVec3>;

impl Game {
    fn new() -> Self {
        let mut world = World::generated();
        if let Some(data) = storage::read() {
            world.load_edits(&data);
        }
        let player = Player::new(world.spawn());
        Self {
            world,
            player,
            selected: 0,
            active: false,
            started: false,
            was_locked: false,
            status: None,
        }
    }

    fn update(&mut self, input: &Input) -> Edit {
        let unlocked = self.was_locked && !input.locked;
        self.was_locked = self.active && input.locked;

        if self.active && (input.pressed & ESCAPE != 0 || unlocked) {
            self.active = false;
            self.was_locked = false;
            platform::grab(false);
            return None;
        }
        if !self.active {
            if input.pressed & ENTER != 0 || input.left && ui::play_button().contains(input.mouse) {
                self.active = true;
                self.started = true;
                platform::grab(true);
            }
            return None;
        }

        let delta = input.movement * -0.0031;
        self.player.yaw = (self.player.yaw + delta.x).rem_euclid(std::f32::consts::TAU);
        self.player.pitch = (self.player.pitch + delta.y).clamp(-1.53, 1.53);
        let axis = |a, b| {
            f32::from(u8::from(input.held & a != 0)) - f32::from(u8::from(input.held & b != 0))
        };
        self.player.step(
            &self.world,
            axis(W, S),
            axis(D, A),
            input.held & SPACE != 0,
            input.held & SHIFT != 0,
            input.dt,
        );
        for i in 0..PALETTE.len() {
            if input.pressed & (SLOT_BASE << i) != 0 {
                self.selected = i;
            }
        }
        if input.wheel.abs() > 0.0 {
            self.selected = (self.selected as i32 - input.wheel.signum() as i32)
                .rem_euclid(PALETTE.len() as i32) as usize;
        }
        if input.pressed & RESET != 0 {
            self.player = Player::new(self.world.spawn());
            self.status = Some(("De volta ao ponto inicial", input.now + 2.0));
        }

        if (input.left || input.right)
            && let Some(hit) = cast(&self.world, self.player.eye(), self.player.look(), REACH)
        {
            let (cell, block, message) = if input.left {
                (hit.block, Block::Air, "Bloco removido")
            } else {
                (hit.neighbor, PALETTE[self.selected], "Bloco colocado")
            };
            let available =
                input.left || !self.player.overlaps(cell) && !self.world.block(cell).solid();
            if available && self.world.paint(cell, block) {
                let saved = storage::write(&self.world.save());
                self.status = Some((
                    if saved {
                        message
                    } else {
                        "Salvamento indisponível"
                    },
                    input.now + 2.0,
                ));
                return Some(cell);
            }
        }
        None
    }

    fn camera(&self) -> (Vec3, Vec3) {
        if self.started {
            (self.player.eye(), self.player.look())
        } else {
            let eye = vec3(-17.0, 24.5, -13.0);
            (eye, (vec3(9.0, 7.2, 26.0) - eye).normalize())
        }
    }

    fn target(&self) -> Option<IVec3> {
        self.active
            .then(|| {
                cast(&self.world, self.player.eye(), self.player.look(), REACH).map(|hit| hit.block)
            })
            .flatten()
    }

    fn draw_ui(&self, input: &Input, target: Option<IVec3>) {
        if self.active {
            ui::game(
                &self.player,
                self.selected,
                target.map(|target| self.world.block(target)),
                self.status,
                input.now,
            );
        } else {
            ui::menu(self.started, input.mouse);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::*;
    use macroquad::prelude::*;

    pub fn grab(enabled: bool) {
        set_cursor_grab(enabled);
        show_mouse(!enabled);
    }

    pub fn config() -> macroquad::conf::Conf {
        macroquad::conf::Conf {
            miniquad_conf: Conf {
                window_title: "Bloco Leve • Edição Rust".into(),
                window_width: 1120,
                window_height: 700,
                window_resizable: true,
                high_dpi: false,
                sample_count: 1,
                ..Default::default()
            },
            draw_call_vertex_capacity: 4000,
            draw_call_index_capacity: 6000,
            ..Default::default()
        }
    }

    const KEYS: &[(KeyCode, u32)] = &[
        (KeyCode::W, W),
        (KeyCode::Up, W),
        (KeyCode::S, S),
        (KeyCode::Down, S),
        (KeyCode::A, A),
        (KeyCode::Left, A),
        (KeyCode::D, D),
        (KeyCode::Right, D),
        (KeyCode::Space, SPACE),
        (KeyCode::LeftShift, SHIFT),
        (KeyCode::RightShift, SHIFT),
        (KeyCode::Escape, ESCAPE),
        (KeyCode::E, ESCAPE),
        (KeyCode::Enter, ENTER),
        (KeyCode::R, RESET),
        (KeyCode::Key1, SLOT_BASE),
        (KeyCode::Key2, SLOT_BASE << 1),
        (KeyCode::Key3, SLOT_BASE << 2),
        (KeyCode::Key4, SLOT_BASE << 3),
        (KeyCode::Key5, SLOT_BASE << 4),
        (KeyCode::Key6, SLOT_BASE << 5),
        (KeyCode::Key7, SLOT_BASE << 6),
    ];

    pub async fn run() {
        let mut game = Game::new();
        let mut scene = crate::scene::Scene::new(&game.world);

        loop {
            let mut held = 0;
            let mut pressed = 0;
            for &(key, bit) in KEYS {
                if is_key_down(key) {
                    held |= bit;
                }
                if is_key_pressed(key) {
                    pressed |= bit;
                }
            }
            let input = Input {
                held,
                pressed,
                mouse: Vec2::from(mouse_position()),
                movement: -mouse_delta_position() * vec2(screen_width(), screen_height()) * 0.5,
                left: is_mouse_button_pressed(MouseButton::Left),
                right: is_mouse_button_pressed(MouseButton::Right),
                wheel: mouse_wheel().1,
                locked: false,
                now: get_time(),
                dt: get_frame_time(),
            };
            if let Some(p) = game.update(&input) {
                scene.changed(&game.world, p);
            }

            let (eye, look) = game.camera();
            clear_background(draw::INK);
            crate::scene::sky(look);
            set_camera(&Camera3D {
                position: eye,
                target: eye + look,
                up: Vec3::Y,
                fovy: 62_f32.to_radians(),
                z_near: 0.07,
                z_far: 78.0,
                ..Default::default()
            });
            scene.draw(eye, look);
            crate::scene::clouds();
            let target = game.target();
            if let Some(target) = target {
                draw_cube_wires(
                    target.as_vec3() + Vec3::splat(0.5),
                    Vec3::splat(1.014),
                    draw::WHITE_BLUE,
                );
            }
            set_default_camera();
            game.draw_ui(&input, target);
            next_frame().await;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn window_config() -> macroquad::conf::Conf {
    platform::config()
}

#[cfg(not(target_arch = "wasm32"))]
#[macroquad::main(window_config)]
async fn main() {
    platform::run().await;
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::*;
    use std::cell::RefCell;

    struct WebState {
        game: Game,
        renderer: rayview::RayView,
    }
    thread_local! { static STATE: RefCell<Option<WebState>> = const { RefCell::new(None) }; }

    unsafe extern "C" {
        fn canvas_grab(active: u32);
    }

    pub fn grab(enabled: bool) {
        // The host updates cursor capture; no borrowed memory is passed.
        unsafe {
            canvas_grab(u32::from(enabled));
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn bloco_frame(
        width: f32,
        height: f32,
        held: u32,
        pressed: u32,
        mouse_x: f32,
        mouse_y: f32,
        dx: f32,
        dy: f32,
        buttons: u32,
        wheel: f32,
        locked: u32,
        now: f64,
        dt: f32,
    ) {
        draw::size(width.max(1.0), height.max(1.0));
        STATE.with_borrow_mut(|state| {
            let state = state.get_or_insert_with(|| WebState {
                game: Game::new(),
                renderer: rayview::RayView::new(),
            });
            let input = Input {
                held,
                pressed,
                mouse: vec2(mouse_x, mouse_y),
                movement: vec2(dx, dy),
                left: buttons & 1 != 0,
                right: buttons & 2 != 0,
                wheel,
                locked: locked != 0,
                now,
                dt,
            };
            let edited = state.game.update(&input).is_some();
            let (eye, look) = state.game.camera();
            let target = state.game.target();
            state
                .renderer
                .draw(&state.game.world, eye, look, target, now, edited);
            state.game.draw_ui(&input, target);
        });
    }
}

mod storage {
    use bloco_leve::SAVE_LIMIT;

    #[cfg(target_arch = "wasm32")]
    unsafe extern "C" {
        fn bloco_save_read(dst: *mut u8, capacity: usize) -> i32;
        fn bloco_save_write(src: *const u8, len: usize) -> i32;
    }

    pub fn read() -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            let mut bytes = vec![0; SAVE_LIMIT];
            // The host writes at most capacity bytes and returns the count or zero.
            let len = unsafe { bloco_save_read(bytes.as_mut_ptr(), bytes.len()) };
            let len = usize::try_from(len)
                .ok()
                .filter(|&len| len > 0 && len <= bytes.len())?;
            bytes.truncate(len);
            String::from_utf8(bytes).ok()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::io::Read;
            let file = std::fs::File::open(".bloco-leve-world").ok()?;
            let mut data = String::new();
            file.take((SAVE_LIMIT + 1) as u64)
                .read_to_string(&mut data)
                .ok()?;
            (data.len() <= SAVE_LIMIT).then_some(data)
        }
    }

    pub fn write(data: &str) -> bool {
        if data.len() > SAVE_LIMIT {
            return false;
        }
        #[cfg(target_arch = "wasm32")]
        // The host reads this buffer synchronously and does not keep the pointer.
        unsafe {
            bloco_save_write(data.as_ptr(), data.len()) != 0
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::fs::write(".bloco-leve-world.tmp", data)
                .and_then(|()| std::fs::rename(".bloco-leve-world.tmp", ".bloco-leve-world"))
                .is_ok()
        }
    }
}
