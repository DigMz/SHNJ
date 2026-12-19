//! Platform-agnostic rendering core for SHNJ.
//!
//! This crate knows nothing about SDL3, web-sys or Leptos. It turns a [`Scene`]
//! into raw RGBA8 pixels in a [`Frame`], and both frontends blit those pixels
//! their own way:
//!
//! * the browser copies them into a `<canvas>` via `put_image_data`
//! * the native binary copies them into an SDL3 surface
//!
//! Keeping [`render`] here is what makes the two frontends agree pixel-for-pixel.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

/// Default canvas dimensions, matching the `<canvas>` in `src/app.rs`.
pub const WIDTH: u32 = 480;
pub const HEIGHT: u32 = 480;

/// An RGBA color, byte order R, G, B, A.
///
/// This matches both `ImageData` in the browser and SDL3's `PixelFormat::RGBA32`,
/// so no channel swizzling is needed on either side.
pub type Rgba = [u8; 4];

const BACKGROUND: Rgba = [18, 18, 24, 255];
const GRID: Rgba = [32, 34, 44, 255];
const CROSSHAIR: Rgba = [0, 255, 128, 255];
const KEY_BAR: Rgba = [255, 196, 0, 255];

const GRID_STEP: u32 = 32;
const CROSSHAIR_ARM: i32 = 12;

/// Input state captured by a frontend, in canvas-local coordinates.
///
/// Mirrors the signals already maintained in `src/app.rs`: the mouse position
/// comes from `offset_x`/`offset_y`, and `keys` holds `KeyboardEvent::code`
/// values (`"KeyW"`, `"ArrowLeft"`, ...). The native frontend maps SDL3
/// scancodes to those same strings so both produce identical scenes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Scene {
    /// Cursor position in pixels, relative to the canvas origin.
    pub mouse: (i32, i32),
    /// Currently held keys, as `KeyboardEvent::code` strings.
    ///
    /// A `BTreeSet` keeps iteration order deterministic, so the key bars render
    /// in the same order in the browser and on the desktop.
    pub keys: BTreeSet<String>,
    /// Whether the render surface currently has focus. When false the crosshair
    /// is hidden, matching the existing `on:blur` handler's intent.
    pub focused: bool,
}

/// A CPU-side RGBA8 pixel buffer.
pub struct Frame {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Frame {
    /// Allocates a transparent frame.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width as usize * height as usize * 4],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// The tightly packed pixel buffer, `width * height * 4` bytes.
    ///
    /// There is no padding between rows here; a destination surface with a
    /// larger stride must be filled row by row (see [`Frame::rows`]).
    pub fn as_bytes(&self) -> &[u8] {
        &self.rgba
    }

    /// Iterates the frame one row at a time.
    ///
    /// Use this when copying into a target whose stride may exceed
    /// `width * 4` — SDL3 surfaces, for instance, report their own `pitch`.
    pub fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.rgba.chunks_exact(self.width as usize * 4)
    }

    /// Overwrites every pixel.
    pub fn fill(&mut self, color: Rgba) {
        for px in self.rgba.as_chunks_mut::<4>().0 {
            *px = color;
        }
    }

    /// Writes a single pixel, ignoring out-of-bounds coordinates.
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, color: Rgba) {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return;
        }
        let offset = (y as usize * self.width as usize + x as usize) * 4;
        self.rgba[offset..offset + 4].copy_from_slice(&color);
    }

    /// Fills an axis-aligned rectangle, clipped to the frame.
    pub fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Rgba) {
        for dy in 0..h as i32 {
            for dx in 0..w as i32 {
                self.put(x + dx, y + dy, color);
            }
        }
    }

    /// Draws a one-pixel rectangle outline.
    pub fn draw_rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: Rgba) {
        if w == 0 || h == 0 {
            return;
        }
        let (w, h) = (w as i32, h as i32);
        for dx in 0..w {
            self.put(x + dx, y, color);
            self.put(x + dx, y + h - 1, color);
        }
        for dy in 0..h {
            self.put(x, y + dy, color);
            self.put(x + w - 1, y + dy, color);
        }
    }
}

/// Draws `scene` into `frame`.
///
/// This is the single source of truth for what SHNJ looks like. Both frontends
/// call it and then blit the result; neither draws anything itself.
pub fn render(scene: &Scene, frame: &mut Frame) {
    frame.fill(BACKGROUND);

    // Reference grid, so cursor motion is readable against a static backdrop.
    let mut x = GRID_STEP;
    while x < frame.width() {
        for y in 0..frame.height() as i32 {
            frame.put(x as i32, y, GRID);
        }
        x += GRID_STEP;
    }
    let mut y = GRID_STEP;
    while y < frame.height() {
        for x in 0..frame.width() as i32 {
            frame.put(x, y as i32, GRID);
        }
        y += GRID_STEP;
    }

    // One bar per held key, in deterministic order.
    for (i, _key) in scene.keys.iter().enumerate() {
        let bar_y = 12 + i as i32 * 16;
        frame.fill_rect(12, bar_y, 64, 10, KEY_BAR);
    }

    // The crosshair tracks the cursor, but only while the surface has focus.
    if scene.focused {
        let (mx, my) = scene.mouse;
        for d in -CROSSHAIR_ARM..=CROSSHAIR_ARM {
            frame.put(mx + d, my, CROSSHAIR);
            frame.put(mx, my + d, CROSSHAIR);
        }
        frame.draw_rect(mx - 4, my - 4, 9, 9, CROSSHAIR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel_at(frame: &Frame, x: u32, y: u32) -> Rgba {
        let offset = (y as usize * frame.width() as usize + x as usize) * 4;
        frame.as_bytes()[offset..offset + 4].try_into().unwrap()
    }

    #[test]
    fn frame_is_tightly_packed() {
        let frame = Frame::new(WIDTH, HEIGHT);
        assert_eq!(
            frame.as_bytes().len(),
            WIDTH as usize * HEIGHT as usize * 4
        );
        assert_eq!(frame.rows().count(), HEIGHT as usize);
    }

    #[test]
    fn put_clips_instead_of_panicking() {
        let mut frame = Frame::new(8, 8);
        frame.put(-1, 0, CROSSHAIR);
        frame.put(0, -1, CROSSHAIR);
        frame.put(8, 0, CROSSHAIR);
        frame.put(0, 8, CROSSHAIR);
        assert!(frame.as_bytes().iter().all(|&b| b == 0));
    }

    #[test]
    fn crosshair_follows_mouse_when_focused() {
        let scene = Scene {
            mouse: (100, 80),
            focused: true,
            ..Default::default()
        };
        let mut frame = Frame::new(WIDTH, HEIGHT);
        render(&scene, &mut frame);
        assert_eq!(pixel_at(&frame, 100, 80), CROSSHAIR);
    }

    #[test]
    fn crosshair_hidden_when_unfocused() {
        let scene = Scene {
            mouse: (100, 80),
            focused: false,
            ..Default::default()
        };
        let mut frame = Frame::new(WIDTH, HEIGHT);
        render(&scene, &mut frame);
        assert_ne!(pixel_at(&frame, 100, 80), CROSSHAIR);
    }

    #[test]
    fn each_held_key_draws_a_bar() {
        let mut scene = Scene::default();
        scene.keys.insert("KeyW".into());
        scene.keys.insert("KeyA".into());
        let mut frame = Frame::new(WIDTH, HEIGHT);
        render(&scene, &mut frame);
        // Two bars at y=12 and y=28.
        assert_eq!(pixel_at(&frame, 20, 14), KEY_BAR);
        assert_eq!(pixel_at(&frame, 20, 30), KEY_BAR);
        // Nothing where a third bar would be.
        assert_ne!(pixel_at(&frame, 20, 46), KEY_BAR);
    }

    #[test]
    fn render_is_deterministic() {
        let scene = Scene {
            mouse: (42, 99),
            keys: ["KeyS".to_string(), "KeyD".to_string()].into_iter().collect(),
            focused: true,
        };
        let mut a = Frame::new(WIDTH, HEIGHT);
        let mut b = Frame::new(WIDTH, HEIGHT);
        render(&scene, &mut a);
        render(&scene, &mut b);
        assert_eq!(a.as_bytes(), b.as_bytes());
    }
}
