//! Signs over the exits of a fork: what waits behind each, so that choosing a way is a
//! decision and not a guess.

use nicolo_bros::game::run::Kind;
use nicolo_bros::game::{Exit, Goal, Run, World};

use super::camera::View;
use super::hud::ui_scale;
use super::palette;
use super::text::PixelFont;

/// The sign for an exit at `x` on a screen `w` wide, and where its middle goes: at the
/// edge, with an arrow, while the exit is further. Both ways can always be compared.
fn placed(name: &str, x: f32, w: f32, px: f32) -> (String, f32) {
    let name = name.to_uppercase();
    let text = match x {
        x if x < 0.0 => format!("< {name}"),
        x if x > w => format!("{name} >"),
        _ => name,
    };
    let half = PixelFont::width(&text, px) * 0.5 + 6.0 * px;
    (text, x.clamp(half, (w - half).max(half)))
}

/// The exits of a fork, and what waits behind each. Empty in any other room.
fn ways<'a>(run: &Run, world: &'a World) -> Vec<(&'a Goal, Kind)> {
    let (Some(goal), Some(second)) = (world.goal(), world.secret_exit()) else {
        return Vec::new();
    };
    let exits = [(Exit::Goal, goal), (Exit::Secret, second)];
    let ways = exits.into_iter();
    ways.filter_map(|(exit, goal)| Some((goal, run.behind(exit)?)))
        .collect()
}

/// Draws them, in a room that is a fork.
pub fn draw(run: &Run, world: &World, view: &View, font: &PixelFont) {
    let px = (2.0 * ui_scale(view.screen_h)).round().max(1.0);
    for (goal, kind) in ways(run, world) {
        let (x, y) = view.to_screen(goal.base().x, goal.aabb().top() - 26.0);
        let (text, x) = placed(kind.name(), x, view.screen_w, px);
        font.draw_centered_shadowed(&text, x, y, px, palette::TEXT_GOLD, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nicolo_bros::game::run::{Plan, Rooms};
    use nicolo_bros::game::{Character, Party};

    #[test]
    fn each_exit_is_named_after_the_room_behind_it() {
        let rooms = Rooms::shipped();
        let mut seen = 0;
        for seed in 0..20 {
            let plan = Plan::draw(&rooms, seed, Party::alone(Character::Nico));
            for at in 0..plan.nodes.len() {
                // Each room in turn as the first.
                let mut plan = plan.clone();
                plan.nodes.swap(0, at);
                let run = Run::new(plan, false);
                let world = run.enter();
                let ways = ways(&run, &world);
                let next = &run.node().next;
                assert_eq!(ways.len() == 2, next.len() == 2);
                for (way, (goal, kind)) in ways.iter().enumerate() {
                    let exits = [world.goal(), world.secret_exit()];
                    assert_eq!(goal.base(), exits[way].unwrap().base());
                    assert_eq!(*kind, run.plan().nodes[next[way]].room.kind);
                    seen += 1;
                }
            }
        }
        assert!(seen > 20, "{seen}");
    }

    #[test]
    fn a_sign_stays_on_the_screen_and_points_at_its_exit() {
        let (text, x) = placed("fate", 500.0, 1000.0, 2.0);
        assert_eq!((text.as_str(), x), ("FATE", 500.0));
        let (text, x) = placed("fate", 1400.0, 1000.0, 2.0);
        let half = PixelFont::width(&text, 2.0) * 0.5;
        assert!(text == "FATE >" && x + half < 1000.0);
        let (text, x) = placed("rest", -300.0, 1000.0, 2.0);
        let half = PixelFont::width(&text, 2.0) * 0.5;
        assert!(text == "< REST" && x - half > 0.0);
    }
}
