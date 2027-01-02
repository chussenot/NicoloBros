//! Watches a part of a session play again, and keeps what happened in it.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use super::tape::{Mark, Part};
use crate::game::dice::{Bet, BetState};
use crate::game::fate::ZoneState;
use crate::game::habits::{Hop, Plan};
use crate::game::nemesis::Foe;
use crate::game::{
    BossState, Character, EnemyState, Exit, Game, GameEvent, Screen, Tile, Vec2, World, TICK, TILE,
};

/// A jelly further away than this hops for nobody, px.
const NEAR: f32 = 10.0 * TILE;

/// A moment of a session: the part, and the step of the game in it. Written `2/480 (0:04)`,
/// and read without the minutes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    /// From 1.
    pub part: usize,
    pub tick: u64,
}

impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{} ({})", self.part, self.tick, clock(self.tick))
    }
}

impl std::str::FromStr for Moment {
    type Err = ();

    fn from_str(text: &str) -> Result<Moment, ()> {
        let (part, tick) = text.split_once('/').ok_or(())?;
        let part = part.parse().map_err(|_| ())?;
        let tick = tick.parse().map_err(|_| ())?;
        (part > 0).then_some(Moment { part, tick }).ok_or(())
    }
}

/// What can be done, who can (`None`: everybody), and what it takes in the level.
pub(super) const MOVES: [(&str, Option<Character>, Option<Tile>); 11] = [
    ("jump", None, None),
    ("stomp", None, None),
    ("spring", None, Some(Tile::Spring)),
    ("dash", Some(Character::Lola), None),
    ("rebound", Some(Character::Lola), None),
    ("cat", Some(Character::Lola), None),
    ("bounce", Some(Character::Nico), None),
    ("slam", Some(Character::Nico), None),
    ("launch", Some(Character::Nico), None),
    ("block broken", Some(Character::Nico), Some(Tile::Cracked)),
    ("gate opened", Some(Character::Nico), Some(Tile::Plate)),
];

fn name_of(event: &GameEvent) -> Option<&'static str> {
    Some(match event {
        GameEvent::Jumped => "jump",
        GameEvent::EnemyStomped { .. } | GameEvent::BossHit { .. } => "stomp",
        GameEvent::BossDefeated { .. } => "stomp",
        GameEvent::Sprung { .. } => "spring",
        GameEvent::DashStarted { .. } => "dash",
        GameEvent::Rebounded { .. } => "rebound",
        GameEvent::CatSent { .. } => "cat",
        GameEvent::Bounced { .. } => "bounce",
        GameEvent::SlamStarted { .. } => "slam",
        GameEvent::Launched { .. } => "launch",
        GameEvent::BlockBroken { .. } => "block broken",
        GameEvent::GateMoved { open: true, .. } => "gate opened",
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Loss {
    pub at: Moment,
    pub life: bool,
    pub to: Option<Foe>,
    pub hero: Character,
    pub place: Vec2,
}

/// An attack of a boss, or a hop of a jelly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Attack {
    pub at: Moment,
    pub what: &'static str,
    /// Whose: a boss is alone.
    pub id: u32,
    /// When it hit somebody, if it did.
    pub hit: Option<Moment>,
}

/// One time in one level or room.
#[derive(Clone, Debug)]
pub(super) struct Visit {
    pub name: String,
    /// Who played it.
    pub party: &'static str,
    pub at: Moment,
    /// Steps played in it, and paused.
    pub ticks: u64,
    pub paused: u64,
    pub end: &'static str,
    pub losses: Vec<Loss>,
    pub attacks: Vec<Attack>,
    pub hops: Vec<Attack>,
    /// What happened with zones and bets, and which way was taken.
    pub fate: Vec<(Moment, String)>,
    pub zones: Vec<ZoneState>,
    pub bets: [BetState; 3],
    /// How near somebody came to each bet, px; none where there are none.
    pub near: Vec<f32>,
    /// What waits behind the two ways out of a room.
    pub ways: Option<[&'static str; 2]>,
}

/// Watches a part.
pub(super) struct Reader {
    pub part: usize,
    pub visits: Vec<Visit>,
    /// The step of the world last seen, to know a new one.
    pub world_tick: Option<u64>,
    /// Where the heroes were: after a loss they may be elsewhere already.
    pub places: [Option<(Character, Vec2)>; 2],
    /// What the boss did last, and the enemies.
    pub boss: Option<BossState>,
    pub jellies: BTreeMap<u32, (EnemyState, Vec2)>,
    pub moves: BTreeMap<&'static str, u32>,
    pub heroes: Vec<Character>,
    /// There were two heroes, and one player could change between them.
    pub both: bool,
    pub could_switch: bool,
    /// What was in the levels.
    pub tiles: HashSet<Tile>,
    pub zones_met: bool,
    pub switches: u32,
    pub waits: u32,
    pub waiting: bool,
    pub shakes: u32,
    pub marks: Vec<(Moment, Mark, String)>,
    pub frame: usize,
    pub now: Moment,
}

impl Reader {
    pub(super) fn new(part: usize) -> Reader {
        Reader {
            part,
            visits: Vec::new(),
            world_tick: None,
            places: [None; 2],
            boss: None,
            jellies: BTreeMap::new(),
            moves: BTreeMap::new(),
            heroes: Vec::new(),
            both: false,
            could_switch: false,
            tiles: HashSet::new(),
            zones_met: false,
            switches: 0,
            waits: 0,
            waiting: false,
            shakes: 0,
            marks: Vec::new(),
            frame: 0,
            now: Moment { part, tick: 0 },
        }
    }

    /// The marks of the frames up to `frame`, made before its steps.
    pub(super) fn marks(&mut self, part: &Part, frame: usize) {
        let place = match (self.visits.last(), self.places[0]) {
            // Still on the screen when it is over.
            (Some(visit), Some((_, at))) if self.world_tick.is_some() => {
                format!("{}, {}", visit.name, tile(at))
            }
            _ => "between levels".to_owned(),
        };
        for made in &part.frames[self.frame..frame] {
            let marks = made.marks.iter();
            self.marks
                .extend(marks.map(|mark| (self.now, *mark, place.clone())));
        }
        self.frame = frame;
    }

    pub(super) fn step(&mut self, game: &Game, events: &[GameEvent]) {
        self.now.tick = game.ticks();
        let playing = matches!(game.screen(), Screen::Playing | Screen::Paused);
        let mut done = HashSet::new();
        for event in events {
            match event {
                GameEvent::HeroSwitched { .. } => self.switches += 1,
                GameEvent::Shaken => self.shakes += 1,
                _ => {}
            }
            if let Some(name) = name_of(event) {
                // One plate opens every gate at once.
                if name != "gate opened" || done.insert(name) {
                    *self.moves.entry(name).or_default() += 1;
                }
            }
        }
        let Some(world) = game.world() else {
            self.leave(game);
            self.world_tick = None;
            return;
        };
        let new = self.world_tick.is_none_or(|tick| world.tick() < tick);
        if new {
            // The last step of a room is told with the next one in place already.
            self.happen(events, None);
            self.cross(game);
            self.enter(game, world);
        } else if playing || self.visits.last().is_some_and(|v| v.end == GOING) {
            self.happen(events, Some(world));
        }
        self.look(world, game.screen());
        if !playing {
            self.leave(game);
        }
    }

    fn enter(&mut self, game: &Game, world: &World) {
        let name = match (game.run(), game.journey()) {
            (Some(run), _) => {
                let node = run.node();
                let kind = node.room.kind.name();
                format!("run {}, {} ({kind})", run.plan().seed, node.room.name)
            }
            (None, Some(journey)) => {
                let (_, number) = journey.world();
                let level = journey.level();
                format!("{}-{} {}", number + 1, level.id, level.name)
            }
            (None, None) => "the lab".to_owned(),
        };
        let ways = game.run().and_then(|run| {
            let [goal, secret] = [Exit::Goal, Exit::Secret].map(|exit| run.behind(exit));
            Some([goal?.name(), secret?.name()])
        });
        let bets = world.level().bet_cells().len();
        let party = match (world.partner(), world.player().character()) {
            (Some(_), _) if world.has_two_players() => "two players",
            (Some(_), _) => "both heroes",
            (None, hero) => hero.name(),
        };
        let mut fate = Vec::new();
        if game.run().is_some_and(|run| run.nemesis().is_some()) {
            fate.push((self.now, "a nemesis is here".to_owned()));
        }
        self.visits.push(Visit {
            name,
            party,
            at: self.now,
            ticks: 0,
            paused: 0,
            end: GOING,
            losses: Vec::new(),
            attacks: Vec::new(),
            hops: Vec::new(),
            fate,
            zones: world.fate().zones().to_vec(),
            bets: *world.fate().bets(),
            near: vec![f32::INFINITY; bets],
            ways,
        });
        self.boss = world.boss().map(|boss| boss.state());
        self.jellies.clear();
        let level = world.level();
        let cells = (0..level.height()).flat_map(|y| (0..level.width()).map(move |x| (x, y)));
        self.tiles.extend(cells.map(|(x, y)| level.tile(x, y)));
        self.zones_met |= !world.level().zones().is_empty();
        self.both |= world.partner().is_some();
        self.could_switch |= world.partner().is_some() && !world.has_two_players();
    }

    /// A room of a run was left for the one the game is in now.
    fn cross(&mut self, game: &Game) {
        let Some(visit) = self.visits.last_mut().filter(|v| v.end == GOING) else {
            return;
        };
        visit.end = "crossed";
        if let (Some(ways), Some(run)) = (visit.ways, game.run()) {
            let node = run.node();
            let took = node.room.kind.name();
            let other = if ways[0] == took { ways[1] } else { ways[0] };
            let line = format!(
                "took the way to {took} ({}), not to {other}",
                node.room.name
            );
            visit.fate.push((self.now, line));
        }
    }

    /// The game is not in a level any more.
    fn leave(&mut self, game: &Game) {
        if let Some(visit) = self.visits.last_mut().filter(|v| v.end == GOING) {
            visit.end = match game.screen() {
                Screen::LevelComplete => "finished",
                Screen::GameOver => "out of lives",
                _ => "left",
            };
        }
    }

    /// What `events` say of this level. `world` is there unless it is over.
    fn happen(&mut self, events: &[GameEvent], world: Option<&World>) {
        let Some(visit) = self.visits.last_mut() else {
            return;
        };
        let mut who = 0;
        for event in events {
            let mut note = |text: String| visit.fate.push((self.now, text));
            match *event {
                GameEvent::SecondPlayer(second) => who = usize::from(second),
                GameEvent::PlayerHurt | GameEvent::PlayerDied => {
                    let (hero, place) =
                        self.places[who].unwrap_or((Character::default(), Vec2::ZERO));
                    let loss = Loss {
                        at: self.now,
                        life: *event == GameEvent::PlayerDied,
                        to: world.and_then(World::hit_by),
                        hero,
                        place,
                    };
                    blame(visit, &loss, self.boss, &self.jellies);
                    visit.losses.push(loss);
                }
                GameEvent::BetPlayed { won, coins, .. } => {
                    let how = if won { "won" } else { "lost" };
                    let of = world.and_then(|w| newly_bet(&visit.bets, w.fate().bets()));
                    let bet = of.map_or("a bet".to_owned(), |bet| format!("{bet:?}"));
                    note(format!("bet {bet}: {how} {coins} coins"));
                }
                GameEvent::BetRefused { .. } => note("a bet refused, too few coins".into()),
                GameEvent::Shaken => note("a shake".into()),
                GameEvent::ShakeRefused => note("a shake refused".into()),
                GameEvent::ZoneAnchored { x, y } => {
                    note(format!("a zone anchored at {}", tile(Vec2::new(x, y))));
                }
                _ => {}
            }
        }
    }

    /// What can be seen without an event.
    fn look(&mut self, world: &World, screen: Screen) {
        let Some(visit) = self.visits.last_mut().filter(|v| v.end == GOING) else {
            return;
        };
        let moved = self.world_tick != Some(world.tick());
        self.world_tick = Some(world.tick());
        if !moved {
            visit.paused += u64::from(screen == Screen::Paused);
            return;
        }
        visit.ticks += 1;
        for (zone, (old, new)) in visit.zones.iter().zip(world.fate().zones()).enumerate() {
            if old != new {
                let at = tile(world.level().zones()[zone].area().center());
                if let ZoneState::Observed(now) = new {
                    visit
                        .fate
                        .push((self.now, format!("the zone at {at} is {now:?}")));
                }
            }
        }
        visit.zones = world.fate().zones().to_vec();
        visit.bets = *world.fate().bets();
        self.waits += u32::from(world.partner_waits() && !self.waiting);
        self.waiting = world.partner_waits();
        let heroes = std::iter::once(world.player()).chain(world.partner());
        for hero in heroes.clone() {
            if !self.heroes.contains(&hero.character()) {
                self.heroes.push(hero.character());
            }
        }
        for (place, hero) in self.places.iter_mut().zip(heroes) {
            *place = Some((hero.character(), hero.feet()));
        }
        // From the nearest hero somebody plays.
        let from = |at: Vec2| {
            let far = world.played().map(|hero| distance(at, hero.center()));
            far.fold(f32::INFINITY, f32::min)
        };
        for (near, cell) in visit.near.iter_mut().zip(world.level().bet_cells()) {
            *near = near.min(from(cell.center()));
        }
        let boss = world.boss().map(|boss| boss.state());
        if let (Some(was), Some(boss)) = (self.boss, world.boss()) {
            // After a feint it winds up for the real one.
            let wound = matches!(was, BossState::WindingUp { .. });
            if !wound && matches!(boss.state(), BossState::WindingUp { .. }) {
                let what = match boss.plan() {
                    Plan::Charge => "charge",
                    Plan::Feint => "feint",
                    Plan::Hold => "hold",
                };
                visit.attacks.push(Attack {
                    at: self.now,
                    what,
                    id: 0,
                    hit: None,
                });
            }
        }
        self.boss = boss;
        if world.level().rules().adaptive {
            for enemy in world.enemies() {
                let now = (enemy.state(), enemy.feet());
                let was = self.jellies.insert(enemy.id(), now);
                let leaps = matches!(was, Some((EnemyState::Crouching { .. }, _)))
                    && enemy.state() == EnemyState::Hopping;
                if leaps && from(enemy.feet()) < NEAR {
                    let what = match enemy.hop() {
                        Hop::Pounce => "pounce",
                        Hop::Long => "long",
                        Hop::High => "high",
                    };
                    visit.hops.push(Attack {
                        at: self.now,
                        what,
                        id: enemy.id(),
                        hit: None,
                    });
                }
            }
        }
    }
}

/// How a visit ends that has not ended.
const GOING: &str = "still there at the end";

pub(super) fn distance(a: Vec2, b: Vec2) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// A place by the map in the level's file: its column and row, from 0.
pub(super) fn tile(at: Vec2) -> String {
    // Feet are on the edge of the row below.
    let (column, row) = (at.x / TILE, (at.y - 1.0) / TILE);
    format!("column {}, row {}", column.floor(), row.floor())
}

fn newly_bet(before: &[BetState; 3], after: &[BetState; 3]) -> Option<Bet> {
    let i = (0..3).find(|i| before[*i] != after[*i])?;
    Some(Bet::ALL[i])
}

/// The attack under way, if it was one, is what hit.
fn blame(
    visit: &mut Visit,
    loss: &Loss,
    boss: Option<BossState>,
    jellies: &BTreeMap<u32, (EnemyState, Vec2)>,
) {
    let attack = match loss.to {
        Some(Foe::BeetleKing | Foe::BatQueen | Foe::SpineKing)
            if matches!(boss, Some(BossState::Attacking { .. })) =>
        {
            visit.attacks.last_mut()
        }
        Some(Foe::Jelly) => {
            let hopping = jellies.iter().filter(|(_, j)| j.0 == EnemyState::Hopping);
            let far = |jelly: &(&u32, &(EnemyState, Vec2))| distance(jelly.1 .1, loss.place);
            let nearest = hopping.min_by(|a, b| far(a).total_cmp(&far(b)));
            let id = nearest.map(|(id, _)| *id);
            visit.hops.iter_mut().rfind(|hop| Some(hop.id) == id)
        }
        _ => None,
    };
    if let Some(attack) = attack {
        attack.hit = Some(loss.at);
    }
}

/// Minutes and seconds.
pub(super) fn clock(ticks: u64) -> String {
    let secs = (ticks as f64 * f64::from(TICK)).round() as u64;
    format!("{}:{:02}", secs / 60, secs % 60)
}
