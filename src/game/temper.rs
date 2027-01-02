//! Tempers: what sort of beetle or hedgehog this one is. A temper is for life, shows
//! over the head, and uses nothing but what the creature could do anyway: turn round, and
//! walk slower or faster.
//!
//! A walker makes up its mind twice a second, from what it can see. Only levels that are
//! `adaptive` have tempers.

use super::chance::{Stream, Table};
use super::enemy::EnemyKind;
use super::level::{Level, TILE};
use super::physics::{tile_coord, Vec2};

/// Steps between two decisions (0.5 s).
pub const THINK_TICKS: u64 = 60;
/// How far a walker sees along its floor, px.
pub const WALKER_SIGHT: f32 = 8.0 * TILE;
/// How far above or below itself it looks, px.
const SAME_FLOOR: f32 = 2.5 * TILE;
/// How far a guardian strays from its post, px.
pub const POST: f32 = 2.0 * TILE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Temper {
    /// Comes for whoever it sees.
    Hunter,
    /// Keeps to its post.
    Guardian,
    /// Keeps to the nearest coin.
    Collector,
    /// Draws its pace again and again.
    Gambler,
    /// Walks the way you walk.
    Mimic,
}

impl Temper {
    /// The tempers of a walker.
    pub const WALKERS: [Temper; 5] = [
        Temper::Hunter,
        Temper::Guardian,
        Temper::Collector,
        Temper::Gambler,
        Temper::Mimic,
    ];

    /// That of creature number `id` in a world of this `seed`: the same after a lost life.
    pub(crate) fn of(kind: EnemyKind, id: u32, seed: u64) -> Option<Temper> {
        match kind {
            EnemyKind::Walker | EnemyKind::Hedgehog => {
                let mut stream = Stream::new(seed ^ ((u64::from(id) + 1) << 32));
                Some(Temper::WALKERS[stream.below(5) as usize])
            }
            // A bat has its beat in the air. A jelly is eager or wary: see `habits::hops`.
            EnemyKind::Bat | EnemyKind::Hopper => None,
        }
    }
}

/// What a walker knows when it makes up its mind.
pub(crate) struct Scene<'a> {
    pub level: &'a Level,
    /// The nearest hero as they were before this step, whose keys nobody has seen: their
    /// centre, and the way they walk (-1, 0 or 1).
    pub hero: Vec2,
    pub hero_walks: f32,
    /// The coins still there.
    pub coins: &'a [super::world::Coin],
}

/// What a walker of this temper, whose centre is `at` and whose post is at `home`, wants:
/// the side to turn to (-1 or 1; 0 is as it goes), and its pace.
pub(crate) fn wants(
    temper: Temper,
    at: Vec2,
    home: f32,
    scene: &Scene,
    stream: &mut Stream,
) -> (f32, f32) {
    let sees = |to: Vec2| {
        let near = (to.x - at.x).abs() <= WALKER_SIGHT && (to.y - at.y).abs() <= SAME_FLOOR;
        let (left, right) = (tile_coord(at.x.min(to.x)), tile_coord(at.x.max(to.x)));
        let (eyes, there) = (tile_coord(at.y), tile_coord(to.y));
        // Its floor goes on and nothing solid is on the way, then up or down to them.
        let way = |x| !scene.level.is_solid(x, eyes) && scene.level.supports(x, eyes + 1);
        let mut over = eyes.min(there)..=eyes.max(there);
        near && (left..=right).all(way) && !over.any(|y| scene.level.is_solid(tile_coord(to.x), y))
    };
    let side = |x: f32| {
        if (x - at.x).abs() < 8.0 {
            0.0
        } else {
            (x - at.x).signum()
        }
    };
    match temper {
        Temper::Hunter if sees(scene.hero) => (side(scene.hero.x), 1.0),
        Temper::Mimic if sees(scene.hero) => (scene.hero_walks, 1.0),
        Temper::Guardian if (home - at.x).abs() > POST => (side(home), 1.0),
        Temper::Collector => {
            let coins = scene.coins.iter().filter(|coin| !coin.collected());
            let nearest = coins
                .map(|coin| coin.center())
                .filter(|coin| sees(*coin))
                .min_by(|a, b| (a.x - at.x).abs().total_cmp(&(b.x - at.x).abs()));
            (nearest.map_or(0.0, |coin| side(coin.x)), 1.0)
        }
        Temper::Gambler => {
            let paces = Table::new(vec![(0.5, 1), (1.0, 1), (1.75, 1)]).expect("good weights");
            (0.0, paces.draw(stream))
        }
        _ => (0.0, 1.0),
    }
}
