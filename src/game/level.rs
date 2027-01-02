//! The tile map, and the ASCII format levels are authored in.
//!
//! # Map format
//!
//! One character per tile, one line per row, top row first; every row has
//! the same width. Blank lines before and after the map are ignored.
//!
//! | char | meaning |
//! |------|---------|
//! | `.`  | air |
//! | `#`  | ground (solid) |
//! | `B`  | brick block (solid) |
//! | `=`  | one-way platform: land on it from above; pass through it from below and from the sides |
//! | `^`  | spikes: not solid; touching the lower half of the tile hurts |
//! | `o`  | a coin, centred in the tile (the tile itself is air) |
//! | `P`  | player start: feet on the bottom of this tile (exactly one) |
//! | `C`  | checkpoint flag, its base on the bottom of this tile |
//! | `G`  | goal flag, its base on the bottom of this tile (exactly one in a playable level) |
//! | `w`  | walker enemy, standing on the bottom of this tile |
//! | `h`  | hopper enemy, standing on the bottom of this tile |
//! | `b`  | bat: flies back and forth in waves around this tile |
//! | `s`  | hedgehog: walks; cannot be stomped |
//! | `i`  | ice (solid, slippery) |
//! | `~`  | spring (solid): throws up whoever touches its top |
//! | `X`  | cracked block (solid, until Nico slams down on it) |
//! | `_`  | plate: opens every gate while Nico stands on it; needs a floor under it |
//! | `H`  | gate (solid while closed): cells above one another are one gate |
//! | `-`  | moving platform, one per run: glides along its row ([`super::platform`]) |
//! | `|`  | moving platform, one per run: glides up and down |
//! | `%`  | false wall: looks like ground, but anyone can walk through it |
//! | `S`  | secret exit flag, its base on the bottom of this tile (at most one) |
//! | `K`  | boss: the beetle king |
//! | `V`  | boss: the bat queen |
//! | `Z`  | boss: the hedgehog king |
//!
//! A boss fights between the walls or edges around it ([`super::boss`]), and
//! the goal stays locked until it is beaten. At most one per level.
//!
//! Outside the map, columns left of the first and right of the last are
//! solid walls (the level's boundaries, at every height); rows above the top
//! are open air; below the bottom row is a bottomless pit.

use std::fmt;

use super::boss::BossKind;
use super::enemy::EnemyKind;
use super::physics::{Aabb, Vec2};
use super::platform::{Axis, Platform, PLATFORM_REACH};

/// The side of a square tile, in pixels.
pub const TILE: f32 = 32.0;

/// The level the single-level game plays ([`super::Game::new`]): world 1-2.
pub const LEVEL1: &str = include_str!("../../worlds/1-meadow/2.txt");

/// What fills one cell of the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tile {
    #[default]
    Air,
    /// Solid ground. Draw it with a grass edge when the tile above is not solid.
    Ground,
    /// A solid brick block.
    Brick,
    /// A thin platform that can only be landed on from above.
    OneWay,
    /// A spike strip sitting on the bottom half of the cell. Not solid.
    Spikes,
    /// Solid and slippery.
    Ice,
    /// Solid, and throws up a player who touches its top.
    Spring,
    /// Solid until a slam comes down on it.
    Cracked,
    /// Opens the gates while Nico stands on it. Not solid.
    Plate,
    /// Solid.
    Gate,
    /// A gate while it is open.
    GateOpen,
    /// A false wall: draw it as ground, but it stops nobody.
    Hidden,
}

impl Tile {
    /// Blocks movement from every side.
    pub fn is_solid(self) -> bool {
        matches!(
            self,
            Tile::Ground | Tile::Brick | Tile::Ice | Tile::Spring | Tile::Cracked | Tile::Gate
        )
    }

    /// Looks solid: a solid tile, or a false wall.
    pub fn looks_solid(self) -> bool {
        self.is_solid() || self == Tile::Hidden
    }

    pub fn is_one_way(self) -> bool {
        self == Tile::OneWay
    }

    /// Something can stand on top of it.
    pub fn supports(self) -> bool {
        self.is_solid() || self.is_one_way()
    }
}

/// A tile coordinate: column `x`, row `y` (row 0 at the top).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The centre of the cell, in pixels.
    pub fn center(self) -> Vec2 {
        Vec2::new((self.x as f32 + 0.5) * TILE, (self.y as f32 + 0.5) * TILE)
    }

    /// The middle of the cell's bottom edge, in pixels: where something
    /// placed in this cell stands.
    pub fn floor(self) -> Vec2 {
        Vec2::new((self.x as f32 + 0.5) * TILE, (self.y + 1) as f32 * TILE)
    }
}

/// An enemy placed in the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpawn {
    pub kind: EnemyKind,
    pub cell: Cell,
}

/// A boss placed in the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossSpawn {
    pub kind: BossKind,
    pub cell: Cell,
}

/// What a world looks and sounds like.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Meadow,
    Cave,
    Glacier,
}

/// A level's settings beyond its map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    /// The level timer, in seconds.
    pub time_secs: u32,
    /// Multiplies how fast enemies walk and fly.
    pub enemy_speed: f32,
    pub theme: Theme,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            time_secs: super::world::TIME_LIMIT_SECS,
            enemy_speed: 1.0,
            theme: Theme::default(),
        }
    }
}

/// Why a map was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevelError {
    Empty,
    Ragged {
        row: usize,
        expected: usize,
        found: usize,
    },
    UnknownTile {
        row: usize,
        col: usize,
        ch: char,
    },
    NoPlayerStart,
    MultiplePlayerStarts,
    MultipleGoals,
    MultipleSecrets,
    MultipleBosses,
    NoGoal,
    NoCheckpoint,
    /// A spawn with nothing to stand on.
    Unsupported {
        what: &'static str,
        cell: Cell,
    },
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LevelError::Empty => write!(f, "the map is empty"),
            LevelError::Ragged {
                row,
                expected,
                found,
            } => write!(f, "row {row} is {found} tiles wide, expected {expected}"),
            LevelError::UnknownTile { row, col, ch } => {
                write!(f, "unknown tile {ch:?} at row {row}, column {col}")
            }
            LevelError::NoPlayerStart => write!(f, "no player start `P`"),
            LevelError::MultiplePlayerStarts => write!(f, "more than one player start `P`"),
            LevelError::MultipleGoals => write!(f, "more than one goal `G`"),
            LevelError::MultipleSecrets => write!(f, "more than one secret exit `S`"),
            LevelError::MultipleBosses => write!(f, "more than one boss"),
            LevelError::NoGoal => write!(f, "no goal `G`"),
            LevelError::NoCheckpoint => write!(f, "no checkpoint `C`"),
            LevelError::Unsupported { what, cell } => write!(
                f,
                "{what} at column {}, row {} has no ground under it",
                cell.x, cell.y
            ),
        }
    }
}

impl std::error::Error for LevelError {}

/// Cells above one another that open and close together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate {
    /// The highest cell.
    pub top: Cell,
    /// Cells high.
    pub height: i32,
}

impl Gate {
    pub fn aabb(&self) -> Aabb {
        let (x, y) = (self.top.x as f32 * TILE, self.top.y as f32 * TILE);
        Aabb::new(x, y, TILE, self.height as f32 * TILE)
    }
}

/// A parsed level: the tiles plus where everything starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    width: i32,
    height: i32,
    tiles: Vec<Tile>,
    player_start: Cell,
    coins: Vec<Cell>,
    checkpoints: Vec<Cell>,
    goal: Option<Cell>,
    secret: Option<Cell>,
    enemies: Vec<EnemySpawn>,
    boss: Option<BossSpawn>,
    platforms: Vec<Platform>,
    gates: Vec<Gate>,
    rules: Rules,
}

impl Level {
    /// The level shipped with the game.
    pub fn level1() -> Level {
        // Validated by `level1_map_is_valid` and the end-to-end tests.
        Level::parse(LEVEL1).expect("worlds/1-meadow/2.txt is a valid map")
    }

    /// Parses a map in the [map format](self). Checks the shape and the
    /// characters, and that there is exactly one `P` and at most one `G`;
    /// [`Level::validate`] checks the rest of what a playable level needs.
    pub fn parse(src: &str) -> Result<Level, LevelError> {
        let lines: Vec<&str> = src.lines().collect();
        let first = lines
            .iter()
            .position(|l| !l.trim().is_empty())
            .ok_or(LevelError::Empty)?;
        let last = lines
            .iter()
            .rposition(|l| !l.trim().is_empty())
            .unwrap_or(first);
        let rows = &lines[first..=last];
        let width = rows[0].chars().count();

        let mut tiles = Vec::with_capacity(width * rows.len());
        let mut player_start = None;
        let mut coins = Vec::new();
        let mut checkpoints = Vec::new();
        let mut goal = None;
        let mut secret = None;
        let mut boss = None;
        let mut enemies = Vec::new();
        let mut platforms: Vec<Platform> = Vec::new();
        let mut gates: Vec<Gate> = Vec::new();

        for (ty, row) in rows.iter().enumerate() {
            let found = row.chars().count();
            if found != width {
                return Err(LevelError::Ragged {
                    row: ty,
                    expected: width,
                    found,
                });
            }
            for (tx, ch) in row.chars().enumerate() {
                let cell = Cell::new(tx as i32, ty as i32);
                let tile = match ch {
                    '.' => Tile::Air,
                    '#' => Tile::Ground,
                    'B' => Tile::Brick,
                    '=' => Tile::OneWay,
                    '^' => Tile::Spikes,
                    'i' => Tile::Ice,
                    '~' => Tile::Spring,
                    'X' => Tile::Cracked,
                    '%' => Tile::Hidden,
                    '_' => Tile::Plate,
                    'H' => {
                        let above =
                            |g: &&mut Gate| g.top.x == cell.x && g.top.y + g.height == cell.y;
                        match gates.iter_mut().find(above) {
                            Some(gate) => gate.height += 1,
                            None => gates.push(Gate {
                                top: cell,
                                height: 1,
                            }),
                        }
                        Tile::Gate
                    }
                    'o' => {
                        coins.push(cell);
                        Tile::Air
                    }
                    'P' => {
                        if player_start.replace(cell).is_some() {
                            return Err(LevelError::MultiplePlayerStarts);
                        }
                        Tile::Air
                    }
                    'C' => {
                        checkpoints.push(cell);
                        Tile::Air
                    }
                    'G' => {
                        if goal.replace(cell).is_some() {
                            return Err(LevelError::MultipleGoals);
                        }
                        Tile::Air
                    }
                    'S' => {
                        if secret.replace(cell).is_some() {
                            return Err(LevelError::MultipleSecrets);
                        }
                        Tile::Air
                    }
                    'K' | 'V' | 'Z' => {
                        let kind = match ch {
                            'K' => BossKind::Beetle,
                            'V' => BossKind::Bat,
                            _ => BossKind::Hedgehog,
                        };
                        if boss.replace(BossSpawn { kind, cell }).is_some() {
                            return Err(LevelError::MultipleBosses);
                        }
                        Tile::Air
                    }
                    'w' | 'h' | 'b' | 's' => {
                        let kind = match ch {
                            'w' => EnemyKind::Walker,
                            'h' => EnemyKind::Hopper,
                            'b' => EnemyKind::Bat,
                            _ => EnemyKind::Hedgehog,
                        };
                        enemies.push(EnemySpawn { kind, cell });
                        Tile::Air
                    }
                    '-' | '|' => {
                        let axis = match ch {
                            '-' => Axis::Horizontal,
                            _ => Axis::Vertical,
                        };
                        // The next cell of a run makes its platform wider.
                        match platforms.last_mut() {
                            Some(p)
                                if p.axis == axis
                                    && p.cell.y == cell.y
                                    && p.cell.x + p.width == cell.x =>
                            {
                                p.width += 1
                            }
                            _ => platforms.push(Platform {
                                cell,
                                width: 1,
                                axis,
                                before: 0,
                                after: 0,
                            }),
                        }
                        Tile::Air
                    }
                    other => {
                        return Err(LevelError::UnknownTile {
                            row: ty,
                            col: tx,
                            ch: other,
                        })
                    }
                };
                tiles.push(tile);
            }
        }
        if width == 0 {
            return Err(LevelError::Empty);
        }
        let mut level = Level {
            width: width as i32,
            height: rows.len() as i32,
            tiles,
            player_start: player_start.ok_or(LevelError::NoPlayerStart)?,
            coins,
            checkpoints,
            goal,
            secret,
            enemies,
            boss,
            platforms: Vec::new(),
            gates,
            rules: Rules::default(),
        };
        for p in &mut platforms {
            p.before = level.way(p, -1);
            p.after = level.way(p, 1);
        }
        level.platforms = platforms;
        Ok(level)
    }

    /// How many tiles `platform` can go backward (-1) or forward (1) through air.
    fn way(&self, platform: &Platform, sign: i32) -> i32 {
        let Platform { cell, width, .. } = *platform;
        let free = |x: i32, y: i32| {
            (0..self.width).contains(&x)
                && (0..self.height).contains(&y)
                && self.tile(x, y) == Tile::Air
        };
        (1..=PLATFORM_REACH)
            .take_while(|n| match platform.axis {
                Axis::Horizontal if sign > 0 => free(cell.x + width - 1 + n, cell.y),
                Axis::Horizontal => free(cell.x - n, cell.y),
                Axis::Vertical => (0..width).all(|i| free(cell.x + i, cell.y + sign * n)),
            })
            .count() as i32
    }

    /// Checks what a playable level needs beyond [`Level::parse`]: a goal, at
    /// least one checkpoint, and ground under every spawn. The player start,
    /// checkpoints and goal must stand directly on something; an enemy may be
    /// placed above the ground it falls onto, but not above a pit or spikes.
    pub fn validate(&self) -> Result<(), LevelError> {
        let goal = self.goal.ok_or(LevelError::NoGoal)?;
        if self.checkpoints.is_empty() {
            return Err(LevelError::NoCheckpoint);
        }
        let standing = |what: &'static str, cell: Cell| {
            // A gate is no floor: it opens.
            let floor = self.tile(cell.x, cell.y + 1);
            if floor.supports() && floor != Tile::Gate {
                Ok(())
            } else {
                Err(LevelError::Unsupported { what, cell })
            }
        };
        standing("the player start", self.player_start)?;
        for &c in &self.checkpoints {
            standing("a checkpoint", c)?;
        }
        standing("the goal", goal)?;
        if let Some(secret) = self.secret {
            standing("the secret exit", secret)?;
        }
        let cells = (0..self.height).flat_map(|y| (0..self.width).map(move |x| Cell::new(x, y)));
        for plate in cells.filter(|c| self.tile(c.x, c.y) == Tile::Plate) {
            standing("a plate", plate)?;
            // Nobody stands still on a spring.
            if self.tile(plate.x, plate.y + 1) == Tile::Spring {
                return Err(LevelError::Unsupported {
                    what: "a plate",
                    cell: plate,
                });
            }
        }
        if let Some(boss) = self.boss {
            standing("the boss", boss.cell)?;
        }
        for e in self.enemies.iter().filter(|e| e.kind != EnemyKind::Bat) {
            let below = (e.cell.y + 1..self.height)
                .map(|ty| self.tile(e.cell.x, ty))
                .find(|t| !matches!(t, Tile::Air | Tile::Plate));
            if !below.is_some_and(Tile::supports) {
                return Err(LevelError::Unsupported {
                    what: "an enemy",
                    cell: e.cell,
                });
            }
        }
        Ok(())
    }

    /// Takes the cracked block at `cell` away.
    pub(crate) fn break_block(&mut self, cell: Cell) {
        debug_assert_eq!(self.tile(cell.x, cell.y), Tile::Cracked);
        self.tiles[(cell.y * self.width + cell.x) as usize] = Tile::Air;
    }

    /// Puts back a block that [`Level::break_block`] took away.
    pub(crate) fn restore_block(&mut self, cell: Cell) {
        self.tiles[(cell.y * self.width + cell.x) as usize] = Tile::Cracked;
    }

    /// The gates, in reading order of their tops.
    pub fn gates(&self) -> &[Gate] {
        &self.gates
    }

    /// Opens or closes every gate.
    pub(crate) fn set_gates(&mut self, open: bool) {
        let tile = if open { Tile::GateOpen } else { Tile::Gate };
        for Gate { top, height } in &self.gates {
            for y in top.y..top.y + height {
                self.tiles[(y * self.width + top.x) as usize] = tile;
            }
        }
    }

    /// Width in tiles.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Height in tiles.
    pub fn height(&self) -> i32 {
        self.height
    }

    /// Width in pixels.
    pub fn width_px(&self) -> f32 {
        self.width as f32 * TILE
    }

    /// Height in pixels.
    pub fn height_px(&self) -> f32 {
        self.height as f32 * TILE
    }

    /// The tile at column `tx`, row `ty`; [`Tile::Air`] outside the map.
    /// This is what to draw. For collision use [`Level::is_solid`], which
    /// also counts the side boundaries.
    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        if tx < 0 || ty < 0 || tx >= self.width || ty >= self.height {
            return Tile::Air;
        }
        self.tiles[(ty * self.width + tx) as usize]
    }

    /// Blocks movement: a solid tile, or anywhere beyond the left and right
    /// edges of the map (at any height).
    pub fn is_solid(&self, tx: i32, ty: i32) -> bool {
        tx < 0 || tx >= self.width || self.tile(tx, ty).is_solid()
    }

    /// Something can stand on top of this cell.
    pub fn supports(&self, tx: i32, ty: i32) -> bool {
        self.is_solid(tx, ty) || self.tile(tx, ty).is_one_way()
    }

    pub fn player_start(&self) -> Cell {
        self.player_start
    }

    pub fn coin_cells(&self) -> &[Cell] {
        &self.coins
    }

    pub fn checkpoint_cells(&self) -> &[Cell] {
        &self.checkpoints
    }

    pub fn goal_cell(&self) -> Option<Cell> {
        self.goal
    }

    pub fn secret_cell(&self) -> Option<Cell> {
        self.secret
    }

    /// The moving platforms and their paths.
    pub fn platforms(&self) -> &[Platform] {
        &self.platforms
    }

    pub fn boss_spawn(&self) -> Option<BossSpawn> {
        self.boss
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The same map under other rules.
    pub fn with_rules(self, rules: Rules) -> Level {
        Level { rules, ..self }
    }

    pub fn enemy_spawns(&self) -> &[EnemySpawn] {
        &self.enemies
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tiles_and_spawns() {
        let lv = Level::parse("\n..o.G\nPw=^h\n##BB#\n\n").unwrap();
        assert_eq!((lv.width(), lv.height()), (5, 3));
        assert_eq!(lv.width_px(), 5.0 * TILE);
        assert_eq!(lv.tile(0, 2), Tile::Ground);
        assert_eq!(lv.tile(2, 2), Tile::Brick);
        assert_eq!(lv.tile(2, 1), Tile::OneWay);
        assert_eq!(lv.tile(3, 1), Tile::Spikes);
        assert_eq!(lv.tile(2, 0), Tile::Air, "a coin leaves air behind");
        assert_eq!(lv.player_start(), Cell::new(0, 1));
        assert_eq!(lv.coin_cells(), &[Cell::new(2, 0)]);
        assert_eq!(lv.goal_cell(), Some(Cell::new(4, 0)));
        assert_eq!(
            lv.enemy_spawns(),
            &[
                EnemySpawn {
                    kind: EnemyKind::Walker,
                    cell: Cell::new(1, 1)
                },
                EnemySpawn {
                    kind: EnemyKind::Hopper,
                    cell: Cell::new(4, 1)
                },
            ]
        );
    }

    #[test]
    fn crlf_maps_parse() {
        let lv = Level::parse("P.\r\n##\r\n").unwrap();
        assert_eq!((lv.width(), lv.height()), (2, 2));
    }

    #[test]
    fn outside_the_map() {
        let lv = Level::parse("P.\n##").unwrap();
        assert!(lv.is_solid(-1, 0) && lv.is_solid(2, 0), "side walls");
        assert!(lv.is_solid(-1, -50), "side walls go all the way up");
        assert!(!lv.is_solid(0, -1), "open sky");
        assert!(!lv.is_solid(0, 2), "bottomless pit");
        assert_eq!(lv.tile(-1, 0), Tile::Air, "nothing to draw outside");
    }

    #[test]
    fn rejects_bad_maps() {
        assert_eq!(Level::parse("\n \n"), Err(LevelError::Empty));
        assert_eq!(
            Level::parse("P..\n##"),
            Err(LevelError::Ragged {
                row: 1,
                expected: 3,
                found: 2
            })
        );
        assert_eq!(
            Level::parse("P.x\n###"),
            Err(LevelError::UnknownTile {
                row: 0,
                col: 2,
                ch: 'x'
            })
        );
        assert_eq!(Level::parse("...\n###"), Err(LevelError::NoPlayerStart));
        assert_eq!(
            Level::parse("P.P\n###"),
            Err(LevelError::MultiplePlayerStarts)
        );
        assert_eq!(Level::parse("PGG\n###"), Err(LevelError::MultipleGoals));
    }

    #[test]
    fn validate_requires_goal_checkpoint_and_ground() {
        assert_eq!(
            Level::parse("PC.\n###").unwrap().validate(),
            Err(LevelError::NoGoal)
        );
        assert_eq!(
            Level::parse("P.G\n###").unwrap().validate(),
            Err(LevelError::NoCheckpoint)
        );
        assert!(Level::parse("PCG\n###").unwrap().validate().is_ok());
        assert_eq!(
            Level::parse("PCG\n#.#").unwrap().validate(),
            Err(LevelError::Unsupported {
                what: "a checkpoint",
                cell: Cell::new(1, 0)
            })
        );
        // An enemy may be dropped from above onto ground, not over a pit...
        assert!(Level::parse(".w...\nP..CG\n#####")
            .unwrap()
            .validate()
            .is_ok());
        assert_eq!(
            Level::parse(".w...\nP..CG\n#.###").unwrap().validate(),
            Err(LevelError::Unsupported {
                what: "an enemy",
                cell: Cell::new(1, 0)
            })
        );
        // ...nor onto spikes.
        assert!(Level::parse(".h...\nP^.CG\n#####")
            .unwrap()
            .validate()
            .is_err());
    }
}
