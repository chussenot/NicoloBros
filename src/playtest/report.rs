//! A session, in words: what [`Reader`] saw, written down. It only says what was done, never
//! what it means.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

use super::reader::{clock, distance, tile, Attack, Moment, Reader, MOVES};
use super::tape::{Part, Session, Window};
use crate::game::dice::{Bet, BetState};
use crate::game::fate::ZoneState;
use crate::game::nemesis::Foe;
use crate::game::{Begin, Character, Tile, Vec2, TILE};

/// A frame longer than this is slow, in millionths of a second: a screen of 60 Hz was late
/// for one picture at least.
const SLOW: u32 = 25_000;
/// The sizes of the window, and volumes, that are listed: dragging its edge makes many.
const WINDOWS: usize = 5;
/// The slow frames that are listed.
const SLOWEST: usize = 5;
/// Losses this near to each other are in the same spot, px.
const SPOT: f32 = 4.0 * TILE;
/// How near a hero has to come for a bet to count as seen, px.
const AT_BET: f32 = 3.0 * TILE;
/// Everything that happened in the session at `path`, as text.
pub fn report(path: &Path) -> io::Result<String> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    Ok(written(&name, &Session::load(path)?))
}

fn written(name: &str, session: &Session) -> String {
    let mut out = format!(
        "# Session {name}\n\nA moment is written part/step (minutes). To see one again: \
         `cargo run --release -- --clip docs/phase-8/sessions/{name}.session --at 1/480`\n"
    );
    for (i, part) in session.parts.iter().enumerate() {
        let mut reader = Reader::new(i + 1);
        let parted = part.replay(|frame, game, events| {
            reader.marks(part, frame + 1);
            reader.step(game, events);
        });
        reader.marks(part, part.frames.len());
        reader.write(part, parted, &mut out);
    }
    if !session.answers.is_empty() {
        out += "\n## Questions\n\n";
        for (question, answer) in &session.answers {
            let answer = if answer.is_empty() {
                "(no answer)"
            } else {
                answer
            };
            out += &format!("- **{question}**\n  {answer}\n");
        }
    }
    out
}

/// `3 dash, 1 slam`, or `none`.
fn counted<'a>(counts: impl Iterator<Item = (&'a str, u32)>) -> String {
    let words: Vec<String> = counts
        .filter(|(_, n)| *n > 0)
        .map(|(name, n)| format!("{n} {name}"))
        .collect();
    if words.is_empty() {
        "none".to_owned()
    } else {
        words.join(", ")
    }
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

/// How often each kind of attack came, and hit.
fn attacks<'a>(all: impl Iterator<Item = &'a Attack>) -> String {
    let mut kinds: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    for attack in all {
        let (times, hits) = kinds.entry(attack.what).or_default();
        *times += 1;
        *hits += u32::from(attack.hit.is_some());
    }
    let words = kinds
        .iter()
        .map(|(what, (times, hits))| format!("{times} {what}, {hits} hit"));
    words.collect::<Vec<_>>().join("; ")
}

impl Reader {
    fn write(&self, part: &Part, parted: Option<u64>, out: &mut String) {
        let setup = &part.header.setup;
        let what = match &setup.lab {
            Some(lab) => format!("lab {lab}"),
            None => match (setup.begin, self.visits.first()) {
                (Begin::Level(..), Some(visit)) => visit.name.clone(),
                (begin, _) => format!("from {begin}"),
            },
        };
        let party = match (setup.party.both, setup.party.two_players) {
            (_, true) => "two players",
            (true, false) => "both heroes",
            (false, false) => "one hero",
        };
        let fate = if setup.fate { ", with fate" } else { "" };
        let lead = setup.party.lead.name();
        let _ = writeln!(out, "\n## Part {}: {what}{fate}\n", self.part);
        let _ = writeln!(
            out,
            "- Launched with {lead} first, {party}; {} in the game",
            clock(self.now.tick)
        );
        let _ = writeln!(
            out,
            "- Commit {}, {}",
            part.header.commit, part.header.system
        );
        let _ = match parted {
            None => match part.hashes.last() {
                Some((tick, _)) => writeln!(
                    out,
                    "- Replayed step for step as it was played, checked up to {}",
                    Moment {
                        part: self.part,
                        tick: *tick
                    }
                ),
                None => writeln!(out, "- Too short to check that it is what was played"),
            },
            Some(tick) => writeln!(
                out,
                "- **NOT THE SAME GAME from {} on, or up to a second before: believe nothing after it.** \
                 It was played on another commit, or this is a bug",
                Moment {
                    part: self.part,
                    tick
                }
            ),
        };
        if !part.closed {
            out.push_str("- The game did not close in order: it was killed, or it crashed\n");
        }
        self.write_places(out);
        self.write_losses(out);
        self.write_moves(out);
        self.write_rest(out);
        write_frames(self.part, part, out);
    }

    fn write_places(&self, out: &mut String) {
        out.push_str(
            "\n| From | Place | Party | Played | Paused | Hearts lost | Lives lost | End |\n",
        );
        out.push_str("|---|---|---|---|---|---|---|---|\n");
        for visit in &self.visits {
            let lives = visit.losses.iter().filter(|l| l.life).count();
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {lives} | {} |",
                visit.at,
                visit.name,
                visit.party,
                clock(visit.ticks),
                clock(visit.paused),
                visit.losses.len() - lives,
                visit.end
            );
        }
    }

    fn write_losses(&self, out: &mut String) {
        out.push_str("\n### Hearts and lives lost\n\n");
        for visit in &self.visits {
            for loss in &visit.losses {
                let what = if loss.life { "**a life**" } else { "a heart" };
                let to = loss.to.map_or("something unknown", Foe::name);
                let at = loss.at;
                let place = match loss.to {
                    // Its row is under the level.
                    Some(Foe::Pit) => format!("column {}", (loss.place.x / TILE).floor()),
                    _ => tile(loss.place),
                };
                let (hero, name) = (loss.hero.name(), &visit.name);
                let _ = writeln!(out, "- {at} {what} to {to}: {hero}, {name}, {place}");
            }
        }
        if self.visits.iter().all(|visit| visit.losses.is_empty()) {
            out.push_str("None.\n");
        }
        for (name, place, times) in self.spots() {
            let _ = writeln!(out, "- **{times} times in the same spot**: {name}, {place}");
        }
    }

    /// Where several were lost, in the same level whenever it was played.
    fn spots(&self) -> Vec<(&str, String, usize)> {
        let mut spots: Vec<(&str, Vec2, usize)> = Vec::new();
        for visit in &self.visits {
            for loss in &visit.losses {
                let same = |spot: &&mut (&str, Vec2, usize)| {
                    spot.0 == visit.name && distance(spot.1, loss.place) < SPOT
                };
                match spots.iter_mut().find(same) {
                    Some(spot) => spot.2 += 1,
                    None => spots.push((&visit.name, loss.place, 1)),
                }
            }
        }
        let several = spots.into_iter().filter(|(_, _, times)| *times > 1);
        several.map(|(n, at, times)| (n, tile(at), times)).collect()
    }

    fn write_moves(&self, out: &mut String) {
        let could = |name: &str, who: Option<Character>, needs: Option<Tile>| {
            who.is_none_or(|who| self.heroes.contains(&who))
                && needs.is_none_or(|tile| self.tiles.contains(&tile))
                && (name != "launch" || self.both)
        };
        let times = |name: &str| self.moves.get(name).copied().unwrap_or(0);
        let mut moves: Vec<(&str, u32)> = MOVES
            .iter()
            // A zone may have been a spring for a moment.
            .filter(|(name, who, needs)| times(name) > 0 || could(name, *who, *needs))
            .map(|(name, ..)| (*name, times(name)))
            .collect();
        if self.could_switch {
            moves.push(("switch", self.switches));
            moves.push(("wait", self.waits));
        }
        if self.zones_met {
            moves.push(("shake", self.shakes));
        }
        let used = counted(moves.iter().copied());
        let never: Vec<&str> = moves.iter().filter(|m| m.1 == 0).map(|m| m.0).collect();
        let _ = writeln!(out, "\n### Moves\n\n- Used: {used}");
        if !never.is_empty() {
            let _ = writeln!(out, "- Never: {}", never.join(", "));
        }
    }

    fn write_rest(&self, out: &mut String) {
        let mut chance = String::new();
        for visit in &self.visits {
            for (at, what) in &visit.fate {
                let _ = writeln!(chance, "- {at} {what}");
            }
            let left = visit.zones.iter().filter(|z| **z == ZoneState::Unobserved);
            let left = left.count();
            if left > 0 {
                let zones = plural(left, "zone");
                let _ = writeln!(chance, "- {} never seen in {}", zones, visit.name);
            }
            for (i, near) in visit.near.iter().enumerate() {
                if visit.bets[i] == BetState::Open {
                    let how = if *near < AT_BET {
                        "passed by"
                    } else {
                        "never reached"
                    };
                    let _ = writeln!(chance, "- bet {:?} {how} in {}", Bet::ALL[i], visit.name);
                }
            }
        }
        if !chance.is_empty() {
            let _ = write!(out, "\n### Chance and ways taken\n\n{chance}");
        }

        let mut opponents = String::new();
        for visit in &self.visits {
            for (who, all) in [("boss", &visit.attacks), ("jellies", &visit.hops)] {
                if !all.is_empty() {
                    let _ = writeln!(
                        opponents,
                        "- {}, {who}: {}",
                        visit.name,
                        attacks(all.iter())
                    );
                }
            }
            for attack in visit.attacks.iter().chain(&visit.hops) {
                if let Some(at) = attack.hit {
                    let _ = writeln!(opponents, "- {at} a {} hit", attack.what);
                }
            }
        }
        if !opponents.is_empty() {
            let _ = write!(out, "\n### Opponents\n\n{opponents}");
        }

        out.push_str("\n### Marks\n\n");
        for (at, mark, place) in &self.marks {
            let _ = writeln!(out, "- {at} **{}**: {place}", mark.name());
        }
        if self.marks.is_empty() {
            out.push_str("None.\n");
        }
    }
}

fn write_frames(number: usize, part: &Part, out: &mut String) {
    // The step each frame began at. A frame says how long the one before lasted; the very
    // first has the loading in it.
    let first = part.header.setup.game().ticks();
    let start = part.frames.iter().scan(first, |tick, frame| {
        let at = *tick;
        *tick += frame.steps.len() as u64;
        Some((frame.micros, at))
    });
    let frames: Vec<(u32, u64)> = start.skip(2).collect();
    let mut sorted: Vec<u32> = frames.iter().map(|(micros, _)| *micros).collect();
    sorted.sort_unstable();
    out.push_str("\n### Frames\n\n");
    write_windows(part, out);
    let Some(last) = sorted.len().checked_sub(1) else {
        return;
    };
    let ms = |micros: u32| f64::from(micros) / 1000.0;
    let share = |percent: usize| ms(sorted[last * percent / 100]);
    let mut slow: Vec<&(u32, u64)> = frames.iter().filter(|(m, _)| *m > SLOW).collect();
    let _ = writeln!(
        out,
        "- {} of {} over {} ms; half under {:.1} ms, 99 of 100 under {:.1} ms",
        slow.len(),
        frames.len(),
        SLOW / 1000,
        share(50),
        share(99)
    );
    slow.sort_by_key(|(micros, _)| std::cmp::Reverse(*micros));
    for (micros, tick) in slow.iter().take(SLOWEST) {
        let at = Moment {
            part: number,
            tick: *tick,
        };
        let _ = writeln!(out, "- {at} {:.0} ms", ms(*micros));
    }
}

fn write_windows(part: &Part, out: &mut String) {
    let windows: Vec<Window> = part.frames.iter().filter_map(|f| f.window).collect();
    for window in windows.iter().take(WINDOWS) {
        let Window {
            width,
            height,
            volume,
            calm,
        } = window;
        let calm = if *calm { ", calm" } else { "" };
        let sound = (volume * 100.0).round();
        let _ = writeln!(out, "- window {width}x{height}, sound at {sound}%{calm}");
    }
    if windows.len() > WINDOWS {
        let _ = writeln!(out, "- and {} more", windows.len() - WINDOWS);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tape::{Frame, Header, Mark};
    use super::*;
    use crate::game::autopilot::Autopilot;
    use crate::game::{
        BossState, Enemy, EnemyKind, EnemyState, Game, GameEvent, Input, Pad, Party, Player,
        Screen, Setup, World,
    };
    use std::cell::RefCell;
    use std::collections::HashSet;

    /// Plays `steps` steps of `keys`, one a frame, and returns the part and what was lost:
    /// whether it was a life, and what the world said took it.
    fn play(
        setup: Setup,
        steps: u64,
        keys: impl Fn(u64, &Game) -> Input,
    ) -> (Part, Vec<(bool, Foe)>) {
        let mut game = setup.game();
        let (mut frames, mut lost) = (Vec::new(), Vec::new());
        for i in 0..steps {
            let input = keys(i, &game);
            game.step(&input);
            for event in game.drain_events() {
                if matches!(event, GameEvent::PlayerHurt | GameEvent::PlayerDied) {
                    let to = game.world().and_then(|world| world.hit_by()).unwrap();
                    lost.push((event == GameEvent::PlayerDied, to));
                }
            }
            frames.push(Frame {
                micros: 8_333,
                steps: vec![input],
                ..Frame::default()
            });
        }
        let header = Header {
            commit: "abc".into(),
            system: "here".into(),
            setup,
        };
        let part = Part {
            header,
            frames,
            hashes: vec![(game.ticks(), game.state_hash())],
            closed: true,
        };
        (part, lost)
    }

    fn read(parts: Vec<Part>) -> String {
        let session = Session {
            parts,
            answers: vec![
                ("Why?".into(), "Because".into()),
                ("How?".into(), "".into()),
            ],
        };
        written("x", &session)
    }

    /// Runs to the right and jumps now and then, whatever is there.
    fn blindly(i: u64, _: &Game) -> Input {
        Input {
            right: true,
            jump: i % 90 < 30,
            jump_pressed: i % 90 == 0,
            ..Input::default()
        }
    }

    fn level(world: usize, level: usize) -> Setup {
        Setup {
            begin: Begin::Level(world, level),
            ..Setup::default()
        }
    }

    #[test]
    fn every_loss_is_named_with_its_cause_and_place() {
        let (mut lives, mut hearts, mut causes) = (0, 0, std::collections::HashSet::new());
        for (world, number) in [(0, 1), (1, 1), (2, 1)] {
            let (part, lost) = play(level(world, number), 120 * 60, blindly);
            let text = read(vec![part]);
            lives += lost.iter().filter(|(life, _)| *life).count();
            hearts += lost.iter().filter(|(life, _)| !*life).count();
            let listed = text
                .lines()
                .filter(|l| l.contains(", column ") && l.contains(" to "));
            let listed: Vec<&str> = listed.collect();
            assert_eq!(listed.len(), lost.len(), "{text}");
            for (line, (life, to)) in listed.iter().zip(&lost) {
                let what = if *life { "**a life**" } else { "a heart" };
                let told = format!("{what} to {}: Nico", to.name());
                assert!(line.contains(&told), "{line}");
                causes.insert(*to);
            }
            assert!(text.contains("Replayed step for step"), "{text}");
        }
        // Or this tests nothing.
        assert!(
            lives > 1 && hearts > 1 && causes.len() > 1,
            "{lives} {hearts} {causes:?}"
        );
    }

    #[test]
    fn of_two_players_it_says_who_was_hit() {
        let mut told = 0;
        for world in 0..3 {
            let mut setup = level(world, 1);
            setup.party = Party::two_players(Character::Nico);
            // Only the second player moves, so only she meets anything.
            let (part, lost) = play(setup, 120 * 30, |i, game| {
                let keys = blindly(i, game);
                Input {
                    second: Pad {
                        right: keys.right,
                        jump: keys.jump,
                        jump_pressed: keys.jump_pressed,
                        ..Pad::NONE
                    },
                    ..Input::default()
                }
            });
            let text = read(vec![part]);
            if let Some(first) = text.lines().find(|l| l.contains(", column ")) {
                assert!(!lost.is_empty() && first.contains(": Lola, "), "{first}");
                told += 1;
            }
        }
        assert!(told > 0, "nothing was lost: this tests nothing");
    }

    #[test]
    fn a_hit_is_told_with_the_attack_it_came_from() {
        let (mut plans, mut hops) = (HashSet::new(), HashSet::new());
        for seed in 0..12 {
            let king = Setup {
                lab: Some("king".into()),
                begin: Begin::Enter,
                seed,
                party: Party::two_players(Character::Nico),
                ..Setup::default()
            };
            // Into the arena. There one stands, and the other goes back and forth.
            let (part, _) = play(king, 120 * 60, |i, game| match game.world() {
                Some(world) if world.boss().is_some_and(|boss| boss.is_fighting()) => Input {
                    left: i % 400 < 150,
                    right: i % 400 >= 250,
                    ..Input::default()
                },
                _ => Input {
                    second: Pad {
                        right: i % 300 < 260,
                        ..Pad::NONE
                    },
                    ..blindly(i, game)
                },
            });
            // By another way: who overlaps the hero, and what they were doing a step ago.
            let mut before: Option<World> = None;
            let mut hits = Vec::new();
            part.replay(|_, game, events| {
                let world = game.world().expect("the lab is never left for a title");
                let hurt =
                    |e: &GameEvent| matches!(e, GameEvent::PlayerHurt | GameEvent::PlayerDied);
                if let Some(was) = before.as_ref().filter(|_| events.iter().any(hurt)) {
                    let at = game.ticks();
                    let boss = was.boss().unwrap();
                    let rushes = matches!(boss.state(), BossState::Attacking { .. });
                    if world.hit_by() == Some(Foe::BeetleKing) && rushes {
                        let plan = format!("{:?}", boss.plan()).to_lowercase();
                        plans.insert(plan.clone());
                        hits.push((at, plan));
                    }
                    let near = |jelly: &&Enemy| {
                        let touches = |hero: &Player| hero.aabb().overlaps(&jelly.aabb());
                        jelly.kind() == EnemyKind::Hopper
                            && was
                                .enemies()
                                .iter()
                                .any(|e| e.id() == jelly.id() && e.state() == EnemyState::Hopping)
                            && world.played().any(touches)
                    };
                    let touching: Vec<&Enemy> = world.enemies().iter().filter(near).collect();
                    if let (Some(Foe::Jelly), [jelly]) = (world.hit_by(), &touching[..]) {
                        let hop = format!("{:?}", jelly.hop()).to_lowercase();
                        hops.insert(hop.clone());
                        hits.push((at, hop));
                    }
                }
                before = Some(world.clone());
            });
            let text = read(vec![part]);
            for (at, what) in hits {
                let at = Moment { part: 1, tick: at };
                assert!(
                    text.contains(&format!("- {at} a {what} hit")),
                    "{at} {what}\n{text}"
                );
            }
        }
        // Or this tests nothing.
        assert!(plans.len() > 1 && hops.len() > 1, "{plans:?} {hops:?}");
    }

    #[test]
    fn a_level_left_at_once_and_entered_again_is_two_visits() {
        let (mut part, lost) = play(level(0, 0), 120 * 950, |i, game| match game.screen() {
            Screen::Map => Input {
                start_pressed: true,
                ..Input::default()
            },
            _ => Input {
                pause_pressed: i == 0,
                back_pressed: i == 1,
                ..Input::default()
            },
        });
        let mut over = None;
        part.replay(|frame, game, _| {
            if game.screen() == Screen::GameOver {
                over.get_or_insert(frame);
            }
        });
        part.frames[over.expect("the clock takes every life") + 60]
            .marks
            .push(Mark::Bad);
        let text = read(vec![part]);
        let visits = text.lines().filter(|l| l.starts_with("| 1/"));
        assert!(visits.count() >= 2, "{text}");
        assert!(text.contains("out of lives"), "{text}");
        let told = text.lines().filter(|l| l.contains(", column "));
        assert_eq!(told.filter(|l| l.contains(" to ")).count(), lost.len());
        assert!(text.contains("**bad**: 1-"), "still on the screen: {text}");
    }

    #[test]
    fn a_run_tells_its_rooms_and_forks_and_a_level_its_bets() {
        let bot = RefCell::new(Autopilot::default());
        let setup = Setup {
            begin: Begin::Run(4),
            party: Party::both(Character::Nico),
            ..Setup::default()
        };
        let (part, _) = play(setup, 120 * 40, |_, game| match game.world() {
            Some(world) => {
                if world.tick() == 0 {
                    *bot.borrow_mut() = Autopilot::default();
                }
                bot.borrow_mut().input(world)
            }
            None => Input::default(),
        });
        let text = read(vec![part]);
        assert!(text.contains("The Threshold (start)"), "{text}");
        assert!(text.contains("took the way to "), "{text}");
        assert!(
            text.contains("Never: ") && text.contains("switch"),
            "{text}"
        );
        let lab = Setup {
            lab: Some("fate".into()),
            begin: Begin::Enter,
            ..Setup::default()
        };
        let (part, _) = play(lab, 120, |_, _| Input::default());
        let text = read(vec![part]);
        assert!(text.contains("bet Safe never reached"), "{text}");
        assert!(text.contains("never seen in the lab"), "{text}");
    }

    #[test]
    fn marks_answers_slow_frames_and_another_commit_are_told() {
        let (mut part, _) = play(level(0, 0), 600, blindly);
        part.frames[240].marks.push(Mark::Good);
        part.frames[300].micros = 90_000;
        let text = read(vec![part.clone()]);
        assert!(text.contains("- 1/240 (0:02) **good**: 1-1 "), "{text}");
        assert!(text.contains("- 1/300 (0:03) 90 ms"), "{text}");
        assert!(text.contains("1 of 598 over 25 ms"), "{text}");
        assert!(text.contains("- **Why?**\n  Because\n"), "{text}");
        assert!(text.contains("- **How?**\n  (no answer)\n"), "{text}");
        part.hashes[0].1 ^= 1;
        part.closed = false;
        let text = read(vec![part]);
        assert!(text.contains("NOT THE SAME GAME from 1/600"), "{text}");
        assert!(text.contains("did not close in order"), "{text}");
    }
}
