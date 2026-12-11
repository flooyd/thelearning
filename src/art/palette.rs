//! The one place colors are defined. Never hardcode `Color::new` elsewhere:
//! add a named constant here (see `.claude/skills/procedural-art`).

use macroquad::color::Color;

const fn hex(rgb: u32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        1.0,
    )
}

pub const fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

// --- Ferris ---------------------------------------------------------------
pub const FERRIS: Color = hex(0xF74C00); // official Rust orange
pub const FERRIS_DARK: Color = hex(0xB83300);
pub const FERRIS_DEEP: Color = hex(0x7A1F00);
pub const FERRIS_LIGHT: Color = hex(0xFF8A3D);
pub const FERRIS_SHINE: Color = hex(0xFFD2A8);
pub const EYE: Color = hex(0x111111);
pub const EYE_GLINT: Color = hex(0xFFFFFF);

// --- Doc (the companion computer) ---------------------------------------
/// Aged-plastic shell: warm beige, distinct from Ferris's orange.
pub const DOC_SHELL: Color = hex(0xD6CCBA);
pub const DOC_SHELL_LIGHT: Color = hex(0xF1EADF);
pub const DOC_SHELL_DARK: Color = hex(0xA49883);
/// Doc's ink outline.
pub const DOC_SHELL_DEEP: Color = hex(0x3E362E);
/// The CRT glass; the face glows in RUNE_GLOW phosphor on it.
pub const DOC_SCREEN: Color = hex(0x0B1C1E);

// --- The Jailer (floor 1 boss) --------------------------------------------
/// Blued iron armour: cold against the warm dungeon.
pub const JAILER_IRON: Color = hex(0x5B6378);
pub const JAILER_IRON_LIGHT: Color = hex(0x8F98AE);
pub const JAILER_IRON_DARK: Color = hex(0x393F51);
/// The Jailer's ink outline.
pub const JAILER_DEEP: Color = hex(0x14121B);
pub const JAILER_LEATHER: Color = hex(0x6B3F24);
/// The key ring and buckle.
pub const JAILER_BRASS: Color = hex(0xD2A63A);

// --- The Borrow Checker (floor 2 boss) ----------------------------------
/// A hooded archivist's robe: deep violet, apart from both the warm dungeon
/// and the Jailer's blued iron.
pub const BC_ROBE: Color = hex(0x463673);
pub const BC_ROBE_LIGHT: Color = hex(0x6A58A0);
pub const BC_ROBE_DARK: Color = hex(0x2C2249);
/// The Borrow Checker's ink outline.
pub const BC_DEEP: Color = hex(0x100C1C);
/// The ledger scroll, and its pale hands.
pub const BC_PARCHMENT: Color = hex(0xE8D9B4);
pub const BC_HAND: Color = hex(0xC4B396);
/// The `&` sigil and its eyes.
pub const BC_GOLD: Color = hex(0xF0C24A);
pub const BC_WOOD: Color = hex(0x6E4A2E);

// --- Bugs (roaming quiz enemies) ------------------------------------------
/// A compiler-error beetle: crimson shell, near-black legs.
pub const BUG_SHELL: Color = hex(0x8E2448);
pub const BUG_SHELL_LIGHT: Color = hex(0xC93B64);
pub const BUG_DEEP: Color = hex(0x1C0B14);
pub const BUG_LEG: Color = hex(0x3B1626);

// --- Dungeon --------------------------------------------------------------
pub const VOID: Color = hex(0x0B0A10);
pub const FLOOR_A: Color = hex(0x2A2633);
pub const FLOOR_B: Color = hex(0x25212D);
pub const FLOOR_GROUT: Color = hex(0x1B1822);
pub const WALL_TOP: Color = hex(0x4A4458);
pub const WALL_FACE: Color = hex(0x332E3E);
pub const WALL_SHADOW: Color = hex(0x15131B);
pub const RUST_STAIN: Color = hex(0x8A3B12);

// --- Floor 2: the Ownership Vaults ---------------------------------------
/// Cool slate stone, brass fittings, verdigris where water got in.
pub const VAULT_FLOOR_A: Color = hex(0x232C35);
pub const VAULT_FLOOR_B: Color = hex(0x1F2730);
pub const VAULT_GROUT: Color = hex(0x141A21);
pub const VAULT_WALL_TOP: Color = hex(0x3D4A57);
pub const VAULT_WALL_FACE: Color = hex(0x29333E);
pub const VAULT_WALL_SHADOW: Color = hex(0x0F141A);
pub const VAULT_BRASS: Color = hex(0xC9A24A);
pub const VAULT_BRASS_DARK: Color = hex(0x7A5F24);
pub const VERDIGRIS: Color = hex(0x3E8C7A);
/// Brass lantern light: paler and cooler than torch fire.
pub const LANTERN: Color = hex(0xFFD98A);

// --- Floor 3: the Armory --------------------------------------------------
/// Soot-dark basalt and iron plate, lit by forge fire; ember seams glow
/// in the floor.
pub const FORGE_FLOOR_A: Color = hex(0x2A2422);
pub const FORGE_FLOOR_B: Color = hex(0x25201F);
pub const FORGE_GROUT: Color = hex(0x120E0D);
pub const FORGE_WALL_TOP: Color = hex(0x4E403B);
pub const FORGE_WALL_FACE: Color = hex(0x342A28);
pub const FORGE_WALL_SHADOW: Color = hex(0x110C0B);
pub const SOOT: Color = hex(0x0A0808);
pub const FORGE_IRON: Color = hex(0x58545C);
/// Molten orange: ember seams, the forge's light, the Golem's rune.
pub const FORGE_EMBER: Color = hex(0xFF6A2B);
/// The Shape Golem: weathered stone blocks bound in iron.
pub const GOLEM_STONE: Color = hex(0x6E625A);
pub const GOLEM_STONE_LIGHT: Color = hex(0x958579);
pub const GOLEM_IRON: Color = hex(0x45434D);
pub const GOLEM_DEEP: Color = hex(0x15100E);

// --- Floor 4: the Archives -----------------------------------------------
/// Walnut floorboards and shelves of old books, lit by candles; the ink
/// is blue-black.
pub const ARCHIVE_FLOOR_A: Color = hex(0x2E2620);
pub const ARCHIVE_FLOOR_B: Color = hex(0x2A221C);
pub const ARCHIVE_GROUT: Color = hex(0x15100C);
pub const ARCHIVE_WALL_TOP: Color = hex(0x463529);
pub const ARCHIVE_WALL_FACE: Color = hex(0x2B1F18);
pub const ARCHIVE_WALL_SHADOW: Color = hex(0x0F0A08);
pub const INK_STAIN: Color = hex(0x1B2238);
/// Candle flame: warmer and softer than torch fire.
pub const CANDLE: Color = hex(0xFFC46B);
/// Book spines on the shelves (muted, so terminals still pop).
pub const SPINE_RED: Color = hex(0x7A2E2A);
pub const SPINE_GREEN: Color = hex(0x2F5A44);
pub const SPINE_BLUE: Color = hex(0x2E3F6B);
pub const SPINE_OCHRE: Color = hex(0x9A7432);
/// Gold leaf: spine titles, the Grand Index's clasps.
pub const GILT: Color = hex(0xC9A24A);
/// The Grand Index's leather cover.
pub const INDEX_LEATHER: Color = hex(0x5B2A3A);
pub const INDEX_DEEP: Color = hex(0x1A0E12);

// --- Floor 5: the Fault Lines ---------------------------------------------
/// Cold slate cave stone in strata; crystal veins glow blue in the cracks.
pub const FAULT_FLOOR_A: Color = hex(0x2C2E39);
pub const FAULT_FLOOR_B: Color = hex(0x282A34);
pub const FAULT_GROUT: Color = hex(0x13141B);
pub const FAULT_WALL_TOP: Color = hex(0x404354);
pub const FAULT_WALL_FACE: Color = hex(0x363848);
pub const FAULT_WALL_SHADOW: Color = hex(0x0F1016);
/// Rock strata on the wall faces: a rust-red band and a slate-blue one.
pub const FAULT_STRATA_RED: Color = hex(0x5A4550);
pub const FAULT_STRATA_BLUE: Color = hex(0x3F4C61);
pub const FAULT_DUST: Color = hex(0x5E5750);
/// Crystal light, and the deep blue inside the crystals.
pub const FAULT_CRYSTAL: Color = hex(0x8FDCFF);
pub const FAULT_CRYSTAL_DEEP: Color = hex(0x3A78C2);
// Floor 6: the Hall of Forms. Violet-grey marble with pale veins, fluted
// columns and niches holding the pure shapes (sphere, cube, pyramid),
// lit by spectral braziers.
pub const FORMS_FLOOR_A: Color = hex(0x3A3547);
pub const FORMS_FLOOR_B: Color = hex(0x332F40);
pub const FORMS_GROUT: Color = hex(0x1A1722);
pub const FORMS_WALL_TOP: Color = hex(0x57506A);
pub const FORMS_WALL_FACE: Color = hex(0x48425A);
pub const FORMS_WALL_SHADOW: Color = hex(0x141119);
pub const FORMS_VEIN: Color = hex(0xB9B0D6);
pub const FORMS_SHAPE: Color = hex(0xD8D2EA);
/// Spectral fire: braziers in the Hall and the Lich's eyes.
pub const SPECTRAL: Color = hex(0x9CF0C8);
/// The Lifetime Lich: tattered robes, old bone, his ink.
pub const LICH_ROBE: Color = hex(0x2F4A48);
pub const LICH_ROBE_DARK: Color = hex(0x1C2D2C);
pub const LICH_BONE: Color = hex(0xE3DCC4);
pub const LICH_BONE_SHADE: Color = hex(0xA89F86);
pub const LICH_GOLD: Color = hex(0xC9A54A);
pub const LICH_INK: Color = hex(0x0E1414);
/// The Unwrapper: a mummy of yellowed bandage around an amber glow.
pub const WRAP_LINEN: Color = hex(0xD9C9A3);
pub const WRAP_LINEN_SHADE: Color = hex(0xA8956C);
pub const WRAP_DEEP: Color = hex(0x231B14);
pub const WRAP_GLOW: Color = hex(0xFFB347);

// --- The Spanish track ------------------------------------------------------
/// Spanish is green, the way Rust is Ferris orange.
pub const ES_GREEN: Color = hex(0x3DBE6E);
pub const ES_GREEN_LIGHT: Color = hex(0x8BE3A6);
pub const ES_GREEN_DEEP: Color = hex(0x1F7A45);
pub const ES_GREEN_DARK: Color = hex(0x0F3D22);
/// Profe Lupita: skin, hair, her outline ink, her straw sombrero, her
/// embroidered blouse and its thread colours, her lipstick.
pub const LUPITA_SKIN: Color = hex(0xB57650);
pub const LUPITA_SKIN_SHADE: Color = hex(0x8E5537);
pub const LUPITA_HAIR: Color = hex(0x1C1311);
pub const LUPITA_INK: Color = hex(0x1A1010);
pub const STRAW: Color = hex(0xE2BC6E);
pub const STRAW_DARK: Color = hex(0xA9823E);
pub const BLOUSE: Color = hex(0xF5EFE3);
pub const LIPS: Color = hex(0xC2364A);
pub const THREAD_PINK: Color = hex(0xE8508A);
pub const THREAD_ORANGE: Color = hex(0xF28C28);
pub const THREAD_BLUE: Color = hex(0x3E7CC9);
pub const THREAD_YELLOW: Color = hex(0xF5D547);
/// Spanish floors: terracotta tiles, adobe walls with a talavera band,
/// papel picado; stations are chalkboards on easels.
pub const HACIENDA_FLOOR_A: Color = hex(0x5A2F23);
pub const HACIENDA_FLOOR_B: Color = hex(0x532A1F);
pub const HACIENDA_GROUT: Color = hex(0x2B1610);
pub const HACIENDA_WALL_TOP: Color = hex(0x7D6A58);
pub const HACIENDA_WALL_FACE: Color = hex(0x55473B);
pub const HACIENDA_WALL_SHADOW: Color = hex(0x1E1612);
pub const TALAVERA_BLUE: Color = hex(0x2F5AA8);
// Spanish floor 2, el mercado: cobbles, teal plaster, striped awnings.
pub const MERCADO_FLOOR_A: Color = hex(0x584D44);
pub const MERCADO_FLOOR_B: Color = hex(0x52473F);
pub const MERCADO_GROUT: Color = hex(0x3A312A);
/// Clay roof tiles over the stalls (the tops of walls).
pub const MERCADO_WALL_TOP: Color = hex(0x8A4A33);
pub const MERCADO_ROOF_DARK: Color = hex(0x5E2F21);
pub const MERCADO_WALL_FACE: Color = hex(0x22525A);
pub const MERCADO_WALL_SHADOW: Color = hex(0x0F2427);
// Spanish floor 3, la cocina: checkered tile floor, whitewash walls with a
// talavera backsplash, copper pots and strings of red chiles.
pub const COCINA_FLOOR_A: Color = hex(0x383C4D);
pub const COCINA_FLOOR_B: Color = hex(0x4A4140);
pub const COCINA_GROUT: Color = hex(0x1A1A22);
pub const COCINA_WALL_TOP: Color = hex(0x6B6152);
pub const COCINA_WALL_FACE: Color = hex(0x8E846F);
pub const COCINA_WALL_SHADOW: Color = hex(0x1C1712);
pub const COPPER: Color = hex(0xC27744);
pub const COPPER_DARK: Color = hex(0x7A4122);
pub const CHILE_RED: Color = hex(0xC8322B);
/// La Olla Gruñona: barro (fired clay), its darker glaze band and ink.
pub const CLAY: Color = hex(0xA8572F);
pub const CLAY_DARK: Color = hex(0x6E3218);
pub const CLAY_INK: Color = hex(0x2A130A);
// Spanish floor 4, el pueblo: pink cantera flagstones, houses painted in
// rosa, ochre and teal, clay roof tiles, papel picado.
pub const PUEBLO_FLOOR_A: Color = hex(0x5A4549);
pub const PUEBLO_FLOOR_B: Color = hex(0x523F43);
pub const PUEBLO_GROUT: Color = hex(0x2C2024);
pub const PUEBLO_WALL_TOP: Color = hex(0x8C4A33);
pub const PUEBLO_ROOF_DARK: Color = hex(0x5C2C1E);
pub const PUEBLO_ROSA: Color = hex(0x8E3F55);
pub const PUEBLO_OCRE: Color = hex(0x9C7232);
pub const PUEBLO_TEAL: Color = hex(0x2F6670);
pub const PUEBLO_WALL_SHADOW: Color = hex(0x1C1416);
/// Wrought iron: window grilles, the weathervane.
pub const IRON_BLACK: Color = hex(0x26242B);
/// La Veleta Mareada: weathered copper (verdigris) and her ink.
pub const VELETA_COPPER: Color = hex(0x4FA38E);
pub const VELETA_COPPER_DARK: Color = hex(0x2C6B5C);
pub const VELETA_INK: Color = hex(0x121417);
// Spanish floor 5, la posada: a woven petate floor, añil (indigo) walls
// under dark wooden vigas, room doors and sarapes.
pub const POSADA_FLOOR_A: Color = hex(0x4A3B28);
pub const POSADA_FLOOR_B: Color = hex(0x453726);
pub const POSADA_GROUT: Color = hex(0x2A2116);
pub const POSADA_WALL_TOP: Color = hex(0x4A372A);
pub const POSADA_WALL_FACE: Color = hex(0x2F3C6B);
pub const POSADA_WALL_SHADOW: Color = hex(0x14182A);
/// El Despertador Dormilón: red enamel and his ink.
pub const CLOCK_RED: Color = hex(0xB63B30);
pub const CLOCK_RED_DARK: Color = hex(0x6E1E1A);
pub const CLOCK_INK: Color = hex(0x22100E);
pub const CHALKBOARD: Color = hex(0x223C2E);
pub const WOOD: Color = hex(0x7A4E2C);
pub const WOOD_DARK: Color = hex(0x4E301B);
/// The piñata's tissue-paper fringes and her outline.
pub const PINATA_PINK: Color = hex(0xF0679E);
pub const PINATA_INK: Color = hex(0x2A1420);

// --- The Book (the "Read first" card) -------------------------------------
/// A printed page: warm paper and dark ink, unlike any dark UI panel, so
/// "go read the real Book" never looks like Doc talking.
pub const PARCHMENT: Color = hex(0xF1E6CB);
pub const PARCHMENT_SHADE: Color = hex(0xE2D3AE);
pub const PARCHMENT_EDGE: Color = hex(0xA98D5E);
pub const INK: Color = hex(0x2B2119);
pub const INK_SOFT: Color = hex(0x6E5C47);

// --- Interactables / magic ------------------------------------------------
pub const RUNE_GLOW: Color = hex(0x4FD1C5); // teal: "compiles"
pub const RUNE_SOLVED: Color = hex(0x7CE38B); // green: solved
pub const ERROR_RED: Color = hex(0xFF5470);
pub const WARN_GOLD: Color = hex(0xFFC857);
pub const TORCH: Color = hex(0xFFA43D);

// --- UI -------------------------------------------------------------------
pub const UI_BG: Color = hex(0x14121A);
pub const UI_PANEL: Color = hex(0x1E1B26);
pub const UI_BORDER: Color = hex(0x3D3750);
pub const TEXT: Color = hex(0xE8E3F0);
pub const TEXT_DIM: Color = hex(0x8C85A0);
pub const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.35);
/// Warm off-white for headings and emphasis (titles are always BONE; state
/// lives in chips, not title colour).
pub const BONE: Color = hex(0xF2E8DA);
/// Raised surfaces: tab strips, keycap faces.
pub const UI_PANEL_HI: Color = hex(0x272330);
/// Plate rivets.
pub const RIVET: Color = hex(0x5A5270);
/// Disabled / locked / tertiary text.
pub const TEXT_FAINT: Color = hex(0x5F5873);
/// Hairline around inline `code` chips.
pub const INLINE_CODE_BORDER: Color = hex(0x2A2536);
/// Keycap bottom edge (the "3D" lip).
pub const KEYCAP_EDGE: Color = hex(0x2B2738);

// --- Code editor syntax colors ---------------------------------------------------
pub const SYN_TEXT: Color = hex(0xE8E3F0);
pub const SYN_KEYWORD: Color = hex(0xC792EA);
pub const SYN_TYPE: Color = hex(0x7FDBCA);
pub const SYN_FUNCTION: Color = hex(0x82AAFF);
pub const SYN_MACRO: Color = hex(0xFF8A3D);
pub const SYN_STRING: Color = hex(0xC3E88D);
pub const SYN_NUMBER: Color = hex(0xF78C6C);
pub const SYN_COMMENT: Color = hex(0x6C6783);
pub const SYN_LIFETIME: Color = hex(0xFFCB6B);
pub const SYN_ATTRIBUTE: Color = hex(0xB2A5D8);
pub const SYN_PUNCT: Color = hex(0xA9A2BF);
pub const EDITOR_BG: Color = hex(0x0F0D15);
pub const EDITOR_LINE: Color = hex(0x1A1724);
pub const EDITOR_SELECTION: Color = hex(0x3A3260);
pub const EDITOR_GUTTER: Color = hex(0x4F4865);
