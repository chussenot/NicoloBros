//! Two autopilot runs of level 1 stay identical, tick by tick. The runs
//! advance in lockstep and run `B` is slowed by real sleeps between ticks, so
//! any tick whose state leaks wall-clock time (an `Instant`, `SystemTime`, or
//! a real-time delta) makes the worlds diverge and the test fail.
//! The game has no randomness: level 1 is the only seed.

use super::*;
use crate::game::autopilot::Autopilot;
use std::time::Duration;

#[test]
fn level1_autopilot_runs_match_every_tick() {
    let mut games = [Game::new(), Game::new()];
    let mut bots = [Autopilot::default(), Autopilot::default()];
    for g in &mut games {
        g.step(&press_start());
    }
    let limit = (world::TIME_LIMIT_SECS as f32 / TICK) as u64;
    for tick in 0..limit {
        for i in 0..2 {
            let input = bots[i].input(games[i].world().unwrap());
            games[i].step(&input);
        }
        // Skew the clocks: run B lags, and unevenly, so a time-dependent tick differs.
        if tick % 7 == 0 {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(
            games[0].screen(),
            games[1].screen(),
            "screen at tick {tick}"
        );
        assert_eq!(
            games[0].drain_events(),
            games[1].drain_events(),
            "events at tick {tick}"
        );
        assert_eq!(games[0].world(), games[1].world(), "world at tick {tick}");
        if games[0].screen() != Screen::Playing {
            return;
        }
    }
    panic!("level 1 did not finish within the time limit");
}

/// Every sine a bat can ask for, and the queen in a fight of five minutes, bit by bit. It
/// fails on a machine whose sine is another: a session recorded elsewhere would not replay
/// there.
#[test]
fn the_sine_is_the_same_on_every_machine() {
    use std::fmt::Write;
    let bat = (0..enemy::BAT_WAVE_TICKS)
        .map(|t| t as f32 / enemy::BAT_WAVE_TICKS as f32 * std::f32::consts::TAU);
    let queen = (0..120 * 300).map(|age| age as f32 * TICK * 4.0);
    let mut hash = crate::game::replay::Hasher::new();
    for x in bat.chain(queen) {
        write!(hash, "{:08x}", physics::sin(x).to_bits()).unwrap();
    }
    assert_eq!(hash.finish(), 0x11d5_a0f8_1d0c_67f8);
}
