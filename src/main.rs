use macroquad::prelude::*;
use std::collections::{HashMap, HashSet};
use the_learning_of_rust::codex;
use the_learning_of_rust::compiler::{self, StatusProbe};
use the_learning_of_rust::platform::{IS_WEB, config, flag};
use the_learning_of_rust::puzzle::load_embedded;
use the_learning_of_rust::save::{self, SaveState};
use the_learning_of_rust::scenes::{ExploreScene, GameState, Scene, TitleScene, Transition};
use the_learning_of_rust::{audio, view};

fn window_conf() -> Conf {
    Conf {
        window_title: "The Learning of Rust and Spanish".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    view::load_fonts();
    audio::init().await;
    let puzzles = load_embedded().unwrap_or_else(|e| panic!("failed to load puzzles: {e}"));
    let scene_var = config("scene").unwrap_or_default();
    let screenshot = config("screenshot").filter(|_| !IS_WEB);
    let mut gs = GameState {
        puzzles: puzzles.into_iter().map(|p| (p.id.clone(), p)).collect(),
        solved: HashSet::new(),
        xp: 0,
        compiler: compiler::initial_status(),
        drafts: HashMap::new(),
        hints_revealed: HashMap::new(),
        codex: codex::load_embedded().unwrap_or_else(|e| panic!("failed to load the codex: {e}")),
        bosses: the_learning_of_rust::boss::load_embedded()
            .unwrap_or_else(|e| panic!("failed to load bosses: {e}")),
        codex_unlocked: HashSet::new(),
        codex_read: HashSet::new(),
        chests: HashSet::new(),
        clean: HashSet::new(),
        book_seen: HashSet::new(),
        quizzes: the_learning_of_rust::quiz::load_embedded()
            .unwrap_or_else(|e| panic!("failed to load quizzes: {e}")),
        quizzes_done: HashSet::new(),
        bugs_squashed: HashSet::new(),
        room: config("room").unwrap_or_default(),
        // Dev-hook runs start fresh and never touch the real save.
        save: SaveState {
            enabled: (scene_var.is_empty() && screenshot.is_none() && !flag("no_save"))
                || flag("save"),
            ..Default::default()
        },
        settings: Default::default(),
        track: match config("track").as_deref() {
            Some("spanish") => the_learning_of_rust::spanish::Track::Spanish,
            _ => the_learning_of_rust::spanish::Track::Rust,
        },
        lessons: the_learning_of_rust::spanish::load_lessons()
            .unwrap_or_else(|e| panic!("failed to load Spanish lessons: {e}"))
            .into_iter()
            .map(|l| (l.id.clone(), l))
            .collect(),
        es_quizzes: the_learning_of_rust::spanish::load_quizzes()
            .unwrap_or_else(|e| panic!("failed to load Spanish quizzes: {e}")),
        room_es: String::new(),
        visited: Default::default(),
        xp_es: 0,
        vocab: Default::default(),
    };
    // Dev hook: TLOR_TRACK=spanish plays the Spanish track; TLOR_ROOM then
    // names a Spanish room.
    if gs.spanish() {
        gs.room_es = std::mem::take(&mut gs.room);
    }
    if gs.save.enabled
        && let Some(data) = save::load()
    {
        data.apply(&mut gs);
    }
    if gs.save.enabled {
        gs.settings = the_learning_of_rust::settings::load();
    }
    // Dev hook: TLOR_XP=N sets the current track's XP (for the rank HUD).
    if let Some(n) = config("xp").and_then(|v| v.trim().parse().ok()) {
        if gs.spanish() {
            gs.xp_es = n;
        } else {
            gs.xp = n;
        }
    }
    // Dev hook: TLOR_CODE_SIZE=small|medium|large overrides the setting.
    if let Some(v) = config("code_size") {
        let json = format!(r#"{{"code_size":"{v}"}}"#);
        gs.settings.code_size =
            the_learning_of_rust::settings::Settings::from_json(&json).code_size;
    }
    audio::apply(&gs.settings);
    the_learning_of_rust::fx::set_enabled(gs.settings.screen_shake);
    let mut probe = StatusProbe::start();
    // Dev hooks (used by Claude's `verify-game` skill). Desktop: env vars
    // `TLOR_<KEY>`; web: URL query `?scene=terminal-error&hints=1`.
    //   TLOR_SCENE=explore       start directly in floor 1
    //   TLOR_SCENE=rank-up       the level-up banner (TLOR_XP=N sets the XP)
    //   TLOR_SCENE=explore-near  floor 1, Ferris next to terminal 2 (interact pill)
    //   TLOR_SCENE=terminal          floor 1 with puzzle terminal 0 open
    //   TLOR_SCENE=terminal-error    terminal 1, starter compiled (compile error)
    //   TLOR_SCENE=terminal-tests    terminal 2, starter compiled (failing tests)
    //   TLOR_SCENE=terminal-solved   terminal 0, solution compiled (success)
    //   TLOR_SCENE=abilities         clone on a plate, relic borrowed, by a chest
    //   TLOR_SCENE=quiz              a bug's quiz; TLOR_QUIZ=<id> picks it
    //   TLOR_SCENE=quiz-right|quiz-wrong  ... answered
    //   TLOR_SCENE=boss-beaten       the boss room with every round won, hero by
    //                                the boss (its "Rematch" pill)
    //   TLOR_SCENE=boss-rematch      ... and the rematch's first stage open
    //   TLOR_TRACK=spanish           play the Spanish track (TLOR_ROOM = es01-...)
    //   TLOR_SCENE=leccion           Spanish: lesson TLOR_STATION (0-based) open,
    //                                at exercise TLOR_EXERCISE (0-based; notes if unset)
    //   TLOR_SCENE=leccion-right|leccion-wrong  ... and answered
    //   TLOR_SCENE=leccion-type      ... with TLOR_TEXT typed in
    //   TLOR_SCENE=tarjetas          Spanish: flashcards (every word met; TLOR_FLIP=1 flips)
    //   TLOR_SCENE=cuaderno          Spanish: the notebook's word table; TLOR_TOPIC=Food
    //                                and TLOR_BAND=learning filter it (also for tarjetas)
    //   TLOR_SCENE=map               the map over TLOR_ROOM (rooms before it cleared);
    //                                TLOR_MAP_FLOOR=n shows floor n, TLOR_MAP_CARD=i picks a room
    //   TLOR_SCENE=pause             floor 1 with the pause menu open
    //   TLOR_SCENE=codex             floor 1, every page unlocked (3 read), Codex open
    //   TLOR_SCENE=terminal-codex    terminal 1 open, then F3 (Codex on its concept)
    //   TLOR_SCENE=terminal-hover    terminal TLOR_STATION (default 0), hover card on
    //                                the last occurrence of TLOR_TEXT (default "main")
    //   TLOR_SCENE=terminal-complete ... TLOR_TEXT typed in main, completion open
    //   TLOR_SCENE=boss              the Jailer's Hall, boss terminal open
    //   TLOR_SCENE=boss-hit          ... and the stage's solution compiled
    //   TLOR_SCENE=boss-room         the Jailer's Hall, no terminal
    //   TLOR_STAGE=n                 boss stage (1-based); earlier ones solved
    //                                (TLOR_ROOM=f02-checkers-archive for floor 2)
    //   TLOR_CODEX=mut               which page the Codex opens on
    //   TLOR_SHOT_FRAMES=n           screenshot no earlier than frame n (default
    //                                60; e.g. 330 to catch Doc's intro line)
    //   TLOR_ROOM=f01-guard-room     which room explore-type scenes start in
    //                                (TLOR_SCENE=study: its "Read first" card)
    //   TLOR_HINTS=n                 reveal n hints of the open terminal
    //   TLOR_SCREENSHOT=out.png      save a frame once ~1s has passed and no
    //                                compile is running, then exit (audio is
    //                                silent in these runs)
    //   TLOR_WAIT_MUSIC=1            screenshot also waits for the music to load
    //   TLOR_NO_SAVE=1               don't load or write the save
    //   TLOR_SAVE=1                  do load/write it even with a dev scene
    //   TLOR_DATA_DIR=dir            where the save lives (desktop)
    //   ?server=https://host         compile server URL (web; default same origin)
    // Dev scenes skip the "Read first" card (except "study", which shows it).
    if !scene_var.is_empty() && scene_var != "study" {
        gs.book_seen = gs.puzzles.values().map(|p| p.book.clone()).collect();
    }
    let mut scene = match scene_var.as_str() {
        "explore" => Scene::Explore(Box::new(ExploreScene::resume(&gs))),
        // The level-up banner for the current XP (set it with TLOR_XP).
        "rank-up" => {
            let mut ex = ExploreScene::resume(&gs);
            ex.debug_rank_up(&gs);
            Scene::Explore(Box::new(ex))
        }
        // The "Read first" card for TLOR_ROOM's Book sections, all new.
        "study" => {
            gs.book_seen.clear();
            let mut ex = ExploreScene::resume(&gs);
            ex.open_study(&mut gs, true);
            Scene::Explore(Box::new(ex))
        }
        // Floor 2's ability areas with both abilities in use (TLOR_ROOM picks
        // the room; default the Mirror Hall).
        "abilities" => {
            if gs.room.is_empty() {
                gs.room = "f02-mirror-hall".into();
            }
            for a in the_learning_of_rust::abilities::ALL {
                gs.solved.insert(a.puzzle.into());
            }
            let mut ex = ExploreScene::resume(&gs);
            ex.debug_abilities();
            Scene::Explore(Box::new(ex))
        }
        // A bug's quiz (TLOR_QUIZ=<id>, else one that fits), in TLOR_ROOM
        // (default the Guard Room). quiz-right / quiz-wrong answer it.
        s @ ("quiz" | "quiz-right" | "quiz-wrong") => {
            if gs.room.is_empty() {
                gs.room = "f01-guard-room".into();
            }
            let mut ex = ExploreScene::resume(&gs);
            let answer = match s {
                "quiz-right" => Some(true),
                "quiz-wrong" => Some(false),
                _ => None,
            };
            ex.debug_quiz(&gs, config("quiz").as_deref(), answer);
            Scene::Explore(Box::new(ex))
        }
        s @ ("leccion" | "leccion-right" | "leccion-wrong" | "leccion-type") => {
            let mut ex = ExploreScene::resume(&gs);
            let i: usize = config("station").and_then(|v| v.parse().ok()).unwrap_or(0);
            ex.open_terminal(i, &mut gs);
            if let Some(l) = ex.lesson_mut() {
                let n: Option<usize> = config("exercise").and_then(|v| v.parse().ok());
                if let Some(n) = n {
                    l.debug_skip(n);
                }
                match s {
                    "leccion-right" => l.debug_answer(&mut gs, true),
                    "leccion-wrong" => l.debug_answer(&mut gs, false),
                    "leccion-type" => l.debug_type(&config("text").unwrap_or_default()),
                    _ => {}
                }
            }
            Scene::Explore(Box::new(ex))
        }
        s @ ("tarjetas" | "cuaderno") => {
            let mut ex = ExploreScene::resume(&gs);
            let words: Vec<String> = gs
                .lessons
                .values()
                .flat_map(|l| l.words.iter().map(|w| w.es.clone()))
                .collect();
            for (i, w) in words.into_iter().enumerate() {
                gs.vocab.insert(w, (i % 6) as u8);
            }
            let (topic, band) = (config("topic"), config("band"));
            ex.debug_notebook(&gs, s == "tarjetas", topic.as_deref(), band.as_deref());
            if flag("flip") {
                ex.debug_flip();
            }
            Scene::Explore(Box::new(ex))
        }
        // The floor map over TLOR_ROOM, every room before it cleared.
        "map" => {
            use the_learning_of_rust::world::graph;
            let ex = ExploreScene::resume(&gs);
            let here = ex.room().id.clone();
            let rooms = graph::all_rooms();
            for n in graph::floor_layout(&rooms, &here) {
                if n.id == here {
                    break;
                }
                gs.visited.insert(n.id.clone());
                let Some(r) = rooms.iter().find(|r| r.id == n.id) else {
                    continue;
                };
                gs.solved
                    .extend(r.terminals.iter().map(|t| t.puzzle_id.clone()));
                if let Some(b) = r
                    .boss
                    .as_ref()
                    .and_then(|b| the_learning_of_rust::boss::find(&gs, &b.boss_id))
                {
                    let stages: Vec<String> = b.stages.iter().map(|s| s.puzzle.clone()).collect();
                    gs.solved.extend(stages);
                }
            }
            let mut ex = ExploreScene::resume(&gs);
            ex.open_map(&gs);
            let num = |k: &str| config(k).and_then(|v| v.trim().parse().ok());
            ex.debug_map(num("map_floor"), num("map_card"));
            Scene::Explore(Box::new(ex))
        }
        "pause" => {
            let mut ex = ExploreScene::resume(&gs);
            ex.open_pause();
            Scene::Explore(Box::new(ex))
        }
        "codex" => {
            let mut ex = ExploreScene::resume(&gs);
            gs.codex_unlocked = gs.codex.iter().map(|e| e.id.clone()).collect();
            gs.codex_read = gs.codex.iter().take(3).map(|e| e.id.clone()).collect();
            // Some mastery to show: floor 1's first 8 puzzles, no hints.
            let mut early: Vec<String> = gs
                .puzzles
                .keys()
                .filter(|id| id.starts_with("f01-0"))
                .cloned()
                .collect();
            early.sort();
            for id in early.into_iter().take(8) {
                gs.solved.insert(id.clone());
                gs.clean.insert(id);
            }
            ex.open_codex(&mut gs, config("codex").as_deref());
            Scene::Explore(Box::new(ex))
        }
        // The floor-1 boss fight at stage TLOR_STAGE (1-based; earlier
        // stages count as solved). "boss-hit" also compiles its solution.
        s @ ("boss" | "boss-hit" | "boss-room" | "boss-beaten" | "boss-rematch") => {
            if gs.room_id().is_empty() {
                let first_boss = if gs.spanish() {
                    "es01-fiesta"
                } else {
                    "f01-jailers-hall"
                };
                gs.set_room(first_boss.into());
            }
            let stage: usize = if s == "boss-beaten" || s == "boss-rematch" {
                usize::MAX
            } else {
                config("stage").and_then(|v| v.parse().ok()).unwrap_or(1)
            };
            let boss_id = the_learning_of_rust::world::Room::load_id(gs.room_id())
                .ok()
                .and_then(|r| r.boss)
                .map(|b| b.boss_id);
            if let Some(b) = gs
                .bosses
                .iter()
                .find(|b| Some(&b.id) == boss_id.as_ref())
                .cloned()
            {
                for st in b.stages.iter().take(stage.saturating_sub(1)) {
                    gs.solved.insert(st.puzzle.clone());
                }
            }
            let mut ex = ExploreScene::resume(&gs);
            if s == "boss-beaten" {
                ex.debug_place_near_boss();
            }
            if s != "boss-room" && s != "boss-beaten" {
                ex.open_boss(&mut gs);
            }
            if s == "boss-hit"
                && let Some(l) = ex.lesson_mut()
            {
                l.debug_answer(&mut gs, true);
            } else if s == "boss-hit"
                && let Some(term) = ex.terminal_mut()
            {
                let sol = gs.puzzles[&term.puzzle_id].solution.clone();
                term.debug_load_and_compile(&sol, &gs);
            }
            Scene::Explore(Box::new(ex))
        }
        "terminal-codex" => {
            let mut ex = ExploreScene::resume(&gs);
            ex.open_terminal(1, &mut gs);
            ex.open_codex(&mut gs, config("codex").as_deref().or(Some("mut")));
            Scene::Explore(Box::new(ex))
        }
        "explore-near" => {
            let mut ex = ExploreScene::resume(&gs);
            ex.debug_place_near(2);
            Scene::Explore(Box::new(ex))
        }
        s if s.starts_with("terminal") => {
            let mut ex = ExploreScene::resume(&gs);
            let picked: Option<usize> = config("station").and_then(|v| v.parse().ok());
            let station = picked.unwrap_or(0);
            let (idx, code) = match s {
                "terminal-error" => (1, Some(false)),
                "terminal-tests" => (2, Some(false)),
                "terminal-solved" => (0, Some(true)),
                "terminal-hover" | "terminal-complete" => (station, None),
                _ => (0, None),
            };
            // TLOR_STATION, when given, picks the terminal for every scene.
            let idx = picked.unwrap_or(idx);
            ex.open_terminal(idx, &mut gs);
            if let Some(term) = ex.terminal_mut() {
                match s {
                    "terminal-hover" => term.debug_hover(&config("text").unwrap_or("main".into())),
                    "terminal-complete" => {
                        term.debug_complete(&config("text").unwrap_or("let n = St".into()))
                    }
                    _ => {}
                }
            }
            if let Some(n) = config("hints").and_then(|v| v.parse().ok())
                && let Some(term) = ex.terminal_mut()
            {
                gs.hints_revealed.insert(term.puzzle_id.clone(), n);
            }
            if let (Some(use_solution), Some(term)) = (code, ex.terminal_mut()) {
                let p = &gs.puzzles[&term.puzzle_id];
                let src = if use_solution {
                    p.solution.clone()
                } else {
                    p.starter.clone()
                };
                term.debug_load_and_compile(&src, &gs);
            }
            Scene::Explore(Box::new(ex))
        }
        _ => Scene::Title(TitleScene::new()),
    };
    let mut frame = 0u32;
    let mut idle_frames = 0u32;
    let wait_music = flag("wait_music");
    let min_frames: u32 = config("shot_frames")
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);

    loop {
        // Clamp dt so a stall (window drag, breakpoint) can't tunnel Ferris through walls.
        let dt = get_frame_time().min(1.0 / 20.0);
        audio::poll().await;
        if is_key_pressed(KeyCode::F10) {
            audio::toggle_music();
        }
        if let Some(status) = probe.as_ref().and_then(StatusProbe::poll) {
            gs.compiler = status;
            probe = None;
        }
        audio::set_song(scene.song(&gs));
        the_learning_of_rust::fx::update(dt);
        match scene.update(dt, &mut gs) {
            Some(Transition::To(next)) => scene = next,
            // A browser tab can't quit; the player just closes it.
            Some(Transition::Quit) if !IS_WEB => {
                save::autosave(&mut gs);
                break;
            }
            _ => {}
        }
        save::autosave(&mut gs);
        view::begin_frame();
        scene.draw(&gs);
        view::end_frame();
        frame += 1;
        let busy = scene.busy() || (wait_music && audio::music_pending());
        idle_frames = if busy { 0 } else { idle_frames + 1 };
        if let Some(path) = &screenshot
            && ((frame >= min_frames && idle_frames >= 25) || frame >= min_frames.max(1800))
        {
            // The framebuffer keeps blended alpha; force opaque so the PNG
            // looks like what's on screen.
            let mut img = get_screen_data();
            for px in img.bytes.as_chunks_mut::<4>().0 {
                px[3] = 255;
            }
            img.export_png(path);
            break;
        }
        next_frame().await;
    }
}
