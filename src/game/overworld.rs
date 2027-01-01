//! A world's map: the places to stand and the paths drawn between them.
//!
//! # Map format
//!
//! One character per cell, every row the same width, blank lines around it
//! ignored.
//!
//! | char | meaning |
//! |------|---------|
//! | `1`-`9` | a level, listed under the same number in `world.toml` |
//! | `*`  | the star level, listed as `star` |
//! | `<`  | where the hero arrives; also the way back to the previous world |
//! | `>`  | the way to the next world |
//! | `-` `\|` `+` | a path: straight, straight, corner |
//! | `:`  | a path that only a secret exit opens (any cell of it will do) |
//! | `.`  | nothing |
//! | `t` `m` `w` | scenery: a tree, a mountain, water (each theme draws its own) |
//!
//! A path joins exactly two places. Each of its cells touches exactly two
//! others along it, so paths cannot fork or run side by side.

use std::fmt;

use super::level::Cell;

/// The level id of the star (`*`).
pub const STAR: &str = "star";

/// A direction on the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ];

    fn step(self, c: Cell) -> Cell {
        match self {
            Direction::Left => Cell::new(c.x - 1, c.y),
            Direction::Right => Cell::new(c.x + 1, c.y),
            Direction::Up => Cell::new(c.x, c.y - 1),
            Direction::Down => Cell::new(c.x, c.y + 1),
        }
    }
}

/// What a place on the map is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// Where the hero arrives.
    Start,
    /// The way to the next world.
    Exit,
    /// The level with this id (`"1"`, `"star"`).
    Level(String),
}

/// A place on the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub cell: Cell,
}

/// A path between two nodes (indices into [`Overworld::nodes`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub ends: [usize; 2],
    /// Every cell from the first end to the second, both included.
    pub cells: Vec<Cell>,
    /// Opened by a secret exit, not by clearing a level.
    pub secret: bool,
}

/// Why a map was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverworldError {
    Empty,
    Ragged {
        row: usize,
    },
    Unknown {
        ch: char,
        cell: Cell,
    },
    Duplicate {
        ch: char,
    },
    NoStart,
    /// A path cell that does not touch exactly two others.
    BadPath {
        cell: Cell,
    },
    /// A node no path leads to.
    Alone {
        cell: Cell,
    },
}

impl fmt::Display for OverworldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let at = |c: &Cell| format!("column {}, row {}", c.x, c.y);
        match self {
            OverworldError::Empty => write!(f, "the map is empty"),
            OverworldError::Ragged { row } => {
                write!(f, "row {row} is not as wide as the first")
            }
            OverworldError::Unknown { ch, cell } => {
                write!(f, "unknown character {ch:?} at {}", at(cell))
            }
            OverworldError::Duplicate { ch } => write!(f, "more than one {ch:?}"),
            OverworldError::NoStart => write!(f, "no start `<`"),
            OverworldError::BadPath { cell } => write!(
                f,
                "the path at {} must touch exactly two other cells of the path",
                at(cell)
            ),
            OverworldError::Alone { cell } => {
                write!(f, "no path leads to the place at {}", at(cell))
            }
        }
    }
}

impl std::error::Error for OverworldError {}

/// A parsed map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overworld {
    width: i32,
    height: i32,
    cells: Vec<char>,
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

fn is_path(ch: char) -> bool {
    matches!(ch, '-' | '|' | '+' | ':')
}

impl Overworld {
    /// Parses a map in the [map format](self) and follows its paths.
    pub fn parse(src: &str) -> Result<Overworld, OverworldError> {
        let rows: Vec<&str> = src
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty())
            .collect();
        let width = rows.first().ok_or(OverworldError::Empty)?.chars().count();
        let mut map = Overworld {
            width: width as i32,
            height: rows.len() as i32,
            cells: Vec::with_capacity(width * rows.len()),
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        for (row, line) in rows.iter().enumerate() {
            if line.chars().count() != width {
                return Err(OverworldError::Ragged { row });
            }
            for (col, ch) in line.chars().enumerate() {
                let cell = Cell::new(col as i32, row as i32);
                let kind = match ch {
                    '<' => Some(NodeKind::Start),
                    '>' => Some(NodeKind::Exit),
                    '*' => Some(NodeKind::Level(STAR.to_owned())),
                    '1'..='9' => Some(NodeKind::Level(ch.to_string())),
                    '.' | 't' | 'm' | 'w' => None,
                    _ if is_path(ch) => None,
                    _ => return Err(OverworldError::Unknown { ch, cell }),
                };
                if let Some(kind) = kind {
                    if map.nodes.iter().any(|n| n.kind == kind) {
                        return Err(OverworldError::Duplicate { ch });
                    }
                    map.nodes.push(Node { kind, cell });
                }
                map.cells.push(ch);
            }
        }
        if map.find(&NodeKind::Start).is_none() {
            return Err(OverworldError::NoStart);
        }
        map.trace_paths()?;
        for (i, node) in map.nodes.iter().enumerate() {
            if !map.edges.iter().any(|e| e.ends.contains(&i)) {
                return Err(OverworldError::Alone { cell: node.cell });
            }
        }
        Ok(map)
    }

    fn trace_paths(&mut self) -> Result<(), OverworldError> {
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = Cell::new(x, y);
                let on_path =
                    |c: &Cell| is_path(self.at(*c)) || self.nodes.iter().any(|n| n.cell == *c);
                let links = Direction::ALL
                    .iter()
                    .map(|d| d.step(cell))
                    .filter(on_path)
                    .count();
                if is_path(self.at(cell)) && links != 2 {
                    return Err(OverworldError::BadPath { cell });
                }
            }
        }
        let mut edges: Vec<Edge> = Vec::new();
        for (from, node) in self.nodes.iter().enumerate() {
            for dir in Direction::ALL {
                let mut cells = vec![node.cell];
                let mut here = dir.step(node.cell);
                if !is_path(self.at(here)) {
                    continue;
                }
                let to = loop {
                    let back = cells[cells.len() - 1];
                    cells.push(here);
                    if let Some(to) = self.nodes.iter().position(|n| n.cell == here) {
                        break to;
                    }
                    // Exactly two links were checked: one is where we came from.
                    here = Direction::ALL
                        .iter()
                        .map(|d| d.step(here))
                        .find(|c| {
                            *c != back
                                && (is_path(self.at(*c)) || self.nodes.iter().any(|n| n.cell == *c))
                        })
                        .ok_or(OverworldError::BadPath { cell: here })?;
                };
                let mut reversed = cells.clone();
                reversed.reverse();
                if !edges.iter().any(|e| e.cells == reversed) {
                    edges.push(Edge {
                        ends: [from, to],
                        secret: cells.iter().any(|c| self.at(*c) == ':'),
                        cells,
                    });
                }
            }
        }
        self.edges = edges;
        Ok(())
    }

    /// The map's character at `c`; `.` outside it.
    pub fn at(&self, c: Cell) -> char {
        if c.x < 0 || c.y < 0 || c.x >= self.width || c.y >= self.height {
            return '.';
        }
        self.cells[(c.y * self.width + c.x) as usize]
    }

    /// Width in cells.
    pub fn width(&self) -> i32 {
        self.width
    }

    /// Height in cells.
    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The index of the node of this kind.
    pub fn find(&self, kind: &NodeKind) -> Option<usize> {
        self.nodes.iter().position(|n| n.kind == *kind)
    }

    /// The path that leaves `node` in `dir`, and whether it is walked from its
    /// second end.
    pub fn path_from(&self, node: usize, dir: Direction) -> Option<(usize, bool)> {
        let next = dir.step(self.nodes.get(node)?.cell);
        self.edges.iter().enumerate().find_map(|(i, e)| {
            let n = e.cells.len();
            if e.ends[0] == node && e.cells[1] == next {
                Some((i, false))
            } else if e.ends[1] == node && e.cells[n - 2] == next {
                Some((i, true))
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_drawn_paths() {
        let map = Overworld::parse(
            "
.....*--+
.....:..|
<-1--2..|
..t..|..|
.....3-->
",
        )
        .unwrap();
        let level = |id: &str| map.find(&NodeKind::Level(id.into())).unwrap();
        let (start, exit) = (
            map.find(&NodeKind::Start).unwrap(),
            map.find(&NodeKind::Exit).unwrap(),
        );
        let joins = |a: usize, b: usize| {
            map.edges()
                .iter()
                .find(|e| e.ends == [a, b] || e.ends == [b, a])
        };
        assert_eq!(map.edges().len(), 6);
        assert!(!joins(start, level("1")).unwrap().secret);
        assert!(joins(level("2"), level(STAR)).unwrap().secret);
        assert!(!joins(level(STAR), exit).unwrap().secret);
        assert_eq!(joins(level("3"), exit).unwrap().cells.len(), 4);

        let (e, reversed) = map.path_from(level("2"), Direction::Left).unwrap();
        let edge = &map.edges()[e];
        assert_eq!(edge.ends[usize::from(!reversed)], level("1"));
        assert_eq!(map.path_from(start, Direction::Left), None);
    }

    #[test]
    fn says_what_is_wrong() {
        let err = |src: &str| Overworld::parse(src).unwrap_err();
        assert_eq!(err("\n\n"), OverworldError::Empty);
        assert_eq!(err("<-1\n<"), OverworldError::Ragged { row: 1 });
        assert_eq!(err("1-2"), OverworldError::NoStart);
        assert_eq!(err("<-1-1"), OverworldError::Duplicate { ch: '1' });
        assert!(matches!(
            err("<-1-?"),
            OverworldError::Unknown { ch: '?', .. }
        ));
        assert!(matches!(err("<-1-"), OverworldError::BadPath { .. }));
        assert_eq!(
            err("<-1.2"),
            OverworldError::Alone {
                cell: Cell::new(4, 0)
            }
        );
    }
}
