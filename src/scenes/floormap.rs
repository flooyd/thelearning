//! The map (M in the dungeon). Three parts:
//! - **Floors** (left): every floor of the track, with its progress. Pick
//!   one (Q/E, PgUp/PgDn or a click) to look at it; floors not reached
//!   yet stay `? ? ?`.
//! - **The floor** (top right): its name, what it teaches (Book chapters,
//!   or Spanish topics), progress and boss; then its rooms as cards along
//!   the main path, side rooms hanging below (`world::graph::floor_layout`).
//! - **The room** under the mouse (or chosen with the arrows): every
//!   puzzle or lesson in it, solved or not, and its boss.
//!
//! Rooms you've been to can be travelled to: hover the card and click its
//! Travel button (or Enter).

use super::GameState;
use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::boss;
use crate::ui;
use crate::view::{self, Face};
use crate::world::Room;
use crate::world::graph::{self, MapNode};
use macroquad::prelude::*;

pub enum MapAction {
    Close,
    /// Travel to this room (one already visited).
    Travel(String),
}

/// One puzzle or lesson, as the room detail lists it.
struct Stop {
    title: String,
    /// "§4.2 · ownership" or "Hello · 6 words".
    sub: String,
    xp: u32,
    solved: bool,
}

struct BossInfo {
    name: String,
    stages: usize,
    done: usize,
}

struct Node {
    map: MapNode,
    /// Visited (or behind you): name and progress shown, and travel allowed.
    known: bool,
    stops: Vec<Stop>,
    boss: Option<BossInfo>,
}

impl Node {
    fn done(&self) -> usize {
        self.stops.iter().filter(|s| s.solved).count()
    }

    fn cleared(&self) -> bool {
        self.done() == self.stops.len() && self.boss.as_ref().is_none_or(|b| b.done == b.stages)
    }
}

struct Floor {
    number: u32,
    name: String,
    /// The floor's intro line (rich text).
    blurb: String,
    /// "Book ch. 5-6" or "Saludos, Cortesía, …".
    teaches: String,
    nodes: Vec<Node>,
}

impl Floor {
    fn known(&self) -> bool {
        self.nodes.iter().any(|n| n.known)
    }

    /// (solved, total) over every puzzle and boss stage on the floor.
    fn progress(&self) -> (usize, usize) {
        self.nodes.iter().fold((0, 0), |(d, t), n| {
            let (bd, bt) = n.boss.as_ref().map_or((0, 0), |b| (b.done, b.stages));
            (d + n.done() + bd, t + n.stops.len() + bt)
        })
    }

    fn boss(&self) -> Option<&BossInfo> {
        self.nodes.iter().find_map(|n| n.boss.as_ref())
    }
}

const CARD_W: f32 = 168.0;
const CARD_H: f32 = 92.0;
const GAP_X: f32 = 30.0;
const GAP_Y: f32 = 40.0;
/// The floor list.
const SIDE: Rect = Rect {
    x: 36.0,
    y: 70.0,
    w: 250.0,
    h: 580.0,
};
const FLOOR_ROW: f32 = 72.0;
/// The floor's rooms and the room detail.
const MAIN_X: f32 = 320.0;
const MAIN_W: f32 = 924.0;
const CARDS_Y: f32 = 200.0;
const DETAIL: Rect = Rect {
    x: MAIN_X,
    y: 452.0,
    w: MAIN_W,
    h: 198.0,
};
const BUTTON_W: f32 = 78.0;
const BUTTON_H: f32 = 22.0;

pub struct FloorMap {
    floors: Vec<Floor>,
    /// The floor shown.
    floor: usize,
    /// Where the player is: (floor, node).
    here: (usize, usize),
    /// The room card picked (hover or arrows) on the shown floor.
    selected: usize,
    side_scroll: usize,
    time: f32,
    spanish: bool,
    accent: Color,
}

/// "Book ch. 5-6", "Book ch. 4, 8".
fn chapters(mut chs: Vec<u32>) -> String {
    chs.sort_unstable();
    chs.dedup();
    let contiguous = chs.windows(2).all(|w| w[1] == w[0] + 1);
    match chs.as_slice() {
        [] => String::new(),
        [c] => format!("Book ch. {c}"),
        [a, .., b] if contiguous => format!("Book ch. {a}-{b}"),
        _ => {
            let list: Vec<String> = chs.iter().map(|c| c.to_string()).collect();
            format!("Book ch. {}", list.join(", "))
        }
    }
}

/// A puzzle's or lesson's line in the room detail; its chapter or topic
/// goes into `chs` / `topics` for the floor's header.
fn stop(gs: &GameState, id: &str, chs: &mut Vec<u32>, topics: &mut Vec<String>) -> Option<Stop> {
    let solved = gs.solved.contains(id);
    if let Some(p) = gs.puzzles.get(id) {
        if let Some(c) = p.book.split('.').next().and_then(|c| c.parse().ok()) {
            chs.push(c);
        }
        let concepts: Vec<String> = p
            .concepts
            .iter()
            .take(2)
            .map(|c| c.replace('-', " "))
            .collect();
        return Some(Stop {
            title: p.title.clone(),
            sub: format!("§{} · {}", p.book, concepts.join(", ")),
            xp: p.xp,
            solved,
        });
    }
    let l = gs.lessons.get(id)?;
    if l.topic != "Boss" && !topics.contains(&l.topic) {
        topics.push(l.topic.clone());
    }
    Some(Stop {
        title: l.title.clone(),
        sub: format!("{} · {} words", l.title_en, l.words.len()),
        xp: l.xp,
        solved,
    })
}

impl FloorMap {
    /// The map of the track `room` is on, open at `room`'s floor.
    pub fn new(room: &Room, gs: &GameState) -> Self {
        let rooms = graph::all_rooms();
        let spanish = gs.spanish();
        let mut keys: Vec<&str> = rooms
            .iter()
            .map(|r| graph::floor_key(&r.id))
            .filter(|k| k.starts_with("es") == spanish)
            .collect();
        keys.sort_unstable();
        keys.dedup();
        let here_key = graph::floor_key(&room.id);
        let here_floor = keys.iter().position(|k| *k == here_key).unwrap_or(0);

        let mut floors = Vec::new();
        for (fi, key) in keys.iter().enumerate() {
            let Some(any) = rooms.iter().find(|r| graph::floor_key(&r.id) == *key) else {
                continue;
            };
            let layout = graph::floor_layout(&rooms, &any.id);
            let here_col = layout.iter().find(|n| n.id == room.id).map(|n| n.col);
            let mut chs = Vec::new();
            let mut topics: Vec<String> = Vec::new();
            let mut nodes = Vec::new();
            for m in layout {
                let r = rooms.iter().find(|r| r.id == m.id);
                let mut stops = Vec::new();
                for t in r.map_or(&[][..], |r| r.terminals.as_slice()) {
                    stops.extend(stop(gs, &t.puzzle_id, &mut chs, &mut topics));
                }
                let boss = r
                    .and_then(|r| r.boss.as_ref())
                    .and_then(|b| boss::find(gs, &b.boss_id))
                    .map(|b| BossInfo {
                        name: b.name.clone(),
                        stages: b.stages.len(),
                        done: b.progress(gs),
                    });
                let known = m.id == room.id
                    || gs.visited.contains(&m.id)
                    || stops.iter().any(|s| s.solved)
                    || boss.as_ref().is_some_and(|b| b.done > 0)
                    // Saves from before the map: the main path behind you.
                    || (!m.side && (fi < here_floor || here_col.is_some_and(|c| m.col <= c)));
                nodes.push(Node {
                    map: m,
                    known,
                    stops,
                    boss,
                });
            }
            let number: u32 = key
                .trim_start_matches(|c: char| c.is_ascii_alphabetic())
                .parse()
                .unwrap_or(fi as u32 + 1);
            let intro = if spanish {
                crate::world::floor_intro_es(number)
            } else {
                crate::world::floor_intro(number)
            };
            let teaches = if spanish {
                let n = topics.len();
                let shown: Vec<String> = topics.into_iter().take(3).collect();
                let more = if n > 3 {
                    format!(" +{} more", n - 3)
                } else {
                    String::new()
                };
                format!("{}{more}", shown.join(", "))
            } else {
                chapters(chs)
            };
            floors.push(Floor {
                number,
                name: intro.map_or_else(|| format!("Floor {number}"), |i| i.0.to_string()),
                blurb: intro.map_or_else(String::new, |i| i.1.to_string()),
                teaches,
                nodes,
            });
        }
        let here_node = floors
            .get(here_floor)
            .and_then(|f| f.nodes.iter().position(|n| n.map.id == room.id))
            .unwrap_or(0);
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        let mut map = Self {
            floors,
            floor: here_floor,
            here: (here_floor, here_node),
            selected: here_node,
            side_scroll: 0,
            time: 0.0,
            spanish,
            accent: if spanish { ES_GREEN } else { RUNE_GLOW },
        };
        map.follow();
        map
    }

    /// Dev hook: show floor `floor` (1-based) with card `card` (0-based) picked.
    pub fn debug_show(&mut self, floor: Option<usize>, card: Option<usize>) {
        if let Some(f) = floor.and_then(|f| f.checked_sub(1))
            && f < self.floors.len()
        {
            self.show_floor(f);
        }
        if let Some(c) = card
            && c < self.nodes().len()
        {
            self.selected = c;
        }
    }

    fn nodes(&self) -> &[Node] {
        self.floors
            .get(self.floor)
            .map_or(&[][..], |f| f.nodes.as_slice())
    }

    fn is_here(&self, i: usize) -> bool {
        (self.floor, i) == self.here
    }

    /// Can the player travel to card `i` of the shown floor?
    fn can_travel(&self, i: usize) -> bool {
        !self.is_here(i) && self.nodes().get(i).is_some_and(|n| n.known)
    }

    fn show_floor(&mut self, f: usize) {
        if f == self.floor {
            return;
        }
        self.floor = f;
        self.selected = if f == self.here.0 {
            self.here.1
        } else {
            self.nodes().iter().position(|n| n.known).unwrap_or(0)
        };
        audio::play(Sfx::Key);
        self.follow();
    }

    /// Keep the shown floor in the list's view.
    fn follow(&mut self) {
        let visible = (SIDE.h / FLOOR_ROW) as usize;
        if self.floor < self.side_scroll {
            self.side_scroll = self.floor;
        } else if self.floor >= self.side_scroll + visible {
            self.side_scroll = self.floor + 1 - visible;
        }
    }

    fn floor_rect(&self, f: usize) -> Option<Rect> {
        let visible = (SIDE.h / FLOOR_ROW) as usize;
        (f >= self.side_scroll && f < self.side_scroll + visible).then(|| {
            Rect::new(
                SIDE.x,
                SIDE.y + (f - self.side_scroll) as f32 * FLOOR_ROW,
                SIDE.w,
                FLOOR_ROW - 8.0,
            )
        })
    }

    /// Card rectangles for the shown floor, centred in the main area.
    fn rects(&self) -> Vec<Rect> {
        let nodes = self.nodes();
        let cols = nodes.iter().map(|n| n.map.col).max().unwrap_or(0) + 1;
        let rows = nodes.iter().map(|n| n.map.row).max().unwrap_or(0) + 1;
        // Scale down to fit long floors.
        let full_w = cols as f32 * (CARD_W + GAP_X) - GAP_X;
        let k = (MAIN_W / full_w).min(1.0);
        let (cw, gx) = (CARD_W * k, GAP_X * k);
        let w = cols as f32 * (cw + gx) - gx;
        let h = rows as f32 * (CARD_H + GAP_Y) - GAP_Y;
        let room = DETAIL.y - 16.0 - CARDS_Y;
        let (x0, y0) = (
            MAIN_X + (MAIN_W - w) / 2.0,
            CARDS_Y + 14.0 + (room - 14.0 - h).max(0.0) / 2.0,
        );
        nodes
            .iter()
            .map(|n| {
                Rect::new(
                    x0 + n.map.col as f32 * (cw + gx),
                    y0 + n.map.row as f32 * (CARD_H + GAP_Y),
                    cw,
                    CARD_H,
                )
            })
            .collect()
    }

    /// The Travel button on card `r` (over its top right corner).
    fn button(r: Rect) -> Rect {
        Rect::new(r.x + r.w - BUTTON_W - 8.0, r.y + 8.0, BUTTON_W, BUTTON_H)
    }

    /// The nearest card from `selected` in direction (dx, dy).
    fn step(&self, dx: i32, dy: i32) -> Option<usize> {
        let at = &self.nodes().get(self.selected)?.map;
        self.nodes()
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                let (cx, cy) = (n.map.col - at.col, n.map.row - at.row);
                (dx != 0 && cx.signum() == dx && cy.abs() <= cx.abs())
                    || (dy != 0 && cy.signum() == dy && cx.abs() <= cy.abs())
            })
            .min_by_key(|(_, n)| (n.map.col - at.col).abs() + (n.map.row - at.row).abs())
            .map(|(i, _)| i)
    }

    fn travel(&self, i: usize) -> Option<MapAction> {
        clear_input_queue();
        if self.is_here(i) {
            audio::play(Sfx::TerminalClose);
            return Some(MapAction::Close);
        }
        if self.can_travel(i) {
            audio::play(Sfx::Snap);
            return Some(MapAction::Travel(self.nodes()[i].map.id.clone()));
        }
        audio::play(Sfx::Fail);
        None
    }

    pub fn update(&mut self, dt: f32) -> Option<MapAction> {
        self.time += dt;
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::M) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return Some(MapAction::Close);
        }
        // Floors: Q/E, PgUp/PgDn, the wheel over the list, or a click.
        let n = self.floors.len();
        if (is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::PageDown)) && self.floor + 1 < n {
            self.show_floor(self.floor + 1);
        }
        if (is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::PageUp)) && self.floor > 0 {
            self.show_floor(self.floor - 1);
        }
        let m = view::mouse();
        let click = is_mouse_button_pressed(MouseButton::Left);
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && SIDE.contains(m) {
            let visible = (SIDE.h / FLOOR_ROW) as usize;
            let max = n.saturating_sub(visible);
            self.side_scroll = if wheel > 0.0 {
                self.side_scroll.saturating_sub(1)
            } else {
                (self.side_scroll + 1).min(max)
            };
        }
        if click
            && let Some(f) = (0..n).find(|f| self.floor_rect(*f).is_some_and(|r| r.contains(m)))
        {
            self.show_floor(f);
            return None;
        }

        // Rooms: the arrows, or the mouse.
        let moved = if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.step(1, 0)
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.step(-1, 0)
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.step(0, 1)
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.step(0, -1)
        } else {
            None
        };
        let rects = self.rects();
        let hovered = rects.iter().position(|r| r.contains(m));
        if let Some(i) = moved {
            self.selected = i;
            audio::play(Sfx::Key);
        } else if let Some(i) = hovered {
            self.selected = i;
        }
        if click
            && let Some(i) = hovered
            && self.can_travel(i)
            && Self::button(rects[i]).contains(m)
        {
            return self.travel(i);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            return self.travel(self.selected);
        }
        None
    }

    pub fn draw(&self) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.985));
        ui::eyebrow("Map · floors", SIDE.x, 44.0, self.accent);
        self.draw_floors();
        if let Some(f) = self.floors.get(self.floor) {
            self.draw_floor_head(f);
            self.draw_rooms();
            self.draw_detail();
        }
        let mut items = vec![("Q / E", "floor"), ("ARROWS", "room")];
        if self.can_travel(self.selected) {
            items.push(("ENTER", "travel"));
        }
        items.push(("M", "close"));
        let w = ui::key_hints_width(&items, 14.0, 18.0);
        ui::key_hints(
            &items,
            MAIN_X + (MAIN_W - w) / 2.0,
            view::H - 46.0,
            14.0,
            18.0,
            TEXT_DIM,
        );
    }

    fn draw_floors(&self) {
        for (i, f) in self.floors.iter().enumerate() {
            let Some(r) = self.floor_rect(i) else {
                continue;
            };
            let shown = i == self.floor;
            let known = f.known();
            let fill = if shown { UI_PANEL_HI } else { UI_PANEL };
            ui::rrect(r.x, r.y, r.w, r.h, 6.0, fill);
            if shown {
                ui::rrect_lines(r.x, r.y, r.w, r.h, 6.0, 2.0, self.accent);
            }
            let pad = 12.0;
            let label = format!("Floor {}", f.number);
            ui::eyebrow(&label, r.x + pad, r.y + 10.0, TEXT_FAINT);
            if i == self.here.0 {
                let you = "You are here";
                let lw = ui::eyebrow_width(you);
                ui::eyebrow(you, r.x + r.w - pad - lw, r.y + 10.0, self.accent);
            }
            let (name, color) = if known {
                let short = f.name.split(" · ").next().unwrap_or(&f.name);
                (short.to_string(), BONE)
            } else {
                ("? ? ?".to_string(), TEXT_FAINT)
            };
            let (name, size) = ui::fit(&name, r.w - 2.0 * pad, 17.0, 12.0, Face::BodyBold);
            view::text_top(&name, r.x + pad, r.y + 26.0, size, color, Face::BodyBold);
            if known {
                let (d, t) = f.progress();
                let frac = if t == 0 { 0.0 } else { d as f32 / t as f32 };
                let c = if d == t { self.accent } else { WARN_GOLD };
                let bw = r.w - 2.0 * pad - 50.0;
                ui::progress_bar(r.x + pad, r.y + r.h - 13.0, bw, 4.0, frac, c);
                let s = format!("{d}/{t}");
                let sw = view::measure_face(&s, 12.0, Face::Mono).width;
                let base = r.y + r.h - 11.0 + view::cap_height(12.0, Face::Mono) / 2.0;
                let sx = r.x + r.w - pad - sw;
                view::text_face(&s, sx, base, 12.0, TEXT_DIM, Face::Mono);
            }
        }
        // A scroll hint when the list runs on.
        let visible = (SIDE.h / FLOOR_ROW) as usize;
        if self.floors.len() > visible {
            let n = self.floors.len() as f32;
            let top = SIDE.y + SIDE.h * self.side_scroll as f32 / n;
            let h = SIDE.h * visible as f32 / n;
            ui::rrect(SIDE.x + SIDE.w + 6.0, top, 3.0, h, 1.5, UI_BORDER);
        }
    }

    fn draw_floor_head(&self, f: &Floor) {
        let x = MAIN_X;
        let mut eyebrow = format!("Floor {}", f.number);
        if f.known() && !f.teaches.is_empty() {
            eyebrow = format!("{eyebrow} · {}", f.teaches);
        }
        ui::eyebrow(&eyebrow, x, 44.0, self.accent);
        if !f.known() {
            view::text_top("? ? ?", x, 62.0, 36.0, TEXT_FAINT, Face::Heading);
            let msg = "Not reached yet. Clear the floors before it to find out what's down here.";
            ui::rich_wrapped(msg, x, 112.0, 16.0, 22.0, MAIN_W, TEXT_DIM);
            return;
        }
        view::text_top(&f.name, x, 62.0, 36.0, BONE, Face::Heading);
        let cleared = f.nodes.iter().filter(|n| n.known && n.cleared()).count();
        let (d, t) = f.progress();
        let what = if self.spanish { "lessons" } else { "puzzles" };
        let mut stats = format!(
            "**{cleared}** of **{}** rooms cleared · **{d}** of **{t}** {what} done",
            f.nodes.len()
        );
        if let Some(b) = f.boss() {
            let state = if b.done == b.stages {
                "beaten".to_string()
            } else {
                format!("{} of {} stages", b.done, b.stages)
            };
            stats = format!("{stats} · Boss: **{}**, {state}", b.name);
        }
        ui::rich_wrapped(&stats, x, 110.0, 16.0, 22.0, MAIN_W, TEXT);
        if !f.blurb.is_empty() {
            ui::rich_wrapped(&f.blurb, x, 138.0, 15.0, 21.0, MAIN_W, TEXT_DIM);
        }
    }

    fn draw_rooms(&self) {
        let rects = self.rects();
        let nodes = self.nodes();
        // Paths first, under the cards.
        for (n, r) in nodes.iter().zip(&rects) {
            let Some(from) = n.map.from else { continue };
            let p = rects[from];
            let col = if n.known {
                with_alpha(self.accent, 0.6)
            } else {
                UI_BORDER
            };
            if n.map.side {
                // Dashed: side rooms are optional.
                let x = p.x + p.w / 2.0;
                let mut y = p.y + p.h + 4.0;
                while y < r.y - 4.0 {
                    let end = (y + 6.0).min(r.y - 4.0);
                    draw_line(x, y, x, end, 3.0, col);
                    y += 11.0;
                }
            } else {
                let y = p.y + p.h / 2.0;
                draw_line(p.x + p.w, y, r.x, y, 3.0, col);
            }
        }
        for (i, (n, r)) in nodes.iter().zip(&rects).enumerate() {
            self.draw_card(i, n, *r);
        }
    }

    fn draw_card(&self, i: usize, n: &Node, r: Rect) {
        let here = self.is_here(i);
        let selected = i == self.selected;
        let fill = if selected { UI_PANEL_HI } else { UI_PANEL };
        ui::rrect(r.x + 4.0, r.y + 4.0, r.w, r.h, 6.0, SHADOW);
        ui::rrect(r.x, r.y, r.w, r.h, 6.0, fill);
        let edge = if here || selected {
            self.accent
        } else if n.cleared() && n.known {
            with_alpha(self.accent, 0.45)
        } else {
            UI_BORDER
        };
        let thick = if selected { 3.0 } else { 2.0 };
        ui::rrect_lines(r.x, r.y, r.w, r.h, 6.0, thick, edge);
        let pad = 12.0;
        let tag = if n.map.side {
            "side room".to_string()
        } else {
            format!("room {}", n.map.col + 1)
        };
        ui::eyebrow(&tag, r.x + pad, r.y + pad, TEXT_FAINT);
        let (name, size) = if n.known {
            ui::fit(&n.map.name, r.w - 2.0 * pad, 19.0, 13.0, Face::BodyBold)
        } else {
            ("? ? ?".into(), 19.0)
        };
        let color = if n.known { BONE } else { TEXT_FAINT };
        view::text_top(&name, r.x + pad, r.y + 34.0, size, color, Face::BodyBold);
        if n.known {
            let total = n.stops.len();
            let mut status = format!("{}/{total}", n.done());
            if let Some(b) = &n.boss {
                let boss = if b.done == b.stages {
                    "boss beaten"
                } else {
                    "boss"
                };
                status = if total == 0 {
                    boss.to_string()
                } else {
                    format!("{status} · {boss}")
                };
            } else if total == 0 {
                status = "nothing to solve".into();
            }
            let sc = if n.cleared() { self.accent } else { TEXT_DIM };
            let (status, ss) = ui::fit(&status, r.w - 2.0 * pad - 18.0, 14.0, 11.0, Face::Body);
            view::text_top(&status, r.x + pad, r.y + r.h - 26.0, ss, sc, Face::Body);
            if total > 0 {
                let frac = n.done() as f32 / total as f32;
                ui::progress_bar(r.x + pad, r.y + r.h - 8.0, r.w - 2.0 * pad, 3.0, frac, sc);
            }
            if n.cleared() {
                let (dx, dy) = (r.x + r.w - pad - 4.0, r.y + r.h - 20.0);
                ui::diamond(dx, dy, 5.0, self.accent, true);
            }
        }
        // The Travel button, on the card picked (under the mouse).
        if selected && self.can_travel(i) {
            let b = Self::button(r);
            let hot = b.contains(view::mouse());
            let fill = if hot {
                self.accent
            } else {
                with_alpha(self.accent, 0.22)
            };
            ui::rrect(b.x, b.y, b.w, b.h, 4.0, fill);
            ui::rrect_lines(b.x, b.y, b.w, b.h, 4.0, 1.0, self.accent);
            let label = "Travel";
            let lw = ui::eyebrow_width(label);
            let c = if hot { VOID } else { BONE };
            let lx = b.x + (b.w - lw - 10.0) / 2.0;
            ui::eyebrow(label, lx, b.y + 7.0, c);
            let (ax, ay) = (lx + lw + 6.0, b.y + b.h / 2.0);
            draw_triangle(
                vec2(ax - 2.0, ay - 4.0),
                vec2(ax - 2.0, ay + 4.0),
                vec2(ax + 3.0, ay),
                c,
            );
        }
        if here {
            // "You are here": a pin above the card, bobbing.
            let bob = (self.time * 3.0).sin() * 3.0;
            let cx = r.x + r.w / 2.0;
            let top = r.y - 30.0 + bob;
            let label = "YOU ARE HERE";
            let lw = ui::eyebrow_width(label);
            ui::eyebrow(label, cx - lw / 2.0, top, self.accent);
            draw_triangle(
                vec2(cx - 6.0, top + 14.0),
                vec2(cx + 6.0, top + 14.0),
                vec2(cx, top + 21.0),
                self.accent,
            );
        }
    }

    /// The picked room in full: every puzzle or lesson, and its boss.
    fn draw_detail(&self) {
        let Some(n) = self.nodes().get(self.selected) else {
            return;
        };
        let d = DETAIL;
        ui::rrect(d.x, d.y, d.w, d.h, 8.0, UI_PANEL);
        ui::rrect_lines(d.x, d.y, d.w, d.h, 8.0, 1.0, UI_BORDER);
        let pad = 20.0;
        if !n.known {
            view::text_top(
                "? ? ?",
                d.x + pad,
                d.y + 18.0,
                24.0,
                TEXT_FAINT,
                Face::Heading,
            );
            let msg = "You haven't been here yet. Keep going to find it.";
            let w = d.w - 2.0 * pad;
            ui::rich_wrapped(msg, d.x + pad, d.y + 58.0, 16.0, 22.0, w, TEXT_DIM);
            return;
        }
        let title = view::text_top(
            &n.map.name,
            d.x + pad,
            d.y + 16.0,
            24.0,
            BONE,
            Face::Heading,
        );
        let what = if self.is_here(self.selected) {
            "You are here".to_string()
        } else if n.map.side {
            "Side room · optional".to_string()
        } else {
            format!("Room {} on the main path", n.map.col + 1)
        };
        let base = d.y + 16.0 + view::cap_height(24.0, Face::Heading);
        let wx = d.x + pad + title.width + 14.0;
        view::text_face(&what, wx, base, 14.0, TEXT_DIM, Face::Body);
        if self.can_travel(self.selected) {
            let hint = "Click Travel or press Enter to go there";
            let w = view::measure_face(hint, 13.0, Face::Body).width;
            view::text_face(
                hint,
                d.x + d.w - pad - w,
                base,
                13.0,
                self.accent,
                Face::Body,
            );
        }

        // Puzzles or lessons in two columns, then the boss.
        let top = d.y + 58.0;
        let row = 30.0;
        let col_w = (d.w - 2.0 * pad - 32.0) / 2.0;
        let per_col = (((d.h - 58.0 - 8.0) / row) as usize).max(1);
        let boss_rows = usize::from(n.boss.is_some());
        let room_for = (2 * per_col).saturating_sub(boss_rows);
        let more = n.stops.len() > room_for;
        let shown = if more { room_for - 1 } else { n.stops.len() };
        let at = |k: usize| {
            (
                d.x + pad + (k / per_col) as f32 * (col_w + 32.0),
                top + (k % per_col) as f32 * row,
            )
        };
        for (k, s) in n.stops.iter().take(shown).enumerate() {
            let (cx, cy) = at(k);
            let c = if s.solved { self.accent } else { TEXT_DIM };
            ui::diamond(cx + 6.0, cy + 9.0, 6.0, c, s.solved);
            let xp = format!("+{} XP", s.xp);
            let xw = view::measure_face(&xp, 12.0, Face::Mono).width;
            let tw = col_w - 20.0 - xw - 12.0;
            let (t, ts) = ui::fit(&s.title, tw * 0.6, 16.0, 12.0, Face::BodyBold);
            let t_w = view::measure_face(&t, ts, Face::BodyBold).width;
            let b = cy + 9.0 + view::cap_height(15.0, Face::Body) / 2.0;
            let tc = if s.solved { BONE } else { TEXT };
            view::text_face(&t, cx + 20.0, b, ts, tc, Face::BodyBold);
            let (sub, ss) = ui::fit(&s.sub, tw - t_w - 10.0, 13.0, 10.0, Face::Body);
            view::text_face(&sub, cx + 30.0 + t_w, b, ss, TEXT_DIM, Face::Body);
            let xc = if s.solved { TEXT_FAINT } else { WARN_GOLD };
            view::text_face(&xp, cx + col_w - xw, b, 12.0, xc, Face::Mono);
        }
        let mut k = shown;
        if more {
            let (cx, cy) = at(k);
            let s = format!("+{} more", n.stops.len() - shown);
            view::text_top(&s, cx + 20.0, cy + 2.0, 14.0, TEXT_DIM, Face::Body);
            k += 1;
        }
        if let Some(b) = &n.boss {
            let (cx, cy) = at(k);
            let beaten = b.done == b.stages;
            ui::diamond(cx + 6.0, cy + 9.0, 6.0, ERROR_RED, beaten);
            let state = if beaten {
                "beaten · rematch any time".to_string()
            } else {
                format!("{} of {} stages", b.done, b.stages)
            };
            let line = format!("Boss: **{}** · {state}", b.name);
            ui::rich_wrapped(&line, cx + 20.0, cy, 15.0, 20.0, col_w - 20.0, TEXT);
        }
        if n.stops.is_empty() && n.boss.is_none() {
            let msg = "Nothing to solve here: just a way through.";
            let w = d.w - 2.0 * pad;
            ui::rich_wrapped(msg, d.x + pad, top, 15.0, 22.0, w, TEXT_DIM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::chapters;

    #[test]
    fn chapter_ranges() {
        assert_eq!(chapters(vec![]), "");
        assert_eq!(chapters(vec![4, 4]), "Book ch. 4");
        assert_eq!(chapters(vec![6, 5, 5]), "Book ch. 5-6");
        assert_eq!(chapters(vec![4, 8]), "Book ch. 4, 8");
    }
}
