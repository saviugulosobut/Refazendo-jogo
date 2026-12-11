"use strict";

// Only browser I/O lives here. Rust renders the world and decides what inputs do.
const canvas = document.getElementById("glcanvas");
const loading = document.getElementById("loading");
const ctx = canvas.getContext("2d", { alpha: false });
const raster = document.createElement("canvas");
const rasterCtx = raster.getContext("2d", { alpha: false });
const saveKey = "bloco-leve-world-v1";
const encoder = new TextEncoder();
const decoder = new TextDecoder();

let game;
let image;
const bytes = (ptr, length) => new Uint8Array(game.memory.buffer, ptr, length);
const read = (ptr, length) => decoder.decode(bytes(ptr, length));
function color(rgba) {
    return `rgba(${rgba >>> 24},${(rgba >>> 16) & 255},${(rgba >>> 8) & 255},${(rgba & 255) / 255})`;
}
function setFont(pt) {
    ctx.font = `600 ${pt}px system-ui, sans-serif`;
    ctx.textBaseline = "alphabetic";
}

const io = {
    canvas_pixels(ptr, w, h) {
        if (!image || image.width !== w || image.height !== h) {
            raster.width = w;
            raster.height = h;
            image = new ImageData(w, h);
        }
        image.data.set(bytes(ptr, w * h * 4));
        rasterCtx.putImageData(image, 0, 0);
        ctx.imageSmoothingEnabled = false;
        ctx.drawImage(raster, 0, 0, canvas.width, canvas.height);
    },
    canvas_rect(x, y, w, h, rgba, stroke) {
        const css = color(rgba);
        if (stroke) {
            ctx.strokeStyle = css;
            ctx.lineWidth = stroke;
            ctx.strokeRect(x, y, w, h);
        } else {
            ctx.fillStyle = css;
            ctx.fillRect(x, y, w, h);
        }
    },
    canvas_line(x, y, x2, y2, rgba, stroke) {
        ctx.strokeStyle = color(rgba);
        ctx.lineWidth = stroke;
        ctx.beginPath();
        ctx.moveTo(x, y);
        ctx.lineTo(x2, y2);
        ctx.stroke();
    },
    canvas_text(ptr, len, x, y, pt, rgba) {
        setFont(pt);
        ctx.fillStyle = color(rgba);
        ctx.fillText(read(ptr, len), x, y);
    },
    canvas_measure(ptr, len, pt) {
        setFont(pt);
        return ctx.measureText(read(ptr, len)).width;
    },
    canvas_grab(active) {
        if (!active) {
            canvas.style.cursor = "";
            if (document.pointerLockElement === canvas) document.exitPointerLock();
            return;
        }
        const fallback = () => { canvas.style.cursor = "crosshair"; };
        try {
            if (!canvas.requestPointerLock) return fallback();
            canvas.style.cursor = "none";
            canvas.requestPointerLock()?.catch(fallback);
        } catch {
            fallback();
        }
    },
    bloco_save_read(ptr, capacity) {
        try {
            const saved = encoder.encode(localStorage.getItem(saveKey) || "");
            if (saved.length > capacity) return 0;
            bytes(ptr, saved.length).set(saved);
            return saved.length;
        } catch {
            return 0;
        }
    },
    bloco_save_write(ptr, length) {
        try {
            localStorage.setItem(saveKey, read(ptr, length));
            return 1;
        } catch {
            return 0;
        }
    },
};

const keys = new Map(Object.entries({
    KeyW: 1, ArrowUp: 1, KeyS: 2, ArrowDown: 2, KeyA: 4, ArrowLeft: 4, KeyD: 8, ArrowRight: 8,
    Space: 16, ShiftLeft: 32, ShiftRight: 32, Escape: 64, KeyE: 64, Enter: 128, KeyR: 256,
    Digit1: 512, Digit2: 1024, Digit3: 2048, Digit4: 4096, Digit5: 8192, Digit6: 16384, Digit7: 32768,
}));
const down = new Set();
let pressed = 0;
let mx = 0;
let my = 0;
let dx = 0;
let dy = 0;
let buttons = 0;
let wheel = 0;
let lastTime = 0;

window.addEventListener("keydown", (event) => {
    if (document.activeElement !== canvas || event.altKey || event.metaKey || event.ctrlKey) return;
    const key = keys.get(event.code);
    if (!key) return;
    event.preventDefault();
    if (!down.has(event.code)) pressed |= key;
    down.add(event.code);
});
window.addEventListener("keyup", (event) => down.delete(event.code));
window.addEventListener("blur", () => { down.clear(); pressed = 0; buttons = 0; dx = 0; dy = 0; });
canvas.addEventListener("contextmenu", (event) => event.preventDefault());
canvas.addEventListener("mousemove", (event) => {
    mx = event.offsetX;
    my = event.offsetY;
    dx += event.movementX;
    dy += event.movementY;
});
canvas.addEventListener("mousedown", (event) => {
    canvas.focus();
    mx = event.offsetX;
    my = event.offsetY;
    if (event.button === 0) buttons |= 1;
    if (event.button === 2) buttons |= 2;
});
canvas.addEventListener("wheel", (event) => {
    event.preventDefault();
    wheel -= event.deltaY;
}, { passive: false });

function frame(time) {
    const { clientWidth: w, clientHeight: h } = canvas;
    if (canvas.width !== w) canvas.width = w;
    if (canvas.height !== h) canvas.height = h;
    let held = 0;
    for (const key of down) held |= keys.get(key);
    const dt = lastTime ? Math.min((time - lastTime) / 1000, 0.05) : 0;
    lastTime = time;
    game.bloco_frame(w, h, held, pressed, mx, my, dx, dy,
        buttons, wheel, Number(document.pointerLockElement === canvas), time / 1000, dt);
    pressed = buttons = wheel = dx = dy = 0;
    requestAnimationFrame(frame);
}

async function start() {
    if (!ctx || !rasterCtx) throw new Error("Canvas 2D indisponível");
    const response = await fetch("bloco-leve.wasm");
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), { env: io });
    game = instance.exports;
    loading.hidden = true;
    canvas.focus();
    requestAnimationFrame(frame);
}

start().catch((error) => {
    loading.textContent = "Não foi possível iniciar o jogo. Recarregue para tentar novamente.";
    console.error(error);
});
