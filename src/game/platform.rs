//! Moving platforms: a run of `-` glides along its row, a run of `|` up and down.
//!
//! Where one is depends only on a clock in ticks, so it costs the world no state:
//! the level knows the path, the world keeps the clock. Carrying the hero is
//! [`super::player::Player::update`]'s work.

use super::level::{Cell, TILE};
use super::physics::{Aabb, Vec2};

/// Pixels a platform moves in one tick (120 px/s, over half a walk). Whole, so
/// every position is exact.
pub const PLATFORM_STEP: u32 = 1;
/// How far a platform goes each way from where it is drawn, at most, in tiles.
pub const PLATFORM_REACH: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// A platform and its path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Platform {
    /// Its leftmost cell, as drawn in the map.
    pub(crate) cell: Cell,
    /// In tiles.
    pub(crate) width: i32,
    pub(crate) axis: Axis,
    /// Tiles it goes before its own place (left, or up), and after it.
    pub(crate) before: i32,
    pub(crate) after: i32,
}

impl Platform {
    /// In tiles.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Top-left corner `clock` ticks after the start, in pixels. It sets off
    /// right or down, turns at the end of its path, and so on.
    pub fn position(&self, clock: u32) -> Vec2 {
        let px = |tiles: i32| tiles.unsigned_abs() * TILE as u32;
        let (before, after) = (px(self.before), px(self.after));
        let length = before + after;
        let along = if length == 0 {
            0.0
        } else {
            let phase = (before + clock % (2 * length) * PLATFORM_STEP) % (2 * length);
            phase.min(2 * length - phase) as f32 - before as f32
        };
        let (x, y) = (self.cell.x as f32 * TILE, self.cell.y as f32 * TILE);
        match self.axis {
            Axis::Horizontal => Vec2::new(x + along, y),
            Axis::Vertical => Vec2::new(x, y + along),
        }
    }

    /// How far it moves between `clock` and the next tick, in pixels.
    pub(crate) fn motion(&self, clock: u32) -> Vec2 {
        let (from, to) = (self.position(clock), self.position(clock + 1));
        Vec2::new(to.x - from.x, to.y - from.y)
    }

    /// `body` is over or under it, `clock` ticks after the start.
    pub(crate) fn spans(&self, clock: u32, body: &Aabb) -> bool {
        let left = self.position(clock).x;
        body.left() < left + self.width as f32 * TILE && left < body.right()
    }
}
