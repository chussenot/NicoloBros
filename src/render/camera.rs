//! The side-scrolling camera, as pure maths: no macroquad types, so every
//! rule is unit-tested.
//!
//! - [`Camera`] decides where the view is, in world pixels: it follows a
//!   focus point (the player's feet) through a dead zone, eases toward it, and
//!   is clamped to the level.
//! - [`View`] maps world pixels to screen pixels for one frame: the camera's
//!   top-left, a zoom, and rounding to whole screen pixels so pixel art never
//!   shimmers.

/// The height of the view in world pixels, whatever the window size: 15
/// tiles, so a 720 px window draws each 2 px art pixel as 3 screen pixels.
pub const VIEW_HEIGHT: f32 = 480.0;

/// How the camera follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraConfig {
    /// Width of the dead zone around the view centre, in world pixels: the
    /// focus moves this freely before the camera does.
    pub dead_zone_w: f32,
    /// Height of the dead zone.
    pub dead_zone_h: f32,
    /// Aim this far above the feet, so the player sits a little below the
    /// centre and sees more of what is above.
    pub focus_lift: f32,
    /// How fast the view closes on where it wants to be, per second (the
    /// rate of an exponential approach: bigger is snappier).
    pub smoothing: f32,
    /// When where it wants to be is farther than this (a respawn), the
    /// camera cuts instead of panning.
    pub snap_distance: f32,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            dead_zone_w: 96.0,
            dead_zone_h: 120.0,
            focus_lift: 48.0,
            smoothing: 8.0,
            snap_distance: 640.0,
        }
    }
}

/// Where the camera is looking, in world pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    config: CameraConfig,
    /// Centre of the view now.
    x: f32,
    y: f32,
    /// Centre the camera is easing toward (moved by the dead zone).
    target_x: f32,
    target_y: f32,
    /// Size of the view in world pixels.
    view_w: f32,
    view_h: f32,
}

impl Camera {
    /// A camera with a `view_w` x `view_h` world-pixel view, centred on the
    /// origin until it is told to look somewhere.
    pub fn new(view_w: f32, view_h: f32, config: CameraConfig) -> Self {
        Self {
            config,
            x: 0.0,
            y: 0.0,
            target_x: 0.0,
            target_y: 0.0,
            view_w: view_w.max(1.0),
            view_h: view_h.max(1.0),
        }
    }

    /// The window changed size (the zoom keeps the height near
    /// [`VIEW_HEIGHT`], so mostly the width changes).
    pub fn set_view_size(&mut self, view_w: f32, view_h: f32) {
        self.view_w = view_w.max(1.0);
        self.view_h = view_h.max(1.0);
    }

    /// Jumps straight to `focus` (the feet), clamped to a level of
    /// `level_w` x `level_h` pixels. For a fresh run.
    pub fn snap_to(&mut self, focus_x: f32, focus_y: f32, level_w: f32, level_h: f32) {
        let (tx, ty) = self.clamp(focus_x, focus_y - self.config.focus_lift, level_w, level_h);
        self.target_x = tx;
        self.target_y = ty;
        self.x = tx;
        self.y = ty;
    }

    /// Follows `focus` (the feet) for `dt` seconds: the dead zone moves the
    /// target, the view eases toward the target, and both stay in the level.
    pub fn follow(&mut self, focus_x: f32, focus_y: f32, level_w: f32, level_h: f32, dt: f32) {
        let fx = focus_x;
        let fy = focus_y - self.config.focus_lift;
        let half_w = self.config.dead_zone_w * 0.5;
        let half_h = self.config.dead_zone_h * 0.5;
        self.target_x = push_into_zone(self.target_x, fx, half_w);
        self.target_y = push_into_zone(self.target_y, fy, half_h);
        let (tx, ty) = self.clamp(self.target_x, self.target_y, level_w, level_h);
        self.target_x = tx;
        self.target_y = ty;

        let far = (tx - self.x).hypot(ty - self.y) > self.config.snap_distance;
        if far {
            self.x = tx;
            self.y = ty;
        } else {
            let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
            let blend = 1.0 - (-self.config.smoothing * dt).exp();
            self.x += (tx - self.x) * blend;
            self.y += (ty - self.y) * blend;
        }
        let (cx, cy) = self.clamp(self.x, self.y, level_w, level_h);
        self.x = cx;
        self.y = cy;
    }

    /// Stays put (during the death sequence), still inside the level.
    pub fn hold(&mut self, level_w: f32, level_h: f32) {
        let (cx, cy) = self.clamp(self.x, self.y, level_w, level_h);
        self.x = cx;
        self.y = cy;
    }

    /// Centre of the view.
    pub fn center(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    /// Top-left corner of the view.
    pub fn top_left(&self) -> (f32, f32) {
        (self.x - self.view_w * 0.5, self.y - self.view_h * 0.5)
    }

    pub fn view_size(&self) -> (f32, f32) {
        (self.view_w, self.view_h)
    }

    /// A centre (`cx`, `cy`) moved so the view stays inside the level.
    /// Narrower than the view: centred. Shorter than the view: the bottom of
    /// the level is kept at the bottom of the screen, and the extra room is
    /// open sky above it (the map is open above).
    fn clamp(&self, cx: f32, cy: f32, level_w: f32, level_h: f32) -> (f32, f32) {
        let half_w = self.view_w * 0.5;
        let half_h = self.view_h * 0.5;
        let x = if level_w <= self.view_w {
            level_w * 0.5
        } else {
            cx.clamp(half_w, level_w - half_w)
        };
        let y = if level_h <= self.view_h {
            level_h - half_h
        } else {
            cy.clamp(half_h, level_h - half_h)
        };
        (x, y)
    }
}

/// Moves `center` the least it takes for `focus` to be within `half` of it.
fn push_into_zone(center: f32, focus: f32, half: f32) -> f32 {
    if focus > center + half {
        focus - half
    } else if focus < center - half {
        focus + half
    } else {
        center
    }
}

/// One frame's mapping from world pixels to screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// World position of the screen's top-left corner.
    pub left: f32,
    pub top: f32,
    /// Screen pixels per world pixel.
    pub zoom: f32,
    /// Screen size in pixels.
    pub screen_w: f32,
    pub screen_h: f32,
}

impl View {
    /// The zoom that shows [`VIEW_HEIGHT`] world pixels on a screen
    /// `screen_h` pixels tall.
    pub fn zoom_for(screen_h: f32) -> f32 {
        (screen_h / VIEW_HEIGHT).max(0.25)
    }

    /// The view of `camera` on a `screen_w` x `screen_h` screen, moved by
    /// `shake` world pixels.
    pub fn of(camera: &Camera, screen_w: f32, screen_h: f32, shake: (f32, f32)) -> Self {
        let (left, top) = camera.top_left();
        Self {
            left: left + shake.0,
            top: top + shake.1,
            zoom: Self::zoom_for(screen_h),
            screen_w,
            screen_h,
        }
    }

    /// Screen position of a world point, on whole screen pixels. Each
    /// coordinate is rounded from the same origin, so neighbouring things
    /// keep their exact spacing as the camera moves.
    pub fn to_screen(self, x: f32, y: f32) -> (f32, f32) {
        (
            (x * self.zoom).round() - (self.left * self.zoom).round(),
            (y * self.zoom).round() - (self.top * self.zoom).round(),
        )
    }

    /// A world length in screen pixels.
    pub fn scale(&self, length: f32) -> f32 {
        length * self.zoom
    }

    /// Size of the view in world pixels.
    pub fn world_size(&self) -> (f32, f32) {
        (self.screen_w / self.zoom, self.screen_h / self.zoom)
    }

    /// The tile columns and rows on screen, inclusive, for `tile`-pixel
    /// cells: `(first_col, last_col, first_row, last_row)`.
    pub fn visible_cells(&self, tile: f32) -> (i32, i32, i32, i32) {
        let (w, h) = self.world_size();
        (
            (self.left / tile).floor() as i32,
            ((self.left + w) / tile).floor() as i32,
            (self.top / tile).floor() as i32,
            ((self.top + h) / tile).floor() as i32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL_W: f32 = 6720.0;
    const LEVEL_H: f32 = 576.0;

    fn camera() -> Camera {
        Camera::new(853.0, 480.0, CameraConfig::default())
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn snap_centres_on_the_lifted_focus_inside_the_level() {
        let mut cam = camera();
        cam.snap_to(2000.0, 300.0, LEVEL_W, LEVEL_H);
        assert_eq!(cam.center(), (2000.0, 300.0 - 48.0));
    }

    #[test]
    fn clamps_to_the_left_right_and_bottom_edges() {
        let mut cam = camera();
        cam.snap_to(10.0, 560.0, LEVEL_W, LEVEL_H);
        let (left, top) = cam.top_left();
        assert!(approx(left, 0.0), "left edge: {left}");
        assert!(approx(top + 480.0, LEVEL_H), "bottom edge: {top}");

        cam.snap_to(LEVEL_W + 500.0, -900.0, LEVEL_W, LEVEL_H);
        let (left, top) = cam.top_left();
        assert!(approx(left + 853.0, LEVEL_W), "right edge: {left}");
        assert!(approx(top, 0.0), "top edge: {top}");
    }

    #[test]
    fn a_level_smaller_than_the_view_is_centred_and_bottom_aligned() {
        let mut cam = Camera::new(1280.0, 720.0, CameraConfig::default());
        cam.snap_to(100.0, 100.0, 640.0, 576.0);
        let (left, top) = cam.top_left();
        assert!(approx(left, -320.0), "centred: {left}");
        assert!(approx(top + 720.0, 576.0), "ground at the bottom: {top}");
    }

    #[test]
    fn small_moves_inside_the_dead_zone_do_not_move_the_camera() {
        let mut cam = camera();
        cam.snap_to(2000.0, 300.0, LEVEL_W, LEVEL_H);
        for step in 0..60 {
            let x = 2000.0 + 40.0 * (step as f32 * 0.3).sin();
            let y = 300.0 + 50.0 * (step as f32 * 0.2).sin();
            cam.follow(x, y, LEVEL_W, LEVEL_H, 1.0 / 60.0);
        }
        assert_eq!(cam.center(), (2000.0, 252.0));
    }

    #[test]
    fn leaving_the_dead_zone_drags_the_camera_and_it_eases_in() {
        let mut cam = camera();
        cam.snap_to(2000.0, 400.0, LEVEL_W, LEVEL_H);
        cam.follow(2200.0, 400.0, LEVEL_W, LEVEL_H, 1.0 / 60.0);
        let (x, _) = cam.center();
        assert!(x > 2000.0 && x < 2152.0, "eases, does not jump: {x}");
        for _ in 0..240 {
            cam.follow(2200.0, 400.0, LEVEL_W, LEVEL_H, 1.0 / 60.0);
        }
        let (x, _) = cam.center();
        // Settles with the focus on the dead zone's edge, not the centre.
        assert!(approx(x, 2200.0 - 48.0), "settled at {x}");
    }

    #[test]
    fn a_far_jump_cuts_instead_of_panning() {
        let mut cam = camera();
        cam.snap_to(5000.0, 400.0, LEVEL_W, LEVEL_H);
        cam.follow(1000.0, 400.0, LEVEL_W, LEVEL_H, 1.0 / 60.0);
        let (x, _) = cam.center();
        assert!(approx(x, 1048.0), "cut to the respawn: {x}");
    }

    #[test]
    fn follow_ignores_bad_time_steps() {
        let mut cam = camera();
        cam.snap_to(2000.0, 400.0, LEVEL_W, LEVEL_H);
        cam.follow(2300.0, 400.0, LEVEL_W, LEVEL_H, f32::NAN);
        cam.follow(2300.0, 400.0, LEVEL_W, LEVEL_H, -1.0);
        assert_eq!(cam.center().0, 2000.0);
    }

    #[test]
    fn hold_keeps_the_view_but_respects_bounds() {
        let mut cam = camera();
        cam.snap_to(3000.0, 400.0, LEVEL_W, LEVEL_H);
        let before = cam.center();
        cam.hold(LEVEL_W, LEVEL_H);
        assert_eq!(cam.center(), before);
        cam.hold(1000.0, LEVEL_H);
        assert!(approx(cam.top_left().0 + 853.0, 1000.0));
    }

    #[test]
    fn visible_cells_cover_the_view() {
        let mut cam = camera();
        cam.snap_to(10.0, 560.0, LEVEL_W, LEVEL_H);
        let view = View::of(&cam, 853.0 * 1.5, 720.0, (0.0, 0.0));
        let (c0, c1, r0, r1) = view.visible_cells(32.0);
        assert_eq!(c0, 0);
        assert_eq!(c1, (853.0f32 / 32.0).floor() as i32);
        assert_eq!(r0, 3, "top of the view is row 3 (96 px)");
        assert_eq!(r1, 18, "the bottom edge touches row 18");
    }

    #[test]
    fn view_maps_world_to_whole_screen_pixels() {
        let mut cam = camera();
        cam.snap_to(10.0, 560.0, LEVEL_W, LEVEL_H);
        let view = View::of(&cam, 1280.0, 720.0, (0.0, 0.0));
        assert_eq!(view.zoom, 1.5);
        assert_eq!(view.to_screen(0.0, 96.0), (0.0, 0.0));
        assert_eq!(view.to_screen(32.0, 576.0), (48.0, 720.0));
        let (x, y) = view.to_screen(10.3, 100.1);
        assert_eq!((x.fract(), y.fract()), (0.0, 0.0));
        assert_eq!(view.scale(32.0), 48.0);
    }

    #[test]
    fn view_world_size_undoes_the_zoom() {
        let mut cam = Camera::new(1280.0 / 1.5, 480.0, CameraConfig::default());
        cam.snap_to(3000.0, 500.0, LEVEL_W, LEVEL_H);
        let view = View::of(&cam, 1280.0, 720.0, (0.0, 0.0));
        assert_eq!(view.world_size(), (1280.0 / 1.5, 480.0));
    }

    #[test]
    fn shake_moves_the_view() {
        let mut cam = camera();
        cam.snap_to(2000.0, 400.0, LEVEL_W, LEVEL_H);
        let still = View::of(&cam, 1280.0, 720.0, (0.0, 0.0));
        let shaken = View::of(&cam, 1280.0, 720.0, (2.0, -2.0));
        assert_eq!(shaken.left - still.left, 2.0);
        assert_eq!(shaken.top - still.top, -2.0);
    }
}
