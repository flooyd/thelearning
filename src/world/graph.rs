//! How rooms connect. The main path runs through `next` doors (`D`); side
//! rooms hang off `[exits]` passages; every room but a track's first has a
//! way back (`<`) to the room it's reached from. Pure: no macroquad.

use super::{Room, Tile};

/// How a parent room reaches a child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// The parent's exit door `D` (`next`).
    Door,
    /// The parent's side passage, by index into `Room::exits`.
    Exit(usize),
}

/// Every embedded room, in file order.
pub fn all_rooms() -> Vec<Room> {
    crate::content::files_under("content/floors/")
        .filter_map(|(_, text)| Room::parse(text).ok())
        .collect()
}

/// The room that leads to `id`, and how.
pub fn parent<'a>(rooms: &'a [Room], id: &str) -> Option<(&'a Room, Via)> {
    rooms.iter().find_map(|r| {
        if r.next.as_deref() == Some(id) {
            return Some((r, Via::Door));
        }
        let i = r.exits.iter().position(|e| e.to == id)?;
        Some((r, Via::Exit(i)))
    })
}

/// The floor part of a room id: `"f04"` from `"f04-stacks"`.
pub fn floor_key(id: &str) -> &str {
    id.split('-').next().unwrap_or(id)
}

/// Where to stand after coming through the passage at `(gx, gy)`: the first
/// walkable neighbour, looking up first (doors sit in the bottom wall).
pub fn beside(room: &Room, (gx, gy): (i32, i32)) -> (i32, i32) {
    [(0, -1), (0, 1), (-1, 0), (1, 0)]
        .into_iter()
        .map(|(dx, dy)| (gx + dx, gy + dy))
        .find(|&(x, y)| room.tile(x, y) == Tile::Floor)
        .unwrap_or(room.spawn)
}

/// The way out of a passage tile: from its walkable neighbour toward it.
pub fn outward(room: &Room, at: (i32, i32)) -> (i32, i32) {
    let b = beside(room, at);
    ((at.0 - b.0).signum(), (at.1 - b.1).signum())
}

/// Where you arrive in `parent` when you walk back out of a child.
pub fn arrival_back(parent: &Room, via: Via) -> (i32, i32) {
    match via {
        Via::Door => parent
            .tiles_of(Tile::Door)
            .next()
            .map(|d| beside(parent, d))
            .unwrap_or(parent.spawn),
        Via::Exit(i) => beside(parent, (parent.exits[i].gx, parent.exits[i].gy)),
    }
}

/// Where you arrive in a side room: by its way back, else its spawn.
pub fn arrival_side(room: &Room) -> (i32, i32) {
    room.back.map(|b| beside(room, b)).unwrap_or(room.spawn)
}

/// A room on the floor map: main-path rooms run along `row` 0, side rooms
/// hang below the room they open from.
#[derive(Debug, Clone, PartialEq)]
pub struct MapNode {
    pub id: String,
    pub name: String,
    pub col: i32,
    pub row: i32,
    /// Index of the node this one is reached from, on this floor.
    pub from: Option<usize>,
    pub side: bool,
}

/// The rooms on `id`'s floor, laid out for the map.
pub fn floor_layout(rooms: &[Room], id: &str) -> Vec<MapNode> {
    let key = floor_key(id);
    let on_floor = |r: &&Room| floor_key(&r.id) == key;
    // The floor's first main room: reached from another floor, or nothing.
    let Some(first) = rooms
        .iter()
        .filter(on_floor)
        .find(|r| match parent(rooms, &r.id) {
            None => true,
            Some((p, via)) => via == Via::Door && floor_key(&p.id) != key,
        })
    else {
        return Vec::new();
    };
    let mut nodes: Vec<MapNode> = Vec::new();
    let mut at = Some(first);
    while let Some(r) = at {
        if nodes.iter().any(|n| n.id == r.id) {
            break;
        }
        let col = nodes.iter().filter(|n| !n.side).count() as i32;
        nodes.push(MapNode {
            id: r.id.clone(),
            name: r.name.clone(),
            col,
            row: 0,
            from: nodes.len().checked_sub(1),
            side: false,
        });
        at = r
            .next
            .as_deref()
            .and_then(|n| rooms.iter().find(|x| x.id == n))
            .filter(on_floor);
    }
    // Side rooms (and their side rooms), below whoever they open from.
    let mut i = 0;
    while i < nodes.len() {
        let Some(r) = rooms.iter().find(|r| r.id == nodes[i].id) else {
            i += 1;
            continue;
        };
        for e in &r.exits {
            let Some(s) = rooms.iter().find(|x| x.id == e.to) else {
                continue;
            };
            if nodes.iter().any(|n| n.id == s.id) {
                continue;
            }
            let col = nodes[i].col;
            let row = 1 + nodes.iter().filter(|n| n.col == col && n.row > 0).count() as i32;
            nodes.push(MapNode {
                id: s.id.clone(),
                name: s.name.clone(),
                col,
                row,
                from: Some(i),
                side: true,
            });
        }
        i += 1;
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(text: &str) -> Room {
        Room::parse(text).unwrap()
    }

    fn rooms() -> Vec<Room> {
        vec![
            room(
                r#"
id = "x01-a"
name = "A"
next = "x01-b"
map = """
#####
#.@.#
##D##
"""
"#,
            ),
            room(
                r#"
id = "x01-b"
name = "B"
next = "x02-a"
map = """
##<##
#.@.S
##D##
"""
[exits]
S = "x01-side"
"#,
            ),
            room(
                r#"
id = "x01-side"
name = "Side"
map = """
#####
<.@.#
#####
"""
"#,
            ),
            room(
                r#"
id = "x02-a"
name = "Next floor"
map = """
##<##
#.@.#
#####
"""
"#,
            ),
        ]
    }

    #[test]
    fn parents_and_arrivals() {
        let rs = rooms();
        assert!(parent(&rs, "x01-a").is_none());
        let (p, via) = parent(&rs, "x01-b").unwrap();
        assert_eq!((p.id.as_str(), via), ("x01-a", Via::Door));
        assert_eq!(arrival_back(p, via), (2, 1), "above the door");
        let (p, via) = parent(&rs, "x01-side").unwrap();
        assert_eq!((p.id.as_str(), via), ("x01-b", Via::Exit(0)));
        assert_eq!(arrival_back(p, via), (3, 1), "beside the side passage");
        assert_eq!(arrival_side(&rs[2]), (1, 1));
        assert_eq!(outward(&rs[2], (0, 1)), (-1, 0));
        assert_eq!(outward(&rs[1], (2, 0)), (0, -1));
        assert_eq!(outward(&rs[1], (2, 2)), (0, 1));
    }

    #[test]
    fn floor_layout_puts_side_rooms_below() {
        let rs = rooms();
        let map = floor_layout(&rs, "x01-side");
        let ids: Vec<_> = map.iter().map(|n| (n.id.as_str(), n.col, n.row)).collect();
        assert_eq!(
            ids,
            vec![("x01-a", 0, 0), ("x01-b", 1, 0), ("x01-side", 1, 1)]
        );
        assert_eq!(map[0].from, None);
        assert_eq!(map[1].from, Some(0));
        assert_eq!(map[2].from, Some(1));
        assert!(map[2].side && !map[1].side);
        let next = floor_layout(&rs, "x02-a");
        assert_eq!(next.len(), 1, "the next floor starts fresh");
    }
}
