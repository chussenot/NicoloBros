//! Everything in the level that is not a tile: the goal, checkpoints, coins,
//! enemies and the hero. Reads the world; changes nothing.

use macroquad::prelude::{draw_rectangle, Color, WHITE};
use nicolo_bros::game::boss::DEFEAT_TICKS;
use nicolo_bros::game::habits::Hop;
use nicolo_bros::game::temper::Temper;
use nicolo_bros::game::world::{CHECKPOINT_H, GOAL_H};
use nicolo_bros::game::{
    Boss, BossKind, BossState, Enemy, EnemyKind, EnemyState, Facing, Familiar, FamiliarAnim, Goal,
    Player, PlayerAnim, World,
};

use super::art::ART_PX;
use super::camera::View;
use super::feel::Feel;
use super::palette::{faded, to_color, Rgba};
use super::particles::Feedback;
use super::sprites::{HeroSprites, Sprite, Sprites};
use super::stage::Stage;

const POLE_DARK: Rgba = [26, 28, 44, 255];
const POLE_LIGHT: Rgba = [214, 220, 232, 255];
/// Tints the banner of a secret exit.
const SECRET: Rgba = [255, 120, 220, 255];
const KNOB: Rgba = [255, 214, 64, 255];

/// How much of an enemy's squash shows it flat (0 to 1).
const SQUASH_SHOWN: f32 = 0.2;

/// Which frame of an `n`-frame loop to show at `tick`, `ticks_per_frame`
/// steps a frame, offset by `phase`.
pub fn cycle(tick: u64, ticks_per_frame: u64, n: usize, phase: u64) -> usize {
    if n == 0 {
        return 0;
    }
    (((tick + phase) / ticks_per_frame.max(1)) % n as u64) as usize
}

/// Draws the level's objects, back to front.
/// `feel` bends the hero and trails him; `pulse` is 1 on the music's beat.
pub fn draw(
    world: &World,
    view: &View,
    sprites: &Sprites,
    feedback: &Feedback,
    feel: &Feel,
    stage: &Stage,
    pulse: f32,
) {
    let tick = world.tick();
    draw_goals(world, view, sprites, tick);
    draw_checkpoints(world, view, sprites, feedback, tick);
    draw_coins(world, view, sprites, tick, pulse);
    for enemy in world.enemies() {
        draw_enemy(enemy, view, sprites, tick);
        draw_temper(enemy, view);
    }
    if let Some(boss) = world.boss() {
        draw_boss(boss, view, sprites, tick);
    }
    if let Some(cat) = world.familiar().filter(|cat| !cat.is_gone()) {
        draw_cat(cat, view, sprites, tick);
    }
    if let Some(partner) = world.partner() {
        draw_player(partner, view, sprites, tick, (1.0, 1.0));
        if world.partner_waits() {
            draw_waiting(partner, view, tick);
        }
    }
    stage.in_shapes(|| draw_ghosts(view, sprites, feel));
    draw_player(world.player(), view, sprites, tick, feel.hero_scale());
}

/// The images the hero leaves behind: rose after a dash, all colours on a
/// streak.
fn draw_ghosts(view: &View, sprites: &Sprites, feel: &Feel) {
    const STREAK: [Rgba; 4] = [
        [255, 214, 64, 255],
        [255, 140, 90, 255],
        [255, 120, 220, 255],
        [110, 200, 255, 255],
    ];
    for ghost in feel.ghosts() {
        let colour = if ghost.dash {
            [255, 150, 200, 255]
        } else {
            STREAK[(ghost.tick / 8 % 4) as usize]
        };
        let hero = HeroSprites::of(sprites, ghost.character);
        hero_frame(hero, ghost.anim, ghost.tick).draw_at_feet(
            view,
            ghost.x,
            ghost.y,
            flip_for(ghost.facing),
            faded(colour, 0.8 * ghost.alpha()),
        );
    }
}

/// Three dots over the hero who was told to wait, one after the other.
fn draw_waiting(hero: &Player, view: &View, tick: u64) {
    let (feet, top) = (hero.feet(), hero.aabb().top() - 14.0);
    for i in 0..3 {
        let lift = if cycle(tick, 20, 4, 0) == i { 3.0 } else { 0.0 };
        let x = feet.x - 9.0 + 8.0 * i as f32;
        for (grow, colour) in [(2.0, POLE_DARK), (0.0, [255, 255, 255, 255])] {
            let (x0, y0) = view.to_screen(x - grow, top - lift - grow);
            let (x1, y1) = view.to_screen(x + 4.0 + grow, top - lift + 4.0 + grow);
            draw_rectangle(x0, y0, x1 - x0, y1 - y0, to_color(colour));
        }
    }
}

fn draw_cat(cat: &Familiar, view: &View, sprites: &Sprites, tick: u64) {
    let set = if cat.is_ready() {
        &sprites.cat_ready
    } else {
        &sprites.cat
    };
    let sprite = match cat.anim() {
        FamiliarAnim::Sit => &set.sit,
        FamiliarAnim::Run => &set.run[cycle(tick, 8, 2, 0)],
        FamiliarAnim::Leap => &set.leap,
    };
    let feet = cat.feet();
    sprite.draw_at_feet(view, feet.x, feet.y, flip_for(cat.facing()), WHITE);
}

/// A pole from `base_y` up `height` world pixels at `x`, outlined.
fn draw_pole(view: &View, x: f32, base_y: f32, height: f32, width: f32) {
    let (ox0, oy0) = view.to_screen(x - width * 0.5 - ART_PX, base_y - height);
    let (ox1, oy1) = view.to_screen(x + width * 0.5 + ART_PX, base_y);
    draw_rectangle(ox0, oy0, ox1 - ox0, oy1 - oy0, to_color(POLE_DARK));
    let (ix0, iy0) = view.to_screen(x - width * 0.5, base_y - height + ART_PX);
    let (ix1, iy1) = view.to_screen(x + width * 0.5, base_y);
    draw_rectangle(ix0, iy0, ix1 - ix0, iy1 - iy0, to_color(POLE_LIGHT));
}

/// The goal, pale while a boss guards it, and the secret exit.
fn draw_goals(world: &World, view: &View, sprites: &Sprites, tick: u64) {
    let open = if world.goal_is_open() { 1.0 } else { 0.35 };
    if let Some(goal) = world.goal() {
        draw_goal(goal, view, sprites, tick, faded([255, 255, 255, 255], open));
    }
    if let Some(secret) = world.secret_exit() {
        draw_goal(secret, view, sprites, tick, to_color(SECRET));
    }
}

fn draw_goal(goal: &Goal, view: &View, sprites: &Sprites, tick: u64, colour: Color) {
    let base = goal.base();
    // Stone footing.
    let (bx0, by0) = view.to_screen(base.x - 10.0, base.y - 8.0);
    let (bx1, by1) = view.to_screen(base.x + 10.0, base.y);
    draw_rectangle(bx0, by0, bx1 - bx0, by1 - by0, to_color(POLE_DARK));
    let (bx0, by0) = view.to_screen(base.x - 8.0, base.y - 6.0);
    let (bx1, by1) = view.to_screen(base.x + 8.0, base.y);
    draw_rectangle(
        bx0,
        by0,
        bx1 - bx0,
        by1 - by0,
        to_color([112, 122, 150, 255]),
    );

    let top = base.y - GOAL_H;
    draw_pole(view, base.x, base.y - 6.0, GOAL_H - 10.0, 4.0);
    let banner = &sprites.goal_banner[cycle(tick, 18, 2, 0)];
    banner.draw_world(view, base.x + 3.0, top + 14.0, false, colour);
    let (orb_w, orb_h) = sprites.goal_orb.world_size();
    sprites
        .goal_orb
        .draw_world(view, base.x - orb_w * 0.5, top - orb_h + 6.0, false, colour);
}

fn draw_checkpoints(world: &World, view: &View, sprites: &Sprites, feedback: &Feedback, tick: u64) {
    for checkpoint in world.checkpoints() {
        let base = checkpoint.base();
        draw_pole(view, base.x, base.y, CHECKPOINT_H - 4.0, 2.0);
        let (kx0, ky0) = view.to_screen(base.x - 3.0, base.y - CHECKPOINT_H - 2.0);
        let (kx1, ky1) = view.to_screen(base.x + 3.0, base.y - CHECKPOINT_H + 4.0);
        draw_rectangle(kx0, ky0, kx1 - kx0, ky1 - ky0, to_color(KNOB));

        let low = base.y - 22.0;
        let high = base.y - CHECKPOINT_H + 2.0;
        if checkpoint.activated() {
            let t = feedback.raise_progress(base.x);
            let eased = 1.0 - (1.0 - t) * (1.0 - t);
            let y = low + (high - low) * eased;
            let cloth = &sprites.pennant_on[cycle(tick, 14, 2, 0)];
            cloth.draw_world(view, base.x + 2.0, y, false, WHITE);
        } else {
            sprites
                .pennant_off
                .draw_world(view, base.x + 2.0, low, false, WHITE);
        }
    }
}

/// The coins spin on their own and swell on the beat.
fn draw_coins(world: &World, view: &View, sprites: &Sprites, tick: u64, pulse: f32) {
    let (view_w, _) = view.world_size();
    for (i, coin) in world.coins().iter().enumerate() {
        if coin.collected() {
            continue;
        }
        let c = coin.center();
        if c.x < view.left - 32.0 || c.x > view.left + view_w + 32.0 {
            continue;
        }
        // Spin: face, three-quarter, edge, three-quarter mirrored.
        let step = cycle(tick, 7, 4, i as u64 * 5);
        let (frame, flip) = match step {
            0 => (0, false),
            1 => (1, false),
            2 => (2, false),
            _ => (1, true),
        };
        let phase = (tick as f32 / 120.0) * 3.0 + i as f32 * 0.7;
        let bob = (phase.sin() * 2.0).round();
        let sprite = &sprites.coin[frame];
        let (_, h) = sprite.world_size();
        let size = 1.0 + 0.16 * pulse;
        let foot = c.y + h * 0.5 * size + bob;
        sprite.draw_at_feet_scaled(view, c.x, foot, size, size, flip, WHITE);
    }
}

fn flip_for(facing: Facing) -> bool {
    facing == Facing::Left
}

fn draw_enemy(enemy: &Enemy, view: &View, sprites: &Sprites, tick: u64) {
    let feet = enemy.feet();
    let (view_w, _) = view.world_size();
    if feet.x < view.left - 64.0 || feet.x > view.left + view_w + 64.0 {
        return;
    }
    let flip = flip_for(enemy.facing());
    // Flat for an instant, for the impact; then only its debris is left.
    if enemy.squash_progress().is_some_and(|p| p > SQUASH_SHOWN) {
        return;
    }
    let colour = WHITE;
    match enemy.kind() {
        EnemyKind::Walker => {
            let sprite = match enemy.state() {
                EnemyState::Squashed { .. } => &sprites.walker_flat,
                EnemyState::Dormant => &sprites.walker[0],
                _ => &sprites.walker[cycle(tick, 12, 2, u64::from(enemy.id()) * 3)],
            };
            sprite.draw_at_feet(view, feet.x, feet.y, flip, colour);
        }
        EnemyKind::Bat => {
            let sprite = match enemy.state() {
                EnemyState::Squashed { .. } => &sprites.bat_flat,
                _ => &sprites.bat[cycle(tick, 9, 2, u64::from(enemy.id()) * 3)],
            };
            sprite.draw_at_feet(view, feet.x, feet.y, flip, colour);
        }
        EnemyKind::Hedgehog => {
            let sprite = match enemy.state() {
                EnemyState::Squashed { .. } => &sprites.hedgehog_flat,
                EnemyState::Dormant => &sprites.hedgehog[0],
                _ => &sprites.hedgehog[cycle(tick, 14, 2, u64::from(enemy.id()) * 3)],
            };
            sprite.draw_at_feet(view, feet.x, feet.y, flip, colour);
        }
        EnemyKind::Hopper => draw_hopper(enemy, view, sprites, feet.x, feet.y, flip, colour),
    }
}

/// How a jelly crouches, `p` through it: wider, taller, and pixels forward. Each hop has an
/// outline of its own, seen from the first third: stretched forward for the long one, drawn up
/// for the high one. None is as flat as a stomped jelly.
fn crouch_shape(hop: Hop, p: f32) -> (f32, f32, f32) {
    let soon = (p * 3.0).min(1.0);
    match hop {
        Hop::Pounce => (1.0 + 0.12 * p, 1.0 - 0.22 * p, 0.0),
        Hop::Long => (1.0 + 0.4 * soon, 1.0, 7.0 * soon),
        Hop::High => (1.0 - 0.25 * soon, 1.0 + 0.3 * soon, 0.0),
    }
}

fn draw_hopper(
    enemy: &Enemy,
    view: &View,
    sprites: &Sprites,
    x: f32,
    y: f32,
    flip: bool,
    colour: Color,
) {
    match enemy.state() {
        EnemyState::Squashed { .. } => sprites.hopper_flat.draw_at_feet(view, x, y, flip, colour),
        EnemyState::Hopping => sprites.hopper_air.draw_at_feet(view, x, y, flip, colour),
        EnemyState::Crouching { .. } => {
            // The telegraph: squeezing down and out, then trembling.
            let p = enemy.crouch_progress().unwrap_or(0.0);
            let (sx, sy, lean) = crouch_shape(enemy.hop(), p);
            let x = x + lean * enemy.facing().sign();
            // Trembles a pixel side to side in the last part of the crouch.
            let jitter = if p > 0.6 && ((p * 40.0) as u32).is_multiple_of(2) {
                -1.0
            } else if p > 0.6 {
                1.0
            } else {
                0.0
            };
            sprites
                .hopper_crouch
                .draw_at_feet_scaled(view, x + jitter, y, sx, sy, flip, colour);
        }
        _ => sprites.hopper_idle.draw_at_feet(view, x, y, flip, colour),
    }
}

/// The mark of a temper, as squares: each has a shape and a colour of its own.
fn temper_mark(temper: Temper) -> ([&'static str; 5], Rgba) {
    match temper {
        // A point, towards you.
        Temper::Hunter => (
            ["#####", "#####", ".###.", ".###.", "..#.."],
            [255, 110, 90, 255],
        ),
        // A wall.
        Temper::Guardian => (
            ["#.#.#", "#####", "#####", "#####", "#####"],
            [150, 200, 255, 255],
        ),
        // A coin.
        Temper::Collector => (
            [".###.", "#...#", "#.#.#", "#...#", ".###."],
            [255, 214, 64, 255],
        ),
        // A die.
        Temper::Gambler => (
            ["#####", "#.###", "#####", "###.#", "#####"],
            [230, 150, 255, 255],
        ),
        // Two of the same.
        Temper::Mimic => (
            ["##.##", "##.##", "##.##", "##.##", "##.##"],
            [150, 230, 120, 255],
        ),
    }
}

fn draw_temper(enemy: &Enemy, view: &View) {
    let Some((rows, colour)) = enemy.temper().map(temper_mark) else {
        return;
    };
    if matches!(enemy.state(), EnemyState::Squashed { .. }) {
        return;
    }
    const SIDE: f32 = 3.0;
    let (left, top) = (enemy.feet().x - 2.5 * SIDE, enemy.aabb().top() - 26.0);
    for (y, row) in rows.iter().enumerate() {
        for (x, _) in row.chars().enumerate().filter(|(_, ch)| *ch == '#') {
            let (px, py) = (left + x as f32 * SIDE, top + y as f32 * SIDE);
            let (x0, y0) = view.to_screen(px, py);
            let (x1, y1) = view.to_screen(px + SIDE, py + SIDE);
            draw_rectangle(x0, y0, x1 - x0, y1 - y0, to_color(colour));
        }
    }
}

/// A boss: it squeezes down before it attacks, sees stars when it may be
/// stomped for free, blinks after a hit and sinks when it is beaten.
fn draw_boss(boss: &Boss, view: &View, sprites: &Sprites, tick: u64) {
    let set = sprites.boss(boss.kind());
    let feet = boss.feet();
    let flip = flip_for(boss.facing());
    let blinking = boss.is_invulnerable() && !boss.is_defeated() && cycle(tick, 5, 2, 0) == 1;
    let (mut sx, mut sy, mut alpha) = (1.0, 1.0, if blinking { 0.35 } else { 1.0 });
    let (mut x, mut pace) = (feet.x, 12);
    let mut sprite = None;
    let mut turned = None;
    match boss.state() {
        BossState::Asleep => pace = u64::MAX,
        BossState::Roaming { .. } => {}
        BossState::WindingUp { .. } => {
            let p = boss.windup_progress().unwrap_or(0.0);
            (sx, sy) = (1.0 + 0.14 * p, 1.0 - 0.22 * p);
            x += if cycle(tick, 4, 2, 0) == 0 { -2.0 } else { 2.0 } * p;
        }
        BossState::Attacking { .. } => {
            pace = 4;
            if boss.kind() == BossKind::Hedgehog {
                turned = Some(boss.aabb().center_x() / 28.0);
            }
        }
        BossState::Dazed { .. } => match boss.kind() {
            BossKind::Hedgehog => turned = Some(std::f32::consts::PI),
            BossKind::Bat => sprite = Some(&set.other),
            BossKind::Beetle => pace = u64::MAX,
        },
        BossState::Defeated { ticks } => {
            let left = ticks as f32 / DEFEAT_TICKS as f32;
            (sy, alpha) = (left.max(0.1), left);
            x += if cycle(tick, 3, 2, 0) == 0 { -3.0 } else { 3.0 };
        }
    }
    let colour = faded([255, 255, 255, 255], alpha);
    if let Some(angle) = turned {
        // Rolled up, or on its back.
        let picture = if matches!(boss.state(), BossState::Attacking { .. }) {
            &set.other
        } else {
            &set.walk[cycle(tick, 8, 2, 0)]
        };
        let (_, h) = picture.world_size();
        picture.draw_turned(view, feet.x, feet.y - h * 0.5 + 2.0, angle, colour);
    } else {
        let sprite = sprite.unwrap_or(&set.walk[cycle(tick, pace, 2, 0)]);
        sprite.draw_at_feet_scaled(view, x, feet.y + 2.0, sx, sy, flip, colour);
    }
    if matches!(boss.state(), BossState::Dazed { .. }) {
        // Stars going round over its head.
        for i in 0..3 {
            let a = tick as f32 * 0.07 + i as f32 * std::f32::consts::TAU / 3.0;
            let (dx, dy) = (a.cos() * 24.0, a.sin() * 5.0);
            let (px, py) = view.to_screen(feet.x + dx - 3.0, boss.aabb().top() - 16.0 + dy);
            let size = view.scale(6.0);
            draw_rectangle(px, py, size, size, to_color(KNOB));
        }
    }
}

/// The hero frame for `anim` at `tick`.
pub fn hero_frame(hero: &HeroSprites, anim: PlayerAnim, tick: u64) -> &Sprite {
    match anim {
        PlayerAnim::Idle => &hero.idle[cycle(tick, 40, 2, 0)],
        PlayerAnim::Walk => &hero.walk[cycle(tick, 9, 4, 0)],
        PlayerAnim::Run => {
            // Contact, passing, other contact, passing.
            const ORDER: [usize; 4] = [0, 1, 2, 1];
            &hero.run[ORDER[cycle(tick, 6, 4, 0)]]
        }
        PlayerAnim::Skid => &hero.skid,
        PlayerAnim::Jump => &hero.jump,
        PlayerAnim::Fall => &hero.fall,
        PlayerAnim::Hurt => &hero.hurt,
        PlayerAnim::Dead => &hero.dead,
        // A run contact, stretched along the dash when drawn.
        PlayerAnim::Dash => &hero.run[0],
    }
}

fn draw_player(
    player: &Player,
    view: &View,
    sprites: &Sprites,
    tick: u64,
    (stretch_x, stretch_y): (f32, f32),
) {
    let feet = player.feet();
    let anim = player.anim();
    let sprite = hero_frame(HeroSprites::of(sprites, player.character()), anim, tick);
    // Blink while invulnerable: every other few steps, mostly see-through.
    let alpha = if player.is_invulnerable() && anim != PlayerAnim::Dead && cycle(tick, 5, 2, 0) == 1
    {
        0.3
    } else {
        1.0
    };
    let flip = anim != PlayerAnim::Dead && flip_for(player.facing());
    let (sx, sy) = if anim == PlayerAnim::Dash {
        (1.2, 0.92)
    } else {
        (stretch_x, stretch_y)
    };
    sprite.draw_at_feet_scaled(
        view,
        feet.x,
        feet.y,
        sx,
        sy,
        flip,
        faded([255, 255, 255, 255], alpha),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_crouch_has_an_outline_of_its_own() {
        for p in [0.34, 0.7, 1.0] {
            let all = [Hop::Pounce, Hop::Long, Hop::High].map(|hop| crouch_shape(hop, p));
            let [(wide, tall, _), long, high] = all;
            assert!(long.0 > wide + 0.2 && long.2 > 5.0, "{all:?}");
            assert!(high.1 > tall + 0.2 && high.0 < wide - 0.2, "{all:?}");
            assert!(all.iter().all(|shape| shape.1 > 0.7), "never flat: {all:?}");
        }
    }

    #[test]
    fn cycle_steps_through_frames_and_wraps() {
        let frames: Vec<usize> = (0..12).map(|t| cycle(t, 3, 2, 0)).collect();
        assert_eq!(frames, [0, 0, 0, 1, 1, 1, 0, 0, 0, 1, 1, 1]);
        assert_eq!(cycle(0, 3, 2, 3), 1, "phase shifts the start");
        assert_eq!(cycle(99, 0, 4, 0), 99 % 4, "zero ticks per frame is one");
        assert_eq!(cycle(5, 2, 0, 0), 0, "no frames");
    }
}
