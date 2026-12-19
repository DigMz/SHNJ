//! Native SDL3 frontend for SHNJ.
//!
//! Run with:
//!
//! ```sh
//! cargo run --no-default-features --features native --bin native
//! ```
//!
//! This is the desktop counterpart to the browser canvas in `src/app.rs`. Both
//! build a [`shnj_core::Scene`] from input and hand it to `shnj_core::render`;
//! the only difference is where the resulting pixels are blitted. SDL3 lives
//! exclusively here because it cannot compile for `wasm32-unknown-unknown`
//! (bare wasm has no libc), so it must never reach the hydrate bundle.

use std::collections::BTreeSet;

use sdl3::{
    event::Event,
    keyboard::Scancode,
    pixels::PixelFormat,
    surface::Surface,
};
use shnj_core::{Frame, Scene, HEIGHT, WIDTH};

/// Translates an SDL3 scancode to the `KeyboardEvent.code` string the browser
/// reports for the same physical key.
///
/// Both are positional identifiers — independent of keyboard layout — so this
/// mapping is what keeps a key press producing the same [`Scene`] in the
/// browser and on the desktop. `Scancode::name()` is deliberately not used: it
/// returns human-readable labels like `"Left Shift"`, not web codes.
// `Scancode`'s digit variants are named `_1`..`_0` upstream; the lint fires on
// those names rather than on anything this match does with them.
#[allow(clippy::just_underscores_and_digits)]
fn web_code(scancode: Scancode) -> Option<String> {
    use Scancode::*;
    let code = match scancode {
        A => "KeyA", B => "KeyB", C => "KeyC", D => "KeyD", E => "KeyE",
        F => "KeyF", G => "KeyG", H => "KeyH", I => "KeyI", J => "KeyJ",
        K => "KeyK", L => "KeyL", M => "KeyM", N => "KeyN", O => "KeyO",
        P => "KeyP", Q => "KeyQ", R => "KeyR", S => "KeyS", T => "KeyT",
        U => "KeyU", V => "KeyV", W => "KeyW", X => "KeyX", Y => "KeyY",
        Z => "KeyZ",

        _1 => "Digit1", _2 => "Digit2", _3 => "Digit3", _4 => "Digit4",
        _5 => "Digit5", _6 => "Digit6", _7 => "Digit7", _8 => "Digit8",
        _9 => "Digit9", _0 => "Digit0",

        Up => "ArrowUp", Down => "ArrowDown",
        Left => "ArrowLeft", Right => "ArrowRight",

        Space => "Space",
        Return => "Enter",
        Escape => "Escape",
        Tab => "Tab",
        Backspace => "Backspace",

        LShift => "ShiftLeft", RShift => "ShiftRight",
        LCtrl => "ControlLeft", RCtrl => "ControlRight",
        LAlt => "AltLeft", RAlt => "AltRight",

        Minus => "Minus", Equals => "Equal",
        LeftBracket => "BracketLeft", RightBracket => "BracketRight",
        Backslash => "Backslash", Semicolon => "Semicolon",
        Apostrophe => "Quote", Grave => "Backquote",
        Comma => "Comma", Period => "Period", Slash => "Slash",

        _ => return None,
    };
    Some(code.to_string())
}

/// Copies a [`Frame`] into an SDL3 surface.
///
/// The surface's `pitch` may exceed `width * 4` (SDL3 pads rows for alignment),
/// so the frame is copied one row at a time. Blitting it as a single flat slice
/// would silently skew the image.
fn blit(frame: &Frame, surface: &mut Surface) {
    let row_bytes = frame.width() as usize * 4;
    let pitch = surface.pitch() as usize;
    debug_assert!(pitch >= row_bytes, "surface pitch narrower than frame row");

    surface.with_lock_mut(|dst| {
        for (y, row) in frame.rows().enumerate() {
            let start = y * pitch;
            dst[start..start + row_bytes].copy_from_slice(row);
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Must run on the main thread: SDL claims it on init.
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video
        .window("SHNJ — native SDL3", WIDTH, HEIGHT)
        .position_centered()
        .build()?;
    let mut canvas = window.into_canvas();
    let mut events = sdl.event_pump()?;

    // Scratch surface that shnj-core's pixels are staged into before being
    // uploaded as a texture.
    let mut surface = Surface::new(WIDTH, HEIGHT, PixelFormat::RGBA32)?;
    let mut frame = Frame::new(WIDTH, HEIGHT);
    let texture_creator = canvas.texture_creator();

    // The desktop window always has input focus while running, so the crosshair
    // stays visible — matching the browser once its canvas is focused.
    let mut scene = Scene {
        mouse: (WIDTH as i32 / 2, HEIGHT as i32 / 2),
        keys: BTreeSet::new(),
        focused: true,
    };

    'running: loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown { scancode: Some(Scancode::Escape), .. } => break 'running,
                Event::MouseMotion { x, y, .. } => {
                    scene.mouse = (x as i32, y as i32);
                }
                Event::KeyDown { scancode: Some(sc), repeat: false, .. } => {
                    if let Some(code) = web_code(sc) {
                        scene.keys.insert(code);
                    }
                }
                Event::KeyUp { scancode: Some(sc), .. } => {
                    if let Some(code) = web_code(sc) {
                        scene.keys.remove(&code);
                    }
                }
                _ => {}
            }
        }

        // Identical call to the one the browser makes.
        shnj_core::render(&scene, &mut frame);
        blit(&frame, &mut surface);

        let texture = texture_creator.create_texture_from_surface(&surface)?;
        canvas.clear();
        canvas.copy(&texture, None, None)?;
        canvas.present();
    }

    Ok(())
}
