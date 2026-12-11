use bloco_leve::Block;

#[cfg(not(target_arch = "wasm32"))]
pub use macroquad::prelude::{
    Color, Rect, draw_line, draw_rectangle, draw_rectangle_lines, draw_text, measure_text,
    screen_height, screen_width,
};

#[cfg(target_arch = "wasm32")]
pub use web::*;

pub const INK: Color = Color::from_hex(0x0d2024);
pub const MINT: Color = Color::from_hex(0x91efb0);
pub const WHITE_BLUE: Color = Color::from_hex(0xf0fbf3);
pub const MUTED: Color = Color::from_hex(0xadc6bd);

pub fn tile_icon(block: Block, x: f32, y: f32, size: f32) {
    let hex = match block {
        Block::Grass => 0x72bc5f,
        Block::Soil => 0xad7851,
        Block::Stone => 0x9bb2b3,
        Block::Sand => 0xeacc8d,
        Block::Wood => 0xc98f59,
        Block::Leaves => 0x478859,
        Block::Brick => 0xc4725f,
        _ => 0x385653,
    };
    draw_rectangle(x, y, size, size, Color::from_hex(hex));
    draw_rectangle(x, y, size, size * 0.23, Color::new(1.0, 1.0, 1.0, 0.20));
    draw_rectangle(
        x + size * 0.78,
        y + size * 0.23,
        size * 0.22,
        size * 0.77,
        Color::new(0.0, 0.0, 0.0, 0.22),
    );
    draw_rectangle(
        x + size * 0.15,
        y + size * 0.38,
        size * 0.25,
        size * 0.19,
        Color::new(1.0, 1.0, 1.0, 0.14),
    );
}

#[cfg(target_arch = "wasm32")]
mod web {
    use glam::Vec2;
    use std::cell::Cell;

    thread_local! {
        static SIZE: Cell<(f32,f32)> = const { Cell::new((1.0, 1.0)) };
    }

    pub fn size(width: f32, height: f32) {
        SIZE.set((width, height));
    }
    pub fn screen_width() -> f32 {
        SIZE.get().0
    }
    pub fn screen_height() -> f32 {
        SIZE.get().1
    }

    #[derive(Clone, Copy)]
    pub struct Color {
        pub r: f32,
        pub g: f32,
        pub b: f32,
        pub a: f32,
    }
    impl Color {
        pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
            Self { r, g, b, a }
        }
        pub const fn from_hex(hex: u32) -> Self {
            Self::new(
                ((hex >> 16) & 255) as f32 / 255.0,
                ((hex >> 8) & 255) as f32 / 255.0,
                (hex & 255) as f32 / 255.0,
                1.0,
            )
        }
        fn pack(self) -> u32 {
            u32::from_be_bytes(
                [self.r, self.g, self.b, self.a].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8),
            )
        }
    }

    #[derive(Clone, Copy)]
    pub struct Rect {
        pub x: f32,
        pub y: f32,
        pub w: f32,
        pub h: f32,
    }
    impl Rect {
        pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
            Self { x, y, w, h }
        }
        pub fn contains(&self, point: Vec2) -> bool {
            point.x >= self.x
                && point.x <= self.x + self.w
                && point.y >= self.y
                && point.y <= self.y + self.h
        }
    }
    pub struct TextDimensions {
        pub width: f32,
    }

    unsafe extern "C" {
        fn canvas_rect(x: f32, y: f32, w: f32, h: f32, color: u32, stroke: f32);
        fn canvas_line(x: f32, y: f32, x2: f32, y2: f32, color: u32, stroke: f32);
        fn canvas_text(ptr: *const u8, len: usize, x: f32, y: f32, pt: f32, color: u32);
        fn canvas_measure(ptr: *const u8, len: usize, pt: f32) -> f32;
        fn canvas_pixels(ptr: *const u8, w: usize, h: usize);
    }

    pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
        // This import only receives scalar values.
        unsafe { canvas_rect(x, y, w, h, color.pack(), 0.0) }
    }
    pub fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, stroke: f32, color: Color) {
        // This import only receives scalar values.
        unsafe { canvas_rect(x, y, w, h, color.pack(), stroke) }
    }
    pub fn draw_line(x: f32, y: f32, x2: f32, y2: f32, stroke: f32, color: Color) {
        // This import only receives scalar values.
        unsafe { canvas_line(x, y, x2, y2, color.pack(), stroke) }
    }
    pub fn draw_text(msg: &str, x: f32, y: f32, pt: f32, color: Color) {
        // The host decodes exactly len bytes before the call returns.
        unsafe { canvas_text(msg.as_ptr(), msg.len(), x, y, pt, color.pack()) }
    }
    pub fn measure_text(msg: &str, _: Option<()>, pt: u16, _: f32) -> TextDimensions {
        // The host decodes exactly len bytes before the call returns.
        TextDimensions {
            width: unsafe { canvas_measure(msg.as_ptr(), msg.len(), pt.into()) },
        }
    }
    pub fn pixels(data: &[u8], w: usize, h: usize) {
        assert_eq!(data.len(), w * h * 4);
        // The host consumes this RGBA buffer synchronously.
        unsafe { canvas_pixels(data.as_ptr(), w, h) }
    }
}
