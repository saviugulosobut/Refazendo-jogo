use crate::draw::*;
use bloco_leve::{Block, PALETTE, Player};
use glam::{Vec2, vec2};

const GOLD: Color = Color::from_hex(0xf3ca83);
const STROKE: Color = Color::from_hex(0x47675c);

fn text(msg: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(msg, x, y, size, color);
}

fn centered(msg: &str, x: f32, y: f32, size: f32, color: Color) {
    text(
        msg,
        x - measure_text(msg, None, size as u16, 1.0).width * 0.5,
        y,
        size,
        color,
    );
}

fn panel(rect: Rect) {
    draw_rectangle(
        rect.x + 4.0,
        rect.y + 5.0,
        rect.w,
        rect.h,
        Color::new(0.0, 0.0, 0.0, 0.26),
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(INK.r, INK.g, INK.b, 0.95),
    );
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, STROKE);
}

fn card() -> (Rect, f32) {
    let scale = (screen_height() / 560.0)
        .min(screen_width() / 416.0)
        .clamp(0.55, 1.15);
    let x = (screen_width() * 0.075).min(86.0);
    let h = 434.0 * scale;
    let y = ((screen_height() - h) * 0.51).max(27.0 * scale);
    (Rect::new(x, y, 366.0 * scale, h), scale)
}

pub fn play_button() -> Rect {
    let (r, s) = card();
    Rect::new(r.x + s * 24.0, r.y + s * 213.0, r.w - s * 48.0, s * 44.0)
}

pub fn menu(started: bool, cursor: Vec2) {
    let (r, s) = card();
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.035, 0.09, 0.09, 0.17));
    panel(r);
    draw_rectangle(r.x, r.y, r.w, 3.0 * s, MINT);
    let ink_x = r.x + s * 24.0;
    let row = |y| r.y + s * y;
    draw_rectangle(ink_x, row(24.0), s * 11.0, s * 11.0, MINT);
    text(
        "BL / EDIÇÃO RUST",
        ink_x + s * 20.0,
        row(34.0),
        s * 15.0,
        MINT,
    );
    text("Bloco", ink_x, row(96.0), 67.0 * s, WHITE_BLUE);
    text("Leve", ink_x, row(155.0), 67.0 * s, MINT);
    text(
        "Explore a ilha. Construa do seu jeito.",
        ink_x,
        row(188.0),
        17.0 * s,
        MUTED,
    );

    let button = play_button();
    let color = if button.contains(cursor) { GOLD } else { MINT };
    draw_rectangle(button.x, button.y, button.w, button.h, color);
    text(
        if started { "Continuar" } else { "Jogar agora" },
        ink_x + 14.0 * s,
        row(242.0),
        23.0 * s,
        INK,
    );
    text(
        "ENTER",
        button.x + button.w - s * 60.0,
        row(240.0),
        13.0 * s,
        INK,
    );

    draw_line(
        ink_x,
        row(279.0),
        r.x + r.w - s * 24.0,
        row(279.0),
        1.0,
        STROKE,
    );
    for (i, (key, label)) in [
        ("W A S D", "Andar  /  Shift para correr"),
        ("MOUSE", "Olhar  /  esquerdo quebra"),
        ("DIREITO", "Colocar bloco"),
        ("ESPAÇO", "Pular  /  1–7 escolhe bloco"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = row(306.0 + i as f32 * 26.0);
        text(key, ink_x, y, 13.0 * s, GOLD);
        text(label, ink_x + 82.0 * s, y, 15.0 * s, WHITE_BLUE);
    }
    text(
        "ESC pausa  ·  R volta ao início",
        ink_x,
        row(412.0),
        14.0 * s,
        MUTED,
    );
    if w > 640.0 {
        text("01 / ILHA VERDE", w - 156.0, 39.0, 18.0, WHITE_BLUE);
        text("MUNDO VOXEL", w - 145.0, h - 24.0, 16.0, WHITE_BLUE);
    }
}

pub fn game(
    player: &Player,
    slot: usize,
    target: Option<Block>,
    status: Option<(&str, f64)>,
    now: f64,
) {
    let w = screen_width();
    let h = screen_height();
    let margin = 14.0;
    let zoom = (w / 440.0).clamp(0.68, 1.0);
    let center = vec2(w * 0.5, h * 0.5);
    let head = Rect::new(margin, margin, 184.0 * zoom, 54.0 * zoom);
    panel(head);
    draw_rectangle(head.x, head.y, 3.0, head.h, MINT);
    text(
        "BLOCO LEVE",
        head.x + 12.0 * zoom,
        head.y + 22.0 * zoom,
        18.0 * zoom,
        WHITE_BLUE,
    );
    text(
        "01 / ILHA VERDE",
        head.x + 12.0 * zoom,
        head.y + 41.0 * zoom,
        13.0 * zoom,
        MINT,
    );

    if w >= 500.0 {
        let rect = Rect::new(w - margin - 185.0, margin, 185.0, 54.0);
        panel(rect);
        text("POSIÇÃO", rect.x + 13.0, rect.y + 21.0, 12.0, MUTED);
        let cell = player.feet.floor().as_ivec3();
        text(
            &format!("X {:+03}   Y {:02}   Z {:+03}", cell.x, cell.y, cell.z),
            rect.x + 13.0,
            rect.y + 40.0,
            16.0,
            WHITE_BLUE,
        );
    }

    for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let a = center + direction * 4.0;
        let b = center + direction * 11.0;
        draw_line(a.x, a.y, b.x, b.y, 3.0, INK);
        draw_line(a.x, a.y, b.x, b.y, 1.1, WHITE_BLUE);
    }
    if let Some(block) = target {
        let pill = Rect::new(center.x - 44.0, center.y + 18.0, 88.0, 21.0);
        panel(pill);
        centered(block.label(), center.x, pill.y + 15.0, 14.0, WHITE_BLUE);
    }

    let step = 50.0 * zoom;
    let y = h - 72.0 * zoom;
    let x = center.x - PALETTE.len() as f32 * step * 0.5;
    centered(
        PALETTE[slot].label(),
        center.x,
        y - 12.0 * zoom,
        20.0 * zoom,
        WHITE_BLUE,
    );
    for (i, block) in PALETTE.iter().enumerate() {
        let x = x + i as f32 * step;
        let size = step - 4.0 * zoom;
        panel(Rect::new(x, y, size, size));
        if i == slot {
            draw_rectangle_lines(x, y, size, size, 2.0, MINT);
        }
        tile_icon(*block, x + 14.0 * zoom, y + 14.0 * zoom, 22.0 * zoom);
        text(
            &(i + 1).to_string(),
            x + 5.0 * zoom,
            y + 13.0 * zoom,
            12.0 * zoom,
            if i == slot { GOLD } else { MUTED },
        );
    }
    if let Some((msg, _)) = status.filter(|(_, until)| now < *until) {
        let y = y - 60.0 * zoom;
        panel(Rect::new(
            center.x - 95.0 * zoom,
            y,
            190.0 * zoom,
            24.0 * zoom,
        ));
        centered(msg, center.x, y + 17.0 * zoom, 15.0 * zoom, GOLD);
    }
    centered(
        "1–7 / RODA  ·  ESC / PAUSAR",
        center.x,
        h - 8.0 * zoom,
        12.0 * zoom,
        WHITE_BLUE,
    );
}
