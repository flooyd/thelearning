//! The dungeon: rooms loaded from `content/floors/*.toml` as ASCII maps.
//! Map legend and authoring guide: `.claude/skills/add-room/SKILL.md`.

pub mod graph;

use serde::Deserialize;
use std::collections::BTreeMap;

pub const TILE: f32 = 64.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Void,
    Floor,
    Wall,
    /// Wall with a torch mounted on it.
    Torch,
    /// Puzzle terminal; index into `Room::terminals`.
    Terminal(usize),
    /// Exit door: opens when every terminal in the room is solved (and the
    /// room's boss, if any, is beaten).
    Door,
    /// Where the room's boss stands. Blocks the way until beaten (then the
    /// boss steps aside).
    Boss,
    /// Pressure plate `_`: pressed while Ferris (or his clone) stands on it.
    Plate,
    /// Bars `=`: open while every plate in the room is pressed.
    Bars,
    /// The relic's pedestal `&`: Ferris can borrow the relic (Borrow).
    Pedestal,
    /// A golden seal `%`: passable while Ferris holds the borrowed relic.
    Seal,
    /// Treasure chest `$`: bonus XP, opened once.
    Chest,
    /// The way back `<`: always open; leads to the room this one is
    /// reached from (see `graph`).
    Back,
    /// A side passage (map letters other than `D` and `B`, see `[exits]`);
    /// index into `Room::exits`. Always open: side rooms are optional.
    Exit(usize),
}

/// Which of a room's barriers are open right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Gates {
    /// The exit door (and the boss tile).
    pub door: bool,
    /// Bars (`=`): all plates pressed.
    pub bars: bool,
    /// Seals (`%`): the relic is borrowed.
    pub seal: bool,
}

impl Gates {
    pub const OPEN: Gates = Gates {
        door: true,
        bars: true,
        seal: true,
    };
}

impl Tile {
    pub fn solid(self, g: Gates) -> bool {
        match self {
            Tile::Floor | Tile::Plate | Tile::Back | Tile::Exit(_) => false,
            Tile::Door | Tile::Boss => !g.door,
            Tile::Bars => !g.bars,
            Tile::Seal => !g.seal,
            _ => true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Terminal {
    pub puzzle_id: String,
    pub gx: i32,
    pub gy: i32,
}

/// A side passage to an optional room.
#[derive(Debug, Clone)]
pub struct Exit {
    pub to: String,
    pub gx: i32,
    pub gy: i32,
}

#[derive(Debug, Clone)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    pub spawn: (i32, i32),
    pub terminals: Vec<Terminal>,
    /// Room id the door leads to; `None` = the end of the floor.
    pub next: Option<String>,
    /// The boss in this room (map char `B`), if any.
    pub boss: Option<BossSpot>,
    /// Pressure plates (`_`), the relic pedestal (`&`) and chests (`$`).
    pub plates: Vec<(i32, i32)>,
    pub pedestal: Option<(i32, i32)>,
    pub chests: Vec<(i32, i32)>,
    /// Where bugs (`!`) start roaming.
    pub bugs: Vec<(i32, i32)>,
    /// Side passages (`[exits]`) and the way back (`<`).
    pub exits: Vec<Exit>,
    pub back: Option<(i32, i32)>,
}

#[derive(Debug, Clone)]
pub struct BossSpot {
    pub boss_id: String,
    pub gx: i32,
    pub gy: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomFile {
    id: String,
    name: String,
    map: String,
    /// Lowercase map letter → puzzle id.
    #[serde(default)]
    terminals: BTreeMap<char, String>,
    #[serde(default)]
    next: Option<String>,
    /// Boss id (`content/bosses/`), placed at the map's `B`.
    #[serde(default)]
    boss: Option<String>,
    /// Uppercase map letter (not `D` or `B`) → side room id.
    #[serde(default)]
    exits: BTreeMap<char, String>,
}

/// The room a new game starts in.
pub const FIRST_ROOM: &str = "f01-cell";

/// The Spanish track's floors (docs/SPANISH.md) and Tilde's line.
pub fn floor_intro_es(floor: u32) -> Option<(&'static str, &'static str)> {
    Some(match floor {
        1 => (
            "La Entrada · The Entrance",
            "**La Entrada**. Greetings, numbers, things: every chalkboard gives back a handful of words. ¡Vamos, Lupita!",
        ),
        2 => (
            "El Mercado · The Market",
            "**El Mercado**! Food, prices, what you like. Haggling is a sport here, and somebody here cheats at it...",
        ),
        3 => (
            "La Cocina · The Kitchen",
            "**La Cocina**! Cooking, eating, telling the time, the whole family. Something in here smells amazing... and something is grumbling.",
        ),
        4 => (
            "El Pueblo · The Town",
            "**El Pueblo**! Streets, buses, the days of the week and where everyone is going. Ask for directions... the weathervane up there looks dizzy.",
        ),
        5 => (
            "La Posada · The Inn",
            "**La Posada**! Mornings, yesterdays, who gave what to whom. Shh... somebody here is still asleep.",
        ),
        _ => return None,
    })
}

/// Each floor's name (docs/CURRICULUM.md) and Doc's line on arriving.
pub fn floor_intro(floor: u32) -> Option<(&'static str, &'static str)> {
    Some(match floor {
        1 => ("The Cell", "Let's get you out of here, Ferris."),
        2 => (
            "The Ownership Vaults",
            "The **Ownership Vaults**. Every value down here has exactly **one** owner. Hold on to yours!",
        ),
        3 => (
            "The Armory",
            "The **Armory**. Everything here is forged to a shape: **structs** and **enums**. Let's get building!",
        ),
        4 => (
            "The Archives",
            "The **Archives**: modules, vectors, strings and hash maps. Real data structures at last. Mind the dust!",
        ),
        5 => (
            "The Fault Lines",
            "The **Fault Lines**. Down here things *fail*: bad input, missing values, cracks everywhere. Time to handle errors instead of crashing!",
        ),
        6 => (
            "The Hall of Forms",
            "The **Hall of Forms**: one shape, many types. Generics, traits and lifetimes, and something cold in the sanctum hoarding references...",
        ),
        _ => return None,
    })
}

impl Room {
    /// Load an embedded room file, e.g. `"content/floors/f01_cell.toml"`.
    pub fn load(path: &str) -> Result<Room, String> {
        let text = crate::content::file(path).ok_or_else(|| format!("{path}: not embedded"))?;
        Room::parse(text).map_err(|e| format!("{path}: {e}"))
    }

    /// Load the embedded room with this `id` (from any `content/floors/` file).
    pub fn load_id(id: &str) -> Result<Room, String> {
        for (path, text) in crate::content::files_under("content/floors/") {
            let room = Room::parse(text).map_err(|e| format!("{path}: {e}"))?;
            if room.id == id {
                return Ok(room);
            }
        }
        Err(format!("no room with id {id:?}"))
    }

    pub fn parse(text: &str) -> Result<Room, String> {
        let f: RoomFile = toml::from_str(text).map_err(|e| e.to_string())?;
        let lines: Vec<&str> = f.map.lines().filter(|l| !l.trim().is_empty()).collect();
        let height = lines.len() as i32;
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
        let mut tiles = vec![Tile::Void; (width * height) as usize];
        let mut spawn = None;
        let mut terminals = Vec::new();
        let mut boss = None;
        let (mut plates, mut pedestal, mut chests) = (Vec::new(), None, Vec::new());
        let mut bugs = Vec::new();
        let (mut exits, mut back) = (Vec::new(), None);
        let (mut has_bars, mut has_seal) = (false, false);
        for (gy, line) in lines.iter().enumerate() {
            for (gx, ch) in line.chars().enumerate() {
                let (gx, gy) = (gx as i32, gy as i32);
                let t = match ch {
                    ' ' => Tile::Void,
                    '.' => Tile::Floor,
                    '#' => Tile::Wall,
                    '^' => Tile::Torch,
                    'D' => Tile::Door,
                    '!' => {
                        bugs.push((gx, gy));
                        Tile::Floor
                    }
                    '_' => {
                        plates.push((gx, gy));
                        Tile::Plate
                    }
                    '=' => {
                        has_bars = true;
                        Tile::Bars
                    }
                    '%' => {
                        has_seal = true;
                        Tile::Seal
                    }
                    '$' => {
                        chests.push((gx, gy));
                        Tile::Chest
                    }
                    '&' => {
                        if pedestal.replace((gx, gy)).is_some() {
                            return Err("only one '&' pedestal per room".into());
                        }
                        Tile::Pedestal
                    }
                    'B' => {
                        let id = f.boss.clone().ok_or("map has a 'B' but no `boss = ...`")?;
                        if boss.is_some() {
                            return Err("only one 'B' per room".into());
                        }
                        boss = Some(BossSpot {
                            boss_id: id,
                            gx,
                            gy,
                        });
                        Tile::Boss
                    }
                    '<' => {
                        if back.replace((gx, gy)).is_some() {
                            return Err("only one '<' way back per room".into());
                        }
                        Tile::Back
                    }
                    c if c.is_ascii_uppercase() => {
                        let to = f
                            .exits
                            .get(&c)
                            .ok_or(format!("map letter '{c}' has no entry in [exits]"))?;
                        exits.push(Exit {
                            to: to.clone(),
                            gx,
                            gy,
                        });
                        Tile::Exit(exits.len() - 1)
                    }
                    '@' => {
                        spawn = Some((gx, gy));
                        Tile::Floor
                    }
                    c if c.is_ascii_lowercase() => {
                        let id = f
                            .terminals
                            .get(&c)
                            .ok_or(format!("map letter '{c}' has no entry in [terminals]"))?;
                        terminals.push(Terminal {
                            puzzle_id: id.clone(),
                            gx,
                            gy,
                        });
                        Tile::Terminal(terminals.len() - 1)
                    }
                    c => return Err(format!("unknown map char '{c}' at {gx},{gy}")),
                };
                tiles[(gy * width + gx) as usize] = t;
            }
        }
        if has_bars && plates.is_empty() {
            return Err("bars '=' need at least one plate '_'".into());
        }
        if has_seal && pedestal.is_none() {
            return Err("a seal '%' needs a relic pedestal '&'".into());
        }
        if exits.len() != f.exits.len() {
            return Err("every [exits] letter must appear exactly once in the map".into());
        }
        Ok(Room {
            exits,
            back,
            plates,
            pedestal,
            chests,
            bugs,
            id: f.id,
            name: f.name,
            width,
            height,
            tiles,
            spawn: spawn.ok_or("map has no '@' spawn point")?,
            terminals,
            next: f.next,
            boss: match (boss, f.boss) {
                (None, Some(_)) => return Err("`boss = ...` but no 'B' in the map".into()),
                (b, _) => b,
            },
        })
    }

    pub fn tile(&self, gx: i32, gy: i32) -> Tile {
        if gx < 0 || gy < 0 || gx >= self.width || gy >= self.height {
            return Tile::Void;
        }
        self.tiles[(gy * self.width + gx) as usize]
    }

    /// Grid positions of every tile of `kind`, row by row.
    pub fn tiles_of(&self, kind: Tile) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.height)
            .flat_map(move |gy| (0..self.width).map(move |gx| (gx, gy)))
            .filter(move |&(gx, gy)| self.tile(gx, gy) == kind)
    }

    /// Does a circle at world position (x, y) with radius `r` hit anything solid?
    pub fn collides(&self, x: f32, y: f32, r: f32, gates: Gates) -> bool {
        let (x0, x1) = (
            ((x - r) / TILE).floor() as i32,
            ((x + r) / TILE).floor() as i32,
        );
        let (y0, y1) = (
            ((y - r) / TILE).floor() as i32,
            ((y + r) / TILE).floor() as i32,
        );
        for gy in y0..=y1 {
            for gx in x0..=x1 {
                if !self.tile(gx, gy).solid(gates) {
                    continue;
                }
                // Closest point on the tile rect to the circle center.
                let cx = x.clamp(gx as f32 * TILE, (gx + 1) as f32 * TILE);
                let cy = y.clamp(gy as f32 * TILE, (gy + 1) as f32 * TILE);
                if (cx - x).powi(2) + (cy - y).powi(2) < r * r {
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: &str = r#"
id = "test"
name = "Test"
map = """
#####
#@.a#
##D##
"""
[terminals]
a = "f01-001-wake-up"
"#;

    #[test]
    fn parses_room() {
        let r = Room::parse(ROOM).unwrap();
        assert_eq!((r.width, r.height), (5, 3));
        assert_eq!(r.spawn, (1, 1));
        assert_eq!(r.tile(3, 1), Tile::Terminal(0));
        assert_eq!(r.terminals[0].puzzle_id, "f01-001-wake-up");
        let shut = Gates::default();
        assert!(r.collides(TILE * 1.5, TILE * 1.05, 10.0, shut));
        assert!(!r.collides(TILE * 1.5, TILE * 1.5, 10.0, shut));
    }

    const VAULT: &str = r#"
id = "vault"
name = "Vault"
map = """
#######
#@._=$#
#.&.%$#
###D###
"""
"#;

    #[test]
    fn parses_ability_tiles() {
        let r = Room::parse(VAULT).unwrap();
        assert_eq!(r.plates, vec![(3, 1)]);
        assert_eq!(r.pedestal, Some((2, 2)));
        assert_eq!(r.chests, vec![(5, 1), (5, 2)]);
        assert!(!Tile::Plate.solid(Gates::default()));
        assert!(Tile::Bars.solid(Gates::default()));
        assert!(!Tile::Bars.solid(Gates {
            bars: true,
            ..Default::default()
        }));
        assert!(Tile::Seal.solid(Gates {
            bars: true,
            ..Default::default()
        }));
        assert!(!Tile::Seal.solid(Gates {
            seal: true,
            ..Default::default()
        }));
        assert!(Tile::Pedestal.solid(Gates::OPEN));
        assert!(Tile::Chest.solid(Gates::OPEN));
    }

    #[test]
    fn mechanisms_need_their_triggers() {
        assert!(
            Room::parse(&VAULT.replace('_', ".")).is_err(),
            "bars without a plate"
        );
        assert!(
            Room::parse(&VAULT.replace('&', ".")).is_err(),
            "seal without a pedestal"
        );
        let two = VAULT.replace("#.&.%$#", "#&&.%$#");
        assert!(Room::parse(&two).is_err(), "two pedestals");
    }

    #[test]
    fn unknown_terminal_letter_is_an_error() {
        assert!(Room::parse(&ROOM.replace("a = ", "b = ")).is_err());
    }
}
