//! Physical debris: the pieces of beaten enemies, bits of collected coins and
//! the scarf of a hero who lost a life, tumbling through the level.
//!
//! This is the only user of the [Rapier](https://rapier.rs) physics engine.
//! It is decoration: it is fed by drained [`GameEvent`]s, it reads the level
//! and the world, and nothing in the simulation ever reads it back. [`Debris`]
//! is pure and tested; [`draw`] paints it.
//!
//! Rapier works in metres, here one per tile, with y down like the game.

use std::collections::VecDeque;

use nicolo_bros::game::{
    BossKind, Cell, Character, EnemyKind, EnemyState, GameEvent, Level, Player, PlayerAnim, Tile,
    World, TICK, TILE,
};
use rapier2d::prelude::*;

use super::art::ART_PX;
use super::camera::View;
use super::palette::faded;
use super::sprites::Sprites;
use super::timestep::FixedStep;

/// Never more pieces than this; the oldest give way.
pub const MAX_PIECES: usize = 96;
/// How long a piece fades for at the end of its life, in seconds.
const FADE_SECS: f32 = 0.6;
/// Downward acceleration, px/s².
const GRAVITY: f32 = 1300.0;
/// How near a shove must pass to move a piece, px.
const SHOVE_RADIUS: f32 = 52.0;
/// How much of a shove's speed a piece takes, and its hop, px/s.
const SHOVE_SHARE: f32 = 0.7;
const SHOVE_HOP: f32 = 170.0;
/// A landing faster than this shakes what lies around, px/s.
const HEAVY_LANDING: f32 = 600.0;
/// Thickness of a one-way plank's collider, px.
const PLANK: f32 = 10.0;
/// Links in a dropped scarf.
const SCARF_LINKS: usize = 5;

/// What a piece is a piece of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Shell,
    Head,
    Leg,
    Blob,
    Spring,
    Coin,
    Wing,
    Spike,
    Crown,
    /// A link of the scarf, in its owner's colours.
    Scarf(Character),
}

impl Kind {
    /// Width and height in world pixels: the size of its picture.
    fn size(self) -> (f32, f32) {
        let (w, h) = match self {
            Kind::Shell => (10.0, 6.0),
            Kind::Head => (5.0, 5.0),
            Kind::Leg => (2.0, 4.0),
            Kind::Blob => (6.0, 5.0),
            Kind::Spring => (6.0, 5.0),
            Kind::Coin => (2.0, 2.0),
            Kind::Wing => (7.0, 5.0),
            Kind::Spike => (3.0, 6.0),
            Kind::Crown => (8.0, 5.0),
            Kind::Scarf(_) => (5.0, 3.0),
        };
        (w * ART_PX, h * ART_PX)
    }

    /// Bounciness: 0 lands dead, 1 never stops.
    fn bounce(self) -> f32 {
        match self {
            Kind::Blob => 0.75,
            Kind::Spring => 0.65,
            Kind::Coin => 0.55,
            Kind::Crown => 0.6,
            Kind::Shell | Kind::Head | Kind::Leg | Kind::Wing | Kind::Spike => 0.35,
            Kind::Scarf(_) => 0.0,
        }
    }

    /// Seconds before it is gone.
    fn life(self) -> f32 {
        match self {
            Kind::Coin => 1.6,
            Kind::Scarf(_) | Kind::Crown => 5.0,
            _ => 3.5,
        }
    }
}

/// Where one piece is, for drawing. Centre in world pixels, angle in radians
/// (clockwise, as y is down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub alpha: f32,
}

/// A part of an enemy facing right: what, its offset from the centre (px) and
/// its velocity (px/s).
type Part = (Kind, (f32, f32), (f32, f32));

struct Body {
    kind: Kind,
    handle: RigidBodyHandle,
    age: f32,
}

/// Every piece in the level, and the level as Rapier sees it.
pub struct Debris {
    physics: PhysicsWorld,
    clock: FixedStep,
    /// Oldest first.
    bodies: VecDeque<Body>,
    /// Cracked blocks and gates: solid only while they are whole, or closed.
    blocks: Vec<(Cell, ColliderHandle)>,
    /// Pieces below this (px) are gone.
    floor: f32,
    /// Counts pieces thrown, to vary them without randomness.
    thrown: u32,
}

impl Debris {
    pub fn new() -> Self {
        let mut physics = PhysicsWorld::new();
        physics.gravity = metres(0.0, GRAVITY);
        physics.integration_parameters.dt = TICK;
        Self {
            physics,
            clock: FixedStep::new(TICK),
            bodies: VecDeque::new(),
            blocks: Vec::new(),
            floor: 0.0,
            thrown: 0,
        }
    }

    /// Forgets every piece and takes `level` as the ground (a new run).
    pub fn reset(&mut self, level: &Level) {
        *self = Self::new();
        self.floor = level.height_px() + 2.0 * TILE;
        // One box per horizontal run of like tiles: few colliders, and no
        // seams for a sliding piece to trip on.
        for ty in 0..level.height() {
            let mut tx = 0;
            while tx < level.width() {
                let Some(thickness) = thickness(level.tile(tx, ty)) else {
                    tx += 1;
                    continue;
                };
                let start = tx;
                // What may have to go is a box of its own.
                let movable = |tx| matches!(level.tile(tx, ty), Tile::Cracked | Tile::Gate);
                tx += 1;
                while tx < level.width()
                    && !movable(start)
                    && !movable(tx)
                    && self::thickness(level.tile(tx, ty)) == Some(thickness)
                {
                    tx += 1;
                }
                let width = (tx - start) as f32 * TILE;
                let (x, y) = (start as f32 * TILE, ty as f32 * TILE);
                let collider = self.physics.insert_collider(
                    cuboid(width, thickness)
                        .translation(metres(x + width * 0.5, y + thickness * 0.5))
                        .friction(0.8),
                    None,
                );
                if movable(start) {
                    self.blocks.push((Cell::new(start, ty), collider));
                }
            }
        }
    }

    /// Breaks things up for one frame's events. `world` is the world after
    /// the frame's steps.
    pub fn on_events(&mut self, events: &[GameEvent], world: &World) {
        let mut hero = world.player();
        for event in events {
            match *event {
                GameEvent::SecondPlayer(acts) => {
                    hero = world.partner().filter(|_| acts).unwrap_or(world.player());
                }
                GameEvent::EnemyStomped { x, y } => self.break_enemy(world, x, y, 0.0),
                GameEvent::BossHit { x, y } => {
                    self.blast(x, y, 160.0, 420.0);
                    self.chip_boss(world, x, y, 1);
                }
                GameEvent::BossDefeated { x, y } => {
                    self.blast(x, y, 400.0, 620.0);
                    self.chip_boss(world, x, y, 3);
                }
                GameEvent::Landed { speed } if speed > HEAVY_LANDING => {
                    let feet = hero.feet();
                    self.blast(feet.x, feet.y, 84.0, 300.0);
                }
                GameEvent::CatStruck { x, y } => {
                    // Knocked away from Lola, the way the cat was flying.
                    let lola = [Some(world.player()), world.partner()]
                        .into_iter()
                        .flatten()
                        .find(|hero| hero.character() == Character::Lola)
                        .unwrap_or(world.player());
                    let away = (x - lola.center().x).signum();
                    self.break_enemy(world, x, y, away * 140.0);
                }
                GameEvent::CoinCollected { x, y } => {
                    for i in 0..3 {
                        let vx = (i as f32 - 1.0) * 90.0;
                        self.throw(Kind::Coin, x + vx * 0.05, y, vx, -220.0);
                    }
                }
                GameEvent::BlockBroken { x, y } => self.blast(x, y, 84.0, 300.0),
                GameEvent::PlayerDied => {
                    for hero in world.played() {
                        self.drop_scarf(world, hero);
                    }
                }
                _ => {}
            }
        }
    }

    /// Follows the world, every frame: blocks that broke or came back, and the push
    /// of Lola's dash and the cat's pounce while they last.
    pub fn stir(&mut self, world: &World) {
        for (cell, collider) in &self.blocks {
            let whole = world.level().is_solid(cell.x, cell.y);
            self.physics.colliders[*collider].set_enabled(whole);
        }
        let dashes = |hero: &&Player| hero.anim() == PlayerAnim::Dash;
        for hero in world.played().filter(dashes) {
            self.shove(hero.center().x, hero.center().y, hero.velocity().x);
        }
        if let Some(cat) = world.familiar().filter(|cat| cat.is_pouncing()) {
            let c = cat.center();
            let speed = nicolo_bros::game::familiar::CAT_SPEED;
            self.shove(c.x, c.y, cat.facing().sign() * speed);
        }
    }

    /// Something passes (`x`, `y`) at `vx` px/s: pieces near it that are not
    /// already going that way are thrown along, with a hop.
    pub fn shove(&mut self, x: f32, y: f32, vx: f32) {
        let target = vx * SHOVE_SHARE;
        for body in &self.bodies {
            let rb = &mut self.physics.bodies[body.handle];
            let at = rb.translation() * TILE;
            let (dx, dy) = (at.x - x, at.y - y);
            let near = dx * dx + dy * dy < SHOVE_RADIUS * SHOVE_RADIUS;
            let slower = rb.linvel().x * TILE * vx.signum() < target.abs() * 0.5;
            if near && slower {
                rb.set_linvel(metres(target, -SHOVE_HOP), true);
                rb.set_angvel(vx.signum() * 12.0, true);
            }
        }
    }

    /// A shock at (`x`, `y`): pieces within `reach` px are thrown away from it
    /// and up, at up to `speed` px/s, less the further they are.
    pub fn blast(&mut self, x: f32, y: f32, reach: f32, speed: f32) {
        for body in &self.bodies {
            let rb = &mut self.physics.bodies[body.handle];
            let at = rb.translation() * TILE;
            let (dx, dy) = (at.x - x, at.y - y);
            let far = dx.hypot(dy);
            if far < reach {
                let push = speed * (1.0 - far / reach);
                let side = dx / far.max(1.0);
                let was = rb.linvel() * TILE;
                rb.set_linvel(metres(was.x + side * push, was.y - push), true);
                rb.set_angvel(side * 14.0, true);
            }
        }
    }

    /// Advances by `dt` seconds and drops what is spent or out of the level.
    pub fn update(&mut self, dt: f32) {
        let steps = self.clock.advance(dt);
        if self.bodies.is_empty() {
            return;
        }
        for _ in 0..steps {
            self.physics.step();
        }
        let aged = steps as f32 * TICK;
        let (physics, floor) = (&mut self.physics, self.floor);
        self.bodies.retain_mut(|body| {
            body.age += aged;
            let y = physics.bodies[body.handle].translation().y * TILE;
            // A NaN position counts as gone too.
            let keep = body.age < body.kind.life() && y < floor;
            if !keep {
                physics.remove_body(body.handle);
            }
            keep
        });
    }

    /// Every piece, oldest first.
    pub fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        self.bodies.iter().map(|body| {
            let rb = &self.physics.bodies[body.handle];
            let at = rb.translation() * TILE;
            Piece {
                kind: body.kind,
                x: at.x,
                y: at.y,
                angle: rb.rotation().angle(),
                alpha: ((body.kind.life() - body.age) / FADE_SECS).clamp(0.0, 1.0),
            }
        })
    }

    /// The enemy just flattened with its top-centre at (`x`, `y`) comes apart.
    fn break_enemy(&mut self, world: &World, x: f32, y: f32, push: f32) {
        let enemy = world.enemies().iter().find(|e| {
            let b = e.aabb();
            matches!(e.state(), EnemyState::Squashed { .. })
                && (b.center_x() - x).abs() < 1.0
                && (b.top() - y).abs() < 1.0
        });
        let Some(enemy) = enemy else {
            return;
        };
        let y = enemy.aabb().center_y();
        let ahead = enemy.facing().sign();
        let parts: &[Part] = match enemy.kind() {
            EnemyKind::Walker => &[
                (Kind::Shell, (-2.0, -3.0), (-50.0, -330.0)),
                (Kind::Head, (9.0, 0.0), (170.0, -250.0)),
                (Kind::Leg, (-9.0, 7.0), (-190.0, -160.0)),
                (Kind::Leg, (-3.0, 7.0), (-90.0, -210.0)),
                (Kind::Leg, (3.0, 7.0), (80.0, -200.0)),
                (Kind::Leg, (9.0, 7.0), (210.0, -140.0)),
            ],
            EnemyKind::Hopper => &[
                (Kind::Spring, (0.0, 6.0), (30.0, -430.0)),
                (Kind::Blob, (-7.0, -5.0), (-170.0, -290.0)),
                (Kind::Blob, (7.0, -5.0), (170.0, -310.0)),
                (Kind::Blob, (-4.0, 3.0), (-80.0, -370.0)),
                (Kind::Blob, (5.0, 2.0), (90.0, -220.0)),
            ],
            EnemyKind::Bat => &[
                (Kind::Head, (0.0, 0.0), (20.0, -120.0)),
                (Kind::Wing, (-9.0, -2.0), (-150.0, -260.0)),
                (Kind::Wing, (9.0, -2.0), (150.0, -290.0)),
            ],
            // Only the cat gets one.
            EnemyKind::Hedgehog => &[
                (Kind::Blob, (2.0, 2.0), (60.0, -200.0)),
                (Kind::Spike, (-9.0, -4.0), (-190.0, -240.0)),
                (Kind::Spike, (-4.0, -6.0), (-90.0, -350.0)),
                (Kind::Spike, (1.0, -6.0), (20.0, -400.0)),
                (Kind::Spike, (6.0, -4.0), (130.0, -310.0)),
            ],
        };
        for &(kind, (dx, dy), (vx, vy)) in parts {
            self.throw(kind, x + dx * ahead, y + dy, vx * ahead + push, vy);
        }
    }

    /// Pieces fly off the boss at (`x`, `y`): `rounds` handfuls, and the crown
    /// with the last hit.
    fn chip_boss(&mut self, world: &World, x: f32, y: f32, rounds: usize) {
        let Some(boss) = world.boss() else {
            return;
        };
        let kinds = match boss.kind() {
            BossKind::Beetle => [Kind::Shell, Kind::Leg],
            BossKind::Bat => [Kind::Wing, Kind::Blob],
            BossKind::Hedgehog => [Kind::Spike, Kind::Spike],
        };
        for round in 0..rounds {
            for i in 0..6 {
                let side = i as f32 - 2.5;
                let lift = 260.0 + 70.0 * round as f32 + 40.0 * (i % 3) as f32;
                let vx = side * (70.0 + 25.0 * round as f32);
                self.throw(kinds[i % 2], x + side * 8.0, y - 6.0, vx, -lift);
            }
        }
        if boss.is_defeated() {
            self.throw(Kind::Crown, x, y - 20.0, 60.0, -520.0);
        }
    }

    /// The scarf comes off: links hinged end to end, so it falls like cloth.
    fn drop_scarf(&mut self, world: &World, player: &Player) {
        let c = player.center();
        // From a pit it is flung back up into view.
        let bottom = world.level().height_px();
        let (y, vy) = if c.y > bottom - TILE {
            (bottom - 8.0, -640.0)
        } else {
            (c.y, -330.0)
        };
        let back = -player.facing().sign();
        let kind = Kind::Scarf(player.character());
        let (w, _) = kind.size();
        let pitch = w - 2.0;
        let mut previous = None;
        for i in 0..SCARF_LINKS {
            let along = (i as f32 - (SCARF_LINKS - 1) as f32 * 0.5) * pitch;
            // The tail whips up harder than the head.
            let whip = i as f32 * 25.0;
            let link = self.throw(kind, c.x + along * back, y, back * 60.0, vy - whip);
            self.physics.bodies[link].set_angvel(0.0, true);
            if let Some(previous) = previous {
                let joint = RevoluteJointBuilder::new()
                    .local_anchor1(metres(pitch * 0.5 * back, 0.0))
                    .local_anchor2(metres(-pitch * 0.5 * back, 0.0))
                    .contacts_enabled(false);
                self.physics
                    .impulse_joints
                    .insert(previous, link, joint, true);
            }
            previous = Some(link);
        }
    }

    /// Adds one piece at (`x`, `y`) moving at (`vx`, `vy`) px/s, spinning.
    fn throw(&mut self, kind: Kind, x: f32, y: f32, vx: f32, vy: f32) -> RigidBodyHandle {
        if self.bodies.len() >= MAX_PIECES {
            if let Some(oldest) = self.bodies.pop_front() {
                self.physics.remove_body(oldest.handle);
            }
        }
        // A fixed cycle of small differences: no two neighbours tumble alike,
        // and a run always looks the same.
        self.thrown = self.thrown.wrapping_add(1);
        let vary = (self.thrown * 5 % 7) as f32 / 6.0 - 0.5;
        let (w, h) = kind.size();
        let body = RigidBodyBuilder::dynamic()
            .translation(metres(x, y))
            .linvel(metres(vx * (1.0 + 0.3 * vary), vy * (1.0 - 0.2 * vary)))
            .angvel(vx.signum() * 9.0 + 10.0 * vary)
            .angular_damping(0.8)
            // Small and fast: without this a piece can skip through a plank.
            .ccd_enabled(true);
        let collider = cuboid(w, h)
            .restitution(kind.bounce())
            .restitution_combine_rule(CoefficientCombineRule::Max)
            .friction(0.7);
        let (handle, _) = self.physics.insert(body, collider);
        self.bodies.push_back(Body {
            kind,
            handle,
            age: 0.0,
        });
        handle
    }
}

/// How thick the solid top of `tile` is in px; `None` if pieces pass.
fn thickness(tile: Tile) -> Option<f32> {
    match tile {
        Tile::Ground
        | Tile::Brick
        | Tile::Ice
        | Tile::Spring
        | Tile::Cracked
        | Tile::Gate
        | Tile::Bet => Some(TILE),
        Tile::OneWay => Some(PLANK),
        Tile::Air | Tile::Spikes | Tile::Hidden | Tile::Plate | Tile::GateOpen => None,
    }
}

/// World pixels to Rapier's metres.
fn metres(x: f32, y: f32) -> Vector {
    Vector::new(x, y) / TILE
}

/// A `w` x `h` px box.
fn cuboid(w: f32, h: f32) -> ColliderBuilder {
    ColliderBuilder::cuboid(w * 0.5 / TILE, h * 0.5 / TILE)
}

/// Paints every piece.
pub fn draw(debris: &Debris, view: &View, sprites: &Sprites) {
    for piece in debris.pieces() {
        let bits = &sprites.bits;
        let sprite = match piece.kind {
            Kind::Shell => &bits.shell,
            Kind::Head => &bits.head,
            Kind::Leg => &bits.leg,
            Kind::Blob => &bits.blob,
            Kind::Spring => &bits.spring,
            Kind::Coin => &bits.coin,
            Kind::Wing => &bits.wing,
            Kind::Spike => &bits.spike,
            Kind::Crown => &bits.crown,
            Kind::Scarf(Character::Nico) => &bits.scarf_nico,
            Kind::Scarf(Character::Lola) => &bits.scarf_lola,
        };
        let colour = faded([255, 255, 255, 255], piece.alpha);
        sprite.draw_turned(view, piece.x, piece.y, piece.angle, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::art;
    use nicolo_bros::game::{Game, Input};

    const DT: f32 = 1.0 / 60.0;

    const MAP: &str = "\
..............................
..............................
..............................
....P.....w.....h.............
########....##################";

    fn level(map: &str) -> Level {
        Level::parse(map).unwrap()
    }

    fn on(map: &str) -> Debris {
        let mut debris = Debris::new();
        debris.reset(&level(map));
        debris
    }

    fn run(debris: &mut Debris, secs: f32) {
        for _ in 0..(secs / DT) as usize {
            debris.update(DT);
        }
    }

    fn kinds(debris: &Debris) -> Vec<Kind> {
        debris.pieces().map(|p| p.kind).collect()
    }

    /// Plays Lola on `map` and calls her cat; feeds the debris until the
    /// cat's strike.
    fn struck(map: &str) -> (Game, Debris) {
        let mut game = Game::with_level(level(map));
        game.set_character(Character::Lola);
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        let mut debris = on(map);
        for _ in 0..600 {
            game.step(&Input {
                familiar_pressed: true,
                ..Input::default()
            });
            let events = game.drain_events();
            debris.on_events(&events, game.world().unwrap());
            if debris.pieces().count() > 0 {
                return (game, debris);
            }
        }
        panic!("the cat never struck");
    }

    const BEETLE: &str = "\
....................
....................
....P....w..........
####################";

    const JELLY: &str = "\
....................
....................
....P....h..........
####################";

    #[test]
    fn pieces_come_to_rest_on_the_ground() {
        let mut debris = on(MAP);
        for (i, kind) in [Kind::Shell, Kind::Blob, Kind::Leg].into_iter().enumerate() {
            debris.throw(kind, 60.0 + 40.0 * i as f32, 60.0, 20.0, -100.0);
        }
        let top = 4.0 * TILE;
        for _ in 0..170 {
            debris.update(DT);
            for p in debris.pieces() {
                assert!(p.y < top, "{:?} sank to {}", p.kind, p.y);
            }
        }
        assert_eq!(debris.pieces().count(), 3);
        assert!(debris.pieces().all(|p| p.y > top - 20.0), "all came down");
    }

    #[test]
    fn a_fast_piece_does_not_skip_through_a_plank() {
        let mut debris = on("\
..........
..........
..........
..........
..........
.====.....
P.........
##########");
        debris.throw(Kind::Coin, 80.0, 10.0, 0.0, 900.0);
        run(&mut debris, 1.0);
        let coin = debris.pieces().next().unwrap();
        assert!(coin.y < 5.0 * TILE, "on the plank, not at {}", coin.y);
    }

    #[test]
    fn pieces_over_a_pit_fall_out_and_are_gone() {
        let mut debris = on(MAP);
        debris.throw(Kind::Shell, 10.0 * TILE, 100.0, 0.0, 0.0);
        run(&mut debris, 1.5);
        assert_eq!(debris.pieces().count(), 0);
        assert_eq!(debris.physics.bodies.len(), 0, "and Rapier forgot it");
    }

    #[test]
    fn every_piece_fades_out_in_time() {
        let mut debris = on(MAP);
        debris.throw(Kind::Shell, 60.0, 100.0, 0.0, 0.0);
        assert_eq!(debris.pieces().next().unwrap().alpha, 1.0);
        run(&mut debris, Kind::Shell.life() - 0.3);
        let alpha = debris.pieces().next().unwrap().alpha;
        assert!(alpha > 0.0 && alpha < 1.0, "fading: {alpha}");
        run(&mut debris, 0.5);
        assert_eq!(debris.pieces().count(), 0);
    }

    #[test]
    fn the_piece_count_is_capped_and_the_oldest_give_way() {
        let mut debris = on(MAP);
        debris.throw(Kind::Shell, 60.0, 100.0, 0.0, 0.0);
        for i in 0..MAX_PIECES {
            debris.throw(Kind::Coin, 40.0 + i as f32, 60.0, 0.0, 0.0);
        }
        assert_eq!(debris.pieces().count(), MAX_PIECES);
        assert_eq!(debris.physics.bodies.len(), MAX_PIECES);
        assert!(!kinds(&debris).contains(&Kind::Shell));
    }

    #[test]
    fn each_enemy_breaks_into_its_own_parts() {
        let (_, debris) = struck(BEETLE);
        assert_eq!(
            kinds(&debris),
            [
                Kind::Shell,
                Kind::Head,
                Kind::Leg,
                Kind::Leg,
                Kind::Leg,
                Kind::Leg
            ]
        );
        let (_, debris) = struck(JELLY);
        assert_eq!(
            kinds(&debris),
            [Kind::Spring, Kind::Blob, Kind::Blob, Kind::Blob, Kind::Blob]
        );
    }

    #[test]
    fn a_shove_moves_near_pieces_only() {
        let mut debris = on(MAP);
        debris.throw(Kind::Shell, 60.0, 115.0, 0.0, 0.0);
        debris.throw(Kind::Shell, 200.0, 115.0, 0.0, 0.0);
        run(&mut debris, 0.5);
        let before: Vec<f32> = debris.pieces().map(|p| p.x).collect();
        debris.shove(70.0, 110.0, 480.0);
        run(&mut debris, 0.2);
        let after: Vec<f32> = debris.pieces().map(|p| p.x).collect();
        assert!(after[0] > before[0] + 30.0, "{before:?} {after:?}");
        assert!((after[1] - before[1]).abs() < 1.0);
    }

    /// Nico walks into the pit of `MAP`.
    fn fallen() -> Game {
        let mut game = Game::with_level(level(MAP));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        for _ in 0..2000 {
            game.step(&Input {
                right: true,
                ..Input::default()
            });
            if game.world().unwrap().player().is_dead() {
                return game;
            }
        }
        panic!("Nico never fell");
    }

    #[test]
    fn a_lost_life_drops_the_scarf_in_one_piece_and_in_view() {
        let game = fallen();
        let mut debris = on(MAP);
        debris.on_events(&[GameEvent::PlayerDied], game.world().unwrap());
        assert_eq!(kinds(&debris), [Kind::Scarf(Character::Nico); SCARF_LINKS]);
        let mut highest = f32::MAX;
        for _ in 0..40 {
            debris.update(DT);
            let at: Vec<(f32, f32)> = debris.pieces().map(|p| (p.x, p.y)).collect();
            for pair in at.windows(2) {
                let d = ((pair[0].0 - pair[1].0).powi(2) + (pair[0].1 - pair[1].1).powi(2)).sqrt();
                assert!(d < 14.0, "the links hold: {d}");
            }
            highest = at.iter().fold(highest, |m, p| m.min(p.1));
        }
        assert!(highest < 4.0 * TILE, "flung out of the pit: {highest}");
    }

    #[test]
    fn the_same_events_give_the_same_debris() {
        let run_once = || {
            let (_, mut debris) = struck(JELLY);
            run(&mut debris, 1.0);
            debris.pieces().collect::<Vec<_>>()
        };
        assert_eq!(run_once(), run_once());
    }

    #[test]
    fn a_new_run_starts_clean() {
        let mut debris = on(MAP);
        debris.throw(Kind::Shell, 60.0, 100.0, 0.0, 0.0);
        debris.reset(&level(MAP));
        assert_eq!(debris.pieces().count(), 0);
    }

    #[test]
    fn colliders_are_the_size_of_the_pictures() {
        for (kind, art) in [
            (Kind::Shell, art::BIT_SHELL),
            (Kind::Head, art::BIT_HEAD),
            (Kind::Leg, art::BIT_LEG),
            (Kind::Blob, art::BIT_BLOB),
            (Kind::Spring, art::BIT_SPRING),
            (Kind::Coin, art::BIT_COIN),
            (Kind::Scarf(Character::Lola), art::BIT_SCARF),
        ] {
            let size = (
                art[0].chars().count() as f32 * ART_PX,
                art.len() as f32 * ART_PX,
            );
            assert_eq!(kind.size(), size, "{kind:?}");
        }
    }

    #[test]
    fn a_second_players_heavy_landing_shakes_what_is_near_them_only() {
        use nicolo_bros::game::{Pad, Party};
        let mut game = Game::with_level(level(MAP));
        game.set_party(Party::two_players(Character::Nico));
        game.step(&Input {
            start_pressed: true,
            ..Input::default()
        });
        let apart = |game: &Game| {
            let world = game.world().unwrap();
            world.partner().unwrap().feet().x - world.player().feet().x
        };
        while apart(&game) < 105.0 {
            game.step(&Input {
                second: Pad {
                    right: true,
                    ..Pad::NONE
                },
                ..Input::default()
            });
        }
        let world = game.world().unwrap();
        let pieces = |second: bool| {
            let mut debris = on(MAP);
            // A scarf falls where the first player is.
            debris.on_events(&[GameEvent::PlayerDied], world);
            run(&mut debris, 0.1);
            let landed = GameEvent::Landed { speed: 1e4 };
            debris.on_events(&[GameEvent::SecondPlayer(second), landed], world);
            run(&mut debris, 0.1);
            debris.pieces().map(|p| (p.x, p.y)).collect::<Vec<_>>()
        };
        assert!(!pieces(true).is_empty());
        assert_ne!(pieces(true), pieces(false));
    }

    #[test]
    fn a_second_players_dash_pushes_what_lies_about() {
        use nicolo_bros::game::{Pad, Party};
        let end = |stirred: bool| {
            let mut game = Game::with_level(level(MAP));
            game.set_party(Party::two_players(Character::Nico));
            game.step(&Input {
                start_pressed: true,
                ..Input::default()
            });
            let mut debris = on(MAP);
            // Both lose their scarf, where both stand.
            debris.on_events(&[GameEvent::PlayerDied], game.world().unwrap());
            assert_eq!(debris.pieces().count(), 2 * SCARF_LINKS);
            run(&mut debris, 0.5);
            for _ in 0..10 {
                game.step(&Input {
                    second: Pad {
                        right: true,
                        dash_pressed: true,
                        ..Pad::NONE
                    },
                    ..Input::default()
                });
                if stirred {
                    debris.stir(game.world().unwrap());
                }
            }
            run(&mut debris, 0.1);
            debris.pieces().map(|p| p.x).sum::<f32>()
        };
        assert!(end(true) > end(false) + 8.0);
    }
}
