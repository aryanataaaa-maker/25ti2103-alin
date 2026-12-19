mod basis;
mod linalg;
mod markov;
mod matrix_lab;
mod slimes;
mod sprites;
mod tower;
mod vector_items;
mod world;

use basis::{coordinates_in_basis, determinant, spans_plane};
use linalg::{trainer_can_see, Vec2};
use markov::{advance, sample, stationary, Distribution, Transition};
use sprites::{
    KawukFrame, KAWUK_ATTACK, KAWUK_IDLE, KAWUK_WALK, NAPI_SAKSI_IDLE, NAPI_SENIOR_IDLE,
    PENJAGA_IDLE, PERAHU_IDLE, SIPIR_IDLE, SIPIR_WALK, SLIME_ANGIN_IDLE, SLIME_EMBUN_IDLE,
    TAHANAN_IDLE, TAHANAN_WALK,
};
use serde::{Deserialize, Serialize};
use slimes::{slime_by_id, weather_index, DEFAULT_WEATHER, SLIME_CATALOG, WEATHERS};
use vector_items::VECTOR_ITEMS;
use wasm_bindgen::prelude::*;
use world::{level, DEFAULT_LEVEL_ID};

const WIDTH: usize = 240;
const HEIGHT: usize = 160;

const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const WIND_FORCE: Vec2 = Vec2 { x: 0.3, y: 0.0 };

const LEVEL_PRISON_ID: &str = "prison_block";
const LEVEL_VALLEY_ID: &str = "vector_valley";
const LEVEL_BRIDGE_ID: &str = "vector_bridge";
const LEVEL_COURTYARD_ID: &str = "tower_courtyard";

// Matriks transisi Rantai Markov (Bab 5): entri [tujuan][asal] (stokastik kolom).
// Urutan keadaan duel: 0 = Serang, 1 = Bertahan.
const TRAINER_TRANSITION: Transition<2> = [[0.8, 0.3], [0.2, 0.7]];
const WILD_TRANSITION: Transition<2> = [[0.8, 0.6], [0.2, 0.4]];

// Matriks transisi cuaca 3-keadaan: 0 = Cerah, 1 = Berawan, 2 = Hujan.
// Setiap kolom berjumlah 1.0.
const WEATHER_TRANSITION: Transition<3> = [
    [0.55, 0.30, 0.20],
    [0.30, 0.40, 0.35],
    [0.15, 0.30, 0.45],
];

const AUDIO_HURT: u8 = 1 << 0;
const AUDIO_THUNDER: u8 = 1 << 1;
const AUDIO_SPOTTED: u8 = 1 << 2;
const AUDIO_STEP: u8 = 1 << 3;
const AUDIO_LOCK: u8 = 1 << 4;
const AUDIO_ALARM: u8 = 1 << 5;

const SURVIVAL_MAX_HP: i32 = 100;
const KAWUK_DAMAGE: i32 = 15;

// Area 0 (prison_block / Prolog: Blok Isolasi Penjara Nusakambangan): 32 x 22 tile = 512 x 352 px
// Tile penjara:
// 11 = Lantai beton penjara, 12 = Dinding beton solid, 13 = Jeruji besi sel,
// 14 = Pintu jeruji Sel 01 (terbuka dengan Kawat Kunci), 15 = Zona bayangan/sembunyi,
// 16 = Gerbang besi blok timur (terbuka dengan Kartu Akses -> menuju Area 1),
// 17 = Furnitur penjara (kasur besi, rak arsip, meja, mesin generator),
// 18 = Lantai beton lembap/genangan bocor, 19 = Konsol/panel elektronik (Generator & Panel Gerbang).
const MAP_PRISON: [[u8; 32]; 22] = [
    [12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12],
    [12, 17, 11, 15, 11, 12, 15, 11, 11, 18, 11, 11, 11, 18, 11, 11, 11, 15, 11, 12, 17, 17, 11, 11, 11, 17, 17, 11, 11, 17, 17, 12],
    [12, 11, 18, 11, 11, 13, 11, 11, 11, 11, 11, 12, 11, 11, 11, 12, 11, 11, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 17, 12],
    [12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 17, 11, 11, 11, 13, 11, 11, 11, 18, 11, 12, 11, 15, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 17, 17, 11, 11, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 11, 11, 11, 12, 11, 11, 11, 12, 11, 11, 11, 12, 15, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 11, 11, 11, 11, 14, 11, 11, 11, 11, 11, 11, 11, 18, 11, 11, 11, 11, 11, 12, 12, 12, 11, 11, 12, 12, 11, 11, 11, 11, 17, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 11, 11, 11, 12, 11, 15, 11, 12, 11, 11, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 12, 13, 13, 12, 12, 15, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 15, 11, 11, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 11, 18, 11, 11, 11, 18, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 17, 11, 11, 11, 13, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 11, 11, 11, 19, 11, 12],
    [12, 12, 12, 12, 12, 12, 11, 11, 12, 12, 12, 12, 15, 11, 11, 11, 11, 11, 15, 12, 11, 11, 11, 12, 12, 11, 11, 11, 11, 11, 12, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 12, 17, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 11, 11, 11, 12, 12, 11, 11, 11, 11, 11, 16, 12],
    [12, 11, 11, 11, 11, 13, 11, 11, 11, 11, 11, 11, 18, 11, 11, 18, 11, 11, 11, 11, 11, 11, 11, 11, 15, 11, 11, 11, 11, 11, 16, 12],
    [12, 17, 11, 11, 11, 13, 11, 11, 11, 11, 11, 17, 11, 11, 11, 11, 17, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12],
    [12, 12, 12, 12, 12, 12, 15, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 17, 18, 11, 15, 11, 11, 11, 12, 17, 11, 11, 11, 19, 11, 11, 11, 17, 11, 12, 11, 11, 11, 11, 11, 11, 11, 11, 11, 15, 11, 12],
    [12, 17, 11, 11, 11, 11, 11, 11, 12, 17, 18, 11, 11, 11, 11, 11, 18, 17, 11, 12, 11, 11, 15, 11, 11, 11, 11, 11, 11, 11, 11, 12],
    [12, 11, 11, 15, 11, 11, 11, 11, 12, 12, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 11, 11, 11, 11, 11, 18, 11, 11, 11, 11, 11, 12],
    [12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12],
];

// Posisi NPC & objek interaktif di Area 0 (Blok Isolasi Penjara)
const PRISON_WALL_NOTE_POS: (f32, f32) = (48.0, 64.0);
const PRISON_DARMA_POS: (f32, f32) = (32.0, 160.0);
const PRISON_CELL_DOOR_POS: (f32, f32) = (80.0, 112.0);
const PRISON_SAKSI_POS: (f32, f32) = (64.0, 240.0);
const PRISON_CLAW_MARKS_POS: (f32, f32) = (208.0, 0.0);
const PRISON_GENERATOR_POS: (f32, f32) = (208.0, 288.0);
const PRISON_EVIDENCE_POS: (f32, f32) = (448.0, 32.0);
const PRISON_KEYCARD_POS: (f32, f32) = (448.0, 96.0);
const PRISON_GATE_PANEL_POS: (f32, f32) = (464.0, 192.0);
const PRISON_INTERACT_RANGE: f32 = 36.0;

// Tile legend:
// 0 = Rumput, 1 = Dinding/Tebing, 2 = Lantai Es/Lumut Licin, 3 = Wind Zone,
// 4 = Portal/Tangga antar area, 5 = Sungai/Laut, 6 = Jembatan, 7 = Panel Jembatan,
// 8 = Ubin Pelataran Menara, 9 = Papan JTK POLBAN, 10 = Rawa Berlumpur (melambat)
const MAP_VALLEY: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Area 2 (vector_bridge / Hutan, Rawa & Sungai Nusakambangan): 24 x 16 tile = 384 x 256 px
// Tepi barat (kolom 1..10): spawn (32, 112), rawa lumpur (10), item vektor A-D, panel jembatan (7).
// Sungai (kolom 11..14): tile 5 (air) dan tile 6 (jembatan di baris 7..8).
// Tepi timur (kolom 15..22): bendera target (4, 2), rawa, dan portal ke Area 3 di (22, 7).
const MAP_BRIDGE: [[u8; 24]; 16] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 10, 10, 10, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 10, 10, 10, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 0, 4, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 10, 10, 10, 0, 0, 0, 0, 5, 5, 5, 5, 0, 10, 10, 10, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 10, 10, 10, 0, 0, 0, 0, 5, 5, 5, 5, 0, 10, 10, 10, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Area 3 (tower_courtyard / Pelataran Menara & Pesisir Pelarian): 15 x 10 tile = 240 x 160 px
// - (1, 1)  : Tangga portal ke lantai lain (tile 4)
// - (4, 2)  : Papan JTK POLBAN (tile 9)
// - (11, 3) : Trainer Menara (duel Rantai Markov)
// - (6, 7)  : Slime Angin liar
// - (11, 7) : Slime Embun liar
// - (13, 5) : Dermaga Perahu Pelarian (tekan E untuk kabur dari Nusakambangan)
const MAP_COURTYARD: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 4, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 8, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 0, 0, 8, 8, 8, 8, 8, 0, 0, 8, 5, 1],
    [1, 8, 8, 0, 0, 8, 8, 8, 8, 8, 0, 0, 8, 5, 1],
    [1, 8, 8, 8, 8, 0, 0, 0, 8, 8, 0, 0, 0, 5, 1],
    [1, 8, 8, 8, 8, 0, 0, 0, 8, 8, 0, 0, 0, 8, 1],
    [1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Posisi objek interaktif di Pelataran Menara (piksel dunia)
const COURTYARD_SIGN_POS: (f32, f32) = (64.0, 32.0);
const COURTYARD_TRAINER_POS: (f32, f32) = (176.0, 48.0);
const COURTYARD_BOAT_POS: (f32, f32) = (200.0, 80.0);
const WILD_SLIME_SPAWNS: [(&str, f32, f32); 2] = [
    ("slime_angin", 96.0, 112.0),
    ("slime_embun", 176.0, 112.0),
];
const INTERACT_RANGE: f32 = 28.0;

// Posisi item vektor A, B, C, D di tepi barat Lantai 2 (piksel dunia).
const VECTOR_ITEM_POSITIONS: [(f32, f32); 4] = [
    (64.0, 48.0),   // 0: A = (1, 2)
    (128.0, 48.0),  // 1: B = (2, 4)
    (64.0, 176.0),  // 2: C = (1, 1)
    (128.0, 176.0), // 3: D = (1, -1)
];

// Titik asal bidang koordinat jembatan di ujung barat jembatan (kolom 11, baris 8).
// Dengan skala 16 px/unit, target t = (4, 2) jatuh tepat di tepi timur (240, 96).
const BRIDGE_ORIGIN_X: f32 = 176.0;
const BRIDGE_ORIGIN_Y: f32 = 128.0;
const BRIDGE_GRID_SCALE: f32 = 16.0;
const BRIDGE_TARGET: Vec2 = Vec2 { x: 4.0, y: 2.0 };
const EAST_BANK_X: f32 = 240.0;

/// Bab 4: `det [a b]` untuk dua vektor kolom `a`, `b`.
#[wasm_bindgen]
pub fn basis_determinant(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    determinant(Vec2::new(ax, ay), Vec2::new(bx, by))
}

/// Bab 4: `true` jika `a`, `b` bebas linear (merentang R^2) dan sah sebagai basis jembatan.
#[wasm_bindgen]
pub fn basis_spans_plane(ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    spans_plane(Vec2::new(ax, ay), Vec2::new(bx, by))
}

/// Bab 4: koordinat `t` terhadap basis terurut `(a, b)` sebagai `[c1, c2]`,
/// atau `undefined` di JS jika `a`, `b` bukan basis.
#[wasm_bindgen]
pub fn basis_coordinates(
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    tx: f32,
    ty: f32,
) -> Option<Vec<f32>> {
    coordinates_in_basis(Vec2::new(ax, ay), Vec2::new(bx, by), Vec2::new(tx, ty))
        .map(|c| vec![c.x, c.y])
}

/// Bab 5: satu langkah perkalian matriks transisi 2x2 dengan distribusi kolom.
#[wasm_bindgen]
pub fn markov_advance_2(p0: f64, p1: f64, m00: f64, m01: f64, m10: f64, m11: f64) -> Vec<f64> {
    let next = advance([p0, p1], [[m00, m01], [m10, m11]]);
    vec![next[0], next[1]]
}

/// Bab 5: distribusi stasioner 2-keadaan untuk matriks stokastik kolom 2x2.
#[wasm_bindgen]
pub fn markov_stationary_2(m00: f64, m01: f64, m10: f64, m11: f64) -> Vec<f64> {
    let dist = stationary([[m00, m01], [m10, m11]]);
    vec![dist[0], dist[1]]
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[derive(Clone, Copy, Debug)]
enum BridgeAttempt {
    Dependent {
        dir: Vec2,
    },
    Coords {
        v1_scaled: Vec2,
        v2_scaled: Vec2,
        reached: Vec2,
        matched: bool,
    },
}

#[derive(Serialize)]
struct BridgeAttemptResult {
    ok: bool,
    status: &'static str,
    det: f32,
    result_x: Option<f32>,
    result_y: Option<f32>,
    message: String,
}

#[derive(Clone, Debug)]
struct BattleState {
    battle_id: String,
    opponent_kind: &'static str,
    opponent_slime_id: Option<&'static str>,
    opponent_name: String,
    active_slime_id: &'static str,
    active_slime_name: &'static str,
    active_slime_element: &'static str,
    player_hp: i32,
    player_max_hp: i32,
    player_attack: i32,
    enemy_hp: i32,
    enemy_max_hp: i32,
    enemy_attack: i32,
    transition: Transition<2>,
    distribution: Distribution<2>,
    turn_no: u32,
    finished: bool,
    outcome: &'static str,
}

#[derive(Serialize)]
struct BattleSnapshot {
    ok: bool,
    kind: &'static str,
    battle_id: String,
    turn_no: u32,
    opponent_kind: &'static str,
    opponent_slime_id: Option<&'static str>,
    opponent_name: String,
    active_slime_id: &'static str,
    active_slime_name: &'static str,
    player_hp: i32,
    player_max_hp: i32,
    enemy_hp: i32,
    enemy_max_hp: i32,
    p_attack: f64,
    p_defend: f64,
    stationary_attack: f64,
    stationary_defend: f64,
    player_action: Option<&'static str>,
    enemy_action: Option<&'static str>,
    catchable: bool,
    caught_slime_id: Option<&'static str>,
    finished: bool,
    outcome: &'static str,
    weather: String,
    note: String,
}

#[derive(Serialize)]
struct WeatherUpdateResult {
    previous: String,
    current: String,
    p_cerah: f64,
    p_berawan: f64,
    p_hujan: f64,
    seed: u32,
}

#[derive(Serialize)]
struct SignInfoResult {
    ok: bool,
    kind: &'static str,
    title: &'static str,
    lines: Vec<&'static str>,
}

#[derive(Serialize)]
struct EscapeResult {
    ok: bool,
    kind: &'static str,
    title: &'static str,
    message: &'static str,
    true_ending: bool,
}

#[derive(Serialize)]
struct DialogueResult {
    ok: bool,
    kind: &'static str,
    speaker: &'static str,
    role: &'static str,
    pages: Vec<&'static str>,
    item_gained: Option<&'static str>,
}

#[derive(Serialize)]
struct PrisonStateSnapshot {
    has_lockpick: bool,
    cell_unlocked: bool,
    has_keycard: bool,
    has_evidence: bool,
    generator_off: bool,
    gate_unlocked: bool,
    in_shadow: bool,
    guard_alert_ratio: f32,
}

#[derive(Clone, Debug)]
struct GuardNpc {
    pos: Vec2,
    dir: Vec2,
    waypoints: Vec<Vec2>,
    target_idx: usize,
    pause_ticks: u16,
    detect_ticks: u8,
    alerted: bool,
}

impl GuardNpc {
    fn new(points: &[(f32, f32)], initial_dir: (f32, f32)) -> Self {
        let waypoints: Vec<Vec2> = points.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
        let start = waypoints.first().copied().unwrap_or(Vec2::new(112.0, 64.0));
        Self {
            pos: start,
            dir: Vec2::new(initial_dir.0, initial_dir.1).normalize(),
            waypoints,
            target_idx: 1,
            pause_ticks: 0,
            detect_ticks: 0,
            alerted: false,
        }
    }
}

fn spawn_guards_for_level(map_id: &str) -> Vec<GuardNpc> {
    if map_id != LEVEL_PRISON_ID {
        return Vec::new();
    }
    vec![
        // Sipir 1: Patroli Aula Tengah Blok Isolasi
        GuardNpc::new(
            &[
                (112.0, 64.0),
                (288.0, 64.0),
                (288.0, 160.0),
                (112.0, 160.0),
            ],
            (1.0, 0.0),
        ),
        // Sipir 2: Penjaga Pos & Ruang Arsip Timur Laut
        GuardNpc::new(
            &[
                (352.0, 48.0),
                (416.0, 48.0),
                (416.0, 128.0),
                (352.0, 128.0),
            ],
            (1.0, 0.0),
        ),
        // Sipir 3: Penjaga Gerbang Keamanan Timur
        GuardNpc::new(
            &[
                (336.0, 176.0),
                (432.0, 176.0),
                (432.0, 288.0),
                (336.0, 288.0),
            ],
            (0.0, 1.0),
        ),
    ]
}

#[derive(Clone, Debug)]
struct KawukEnemy {
    pos: Vec2,
    home: Vec2,
    patrol_end: Vec2,
    going_to_end: bool,
    dir: Vec2,
    alerted: bool,
    attack_cooldown: u8,
    attack_anim: u8,
    is_primary: bool,
}

impl KawukEnemy {
    fn new(home: (f32, f32), patrol_end: (f32, f32), dir: (f32, f32), is_primary: bool) -> Self {
        Self {
            pos: Vec2::new(home.0, home.1),
            home: Vec2::new(home.0, home.1),
            patrol_end: Vec2::new(patrol_end.0, patrol_end.1),
            going_to_end: true,
            dir: Vec2::new(dir.0, dir.1).normalize(),
            alerted: false,
            attack_cooldown: 0,
            attack_anim: 0,
            is_primary,
        }
    }
}

fn spawn_kawuks_for_level(map_id: &str) -> Vec<KawukEnemy> {
    match map_id {
        LEVEL_VALLEY_ID => vec![
            // Kawuk utama di posisi awal Sprint 1 (176, 96) menghadap kiri
            KawukEnemy::new((176.0, 96.0), (140.0, 96.0), (-1.0, 0.0), true),
            // Kawanan Kawuk #2 berpatroli di koridor atas menuju pintu keluar penjara
            KawukEnemy::new((176.0, 32.0), (128.0, 32.0), (-1.0, 0.0), false),
        ],
        LEVEL_BRIDGE_ID => vec![
            // Kawuk rawa di tepi barat (sekitar item vektor A-D)
            KawukEnemy::new((112.0, 96.0), (112.0, 176.0), (0.0, 1.0), false),
            // Kawuk pesisir di tepi timur menjaga portal menuju Area 3
            KawukEnemy::new((288.0, 64.0), (288.0, 176.0), (-1.0, 0.0), false),
        ],
        // Area 3 (Pelataran Menara) dibiarkan tenang tanpa serangan real-time
        // agar uji Duel Markov, Penangkapan Slime, dan Papan JTK Bab 5 tetap mulus.
        _ => Vec::new(),
    }
}

#[derive(Serialize)]
struct ActionErrorResult {
    ok: bool,
    kind: &'static str,
    error: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    map_id: String,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    input_mask: u8,
    bridge_open: bool,
    collected_vectors: [bool; 4],
    last_attempt: Option<BridgeAttempt>,
    portal_cooldown: u8,
    // Sprint 03 (Bab 5 - Pelataran Menara)
    frame_tick: u32,
    current_weather: String,
    weather_seed: u32,
    battle_seed: u32,
    owned_slimes: Vec<&'static str>,
    active_slime_id: &'static str,
    active_battle: Option<BattleState>,
    // Escape Nusakambangan (Survival Real-Time di Area 1 & 2, Cuaca Ekstrem & Pelarian)
    kawuks: Vec<KawukEnemy>,
    survival_hp: i32,
    hit_flash: u8,
    lightning_flash: u8,
    game_over: bool,
    escaped: bool,
    in_mud: bool,
    nearest_kawuk_dist: f32,
    audio_events: u8,
    // Area 0 (Prolog: Blok Isolasi Penjara Nusakambangan)
    guards: Vec<GuardNpc>,
    has_lockpick: bool,
    cell_unlocked: bool,
    has_keycard: bool,
    has_evidence: bool,
    generator_off: bool,
    gate_unlocked: bool,
    in_shadow: bool,
    dialogue_paused: bool,
    prison_escaped_notice: bool,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(
        pos_x: f32,
        pos_y: f32,
        map_id: &str,
        bridge_open: bool,
        vector_ids: &[u8],
    ) -> Self {
        let lvl = level(map_id).unwrap_or_else(|| level(DEFAULT_LEVEL_ID).unwrap());
        let (x, y) = if lvl.contains(pos_x, pos_y) {
            (pos_x, pos_y)
        } else {
            (lvl.spawn_x, lvl.spawn_y)
        };
        let mut collected = [false; 4];
        for &id in vector_ids {
            if let Some(slot) = collected.get_mut(usize::from(id)) {
                *slot = true;
            }
        }
        let starter_slimes: Vec<&'static str> = SLIME_CATALOG
            .iter()
            .filter(|s| s.is_starter)
            .map(|s| s.id)
            .collect();
        let active_slime_id = starter_slimes.first().copied().unwrap_or("slime_tunas");

        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            map_id: lvl.id.to_string(),
            player_pos: Vec2::new(x, y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            input_mask: 0,
            bridge_open,
            collected_vectors: collected,
            last_attempt: None,
            portal_cooldown: 0,
            frame_tick: 0,
            current_weather: DEFAULT_WEATHER.to_string(),
            weather_seed: 1234,
            battle_seed: 0,
            owned_slimes: starter_slimes,
            active_slime_id,
            active_battle: None,
            kawuks: spawn_kawuks_for_level(lvl.id),
            survival_hp: SURVIVAL_MAX_HP,
            hit_flash: 0,
            lightning_flash: 0,
            game_over: false,
            escaped: false,
            in_mud: false,
            nearest_kawuk_dist: 999.0,
            audio_events: 0,
            guards: spawn_guards_for_level(lvl.id),
            has_lockpick: false,
            cell_unlocked: false,
            has_keycard: false,
            has_evidence: false,
            generator_off: false,
            gate_unlocked: false,
            in_shadow: false,
            dialogue_paused: false,
            prison_escaped_notice: false,
        };
        engine.render();
        engine
    }

    /// Sinkronisasi cuaca dan koleksi slime dari SQLite setelah login.
    pub fn configure_courtyard(&mut self, weather: &str, owned_slime_ids_csv: &str) {
        if WEATHERS.contains(&weather) {
            self.current_weather = weather.to_string();
        }
        for raw_id in owned_slime_ids_csv.split(',') {
            let trimmed = raw_id.trim();
            if let Some(spec) = slime_by_id(trimmed) {
                if !self.owned_slimes.contains(&spec.id) {
                    self.owned_slimes.push(spec.id);
                }
            }
        }
        if !self.owned_slimes.contains(&self.active_slime_id) {
            self.active_slime_id = self
                .owned_slimes
                .first()
                .copied()
                .unwrap_or("slime_tunas");
        }
        self.render();
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn get_map_id(&self) -> String {
        self.map_id.clone()
    }

    pub fn is_bridge_open(&self) -> bool {
        self.bridge_open
    }

    pub fn is_on_east_bank(&self) -> bool {
        self.map_id == LEVEL_BRIDGE_ID && self.player_pos.x >= EAST_BANK_X
    }

    pub fn get_vector_ids(&self) -> Vec<u8> {
        self.collected_vectors
            .iter()
            .enumerate()
            .filter_map(|(idx, &has)| has.then_some(idx as u8))
            .collect()
    }

    pub fn get_weather(&self) -> String {
        self.current_weather.clone()
    }

    pub fn get_active_slime_id(&self) -> String {
        self.active_slime_id.to_string()
    }

    pub fn set_active_slime(&mut self, slime_id: &str) -> bool {
        if let Some(spec) = slime_by_id(slime_id) {
            if self.owned_slimes.contains(&spec.id) {
                self.active_slime_id = spec.id;
                return true;
            }
        }
        false
    }

    pub fn get_owned_slime_ids_csv(&self) -> String {
        self.owned_slimes.join(",")
    }

    pub fn is_in_battle(&self) -> bool {
        self.active_battle.is_some()
    }

    pub fn close_battle(&mut self) {
        self.active_battle = None;
        self.render();
    }

    pub fn get_survival_hp(&self) -> i32 {
        self.survival_hp
    }

    pub fn get_survival_max_hp(&self) -> i32 {
        SURVIVAL_MAX_HP
    }

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn is_escaped(&self) -> bool {
        self.escaped
    }

    pub fn is_in_mud(&self) -> bool {
        self.in_mud
    }

    pub fn get_nearest_kawuk_dist(&self) -> f32 {
        self.nearest_kawuk_dist
    }

    /// Mengambil bitmask event audio (bit0=hurt, bit1=thunder, bit2=spotted, bit3=step)
    /// lalu meresetnya agar tiap event hanya diputar sekali di JavaScript.
    pub fn consume_audio_events(&mut self) -> u8 {
        let events = self.audio_events;
        self.audio_events = 0;
        events
    }

    /// Bangkit kembali di titik awal area saat ini setelah Game Over.
    pub fn respawn_level(&mut self) {
        let lvl = level(&self.map_id).unwrap_or_else(|| level(DEFAULT_LEVEL_ID).unwrap());
        self.player_pos = Vec2::new(lvl.spawn_x, lvl.spawn_y);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.survival_hp = SURVIVAL_MAX_HP;
        self.game_over = false;
        self.hit_flash = 0;
        self.spotted = false;
        self.in_mud = false;
        self.kawuks = spawn_kawuks_for_level(lvl.id);
        self.guards = spawn_guards_for_level(lvl.id);
        self.in_shadow = false;
        self.nearest_kawuk_dist = 999.0;
        self.render();
    }

    pub fn clear_escaped(&mut self) {
        self.escaped = false;
        self.render();
    }

    /// Menjeda gerakan pemain & patroli sipir saat kotak dialog prolog terbuka.
    pub fn set_dialogue_paused(&mut self, paused: bool) {
        self.dialogue_paused = paused;
        if paused {
            self.player_vel = Vec2::new(0.0, 0.0);
        }
    }

    pub fn is_in_shadow(&self) -> bool {
        self.in_shadow
    }

    pub fn has_evidence(&self) -> bool {
        self.has_evidence
    }

    pub fn consume_prison_escaped_notice(&mut self) -> bool {
        let notice = self.prison_escaped_notice;
        self.prison_escaped_notice = false;
        notice
    }

    pub fn get_prison_state_json(&self) -> String {
        let max_detect = self
            .guards
            .iter()
            .map(|g| g.detect_ticks)
            .max()
            .unwrap_or(0);
        let snap = PrisonStateSnapshot {
            has_lockpick: self.has_lockpick,
            cell_unlocked: self.cell_unlocked,
            has_keycard: self.has_keycard,
            has_evidence: self.has_evidence,
            generator_off: self.generator_off,
            gate_unlocked: self.gate_unlocked,
            in_shadow: self.in_shadow,
            guard_alert_ratio: (f32::from(max_detect) / 14.0).clamp(0.0, 1.0),
        };
        serde_json::to_string(&snap).unwrap_or_else(|_| "{}".to_string())
    }

    /// Memperbarui cuaca Pelataran Menara memakai Rantai Markov 3-keadaan
    /// (`advance` + `sample` dari `markov.rs`).
    pub fn advance_weather(&mut self) -> String {
        let prev_idx = weather_index(&self.current_weather);
        let mut current_dist: Distribution<3> = [0.0; 3];
        current_dist[prev_idx] = 1.0;

        let next_dist = advance(current_dist, WEATHER_TRANSITION);
        let (next_idx, next_seed) = sample(next_dist, self.weather_seed);
        self.weather_seed = next_seed;

        let previous = self.current_weather.clone();
        self.current_weather = WEATHERS[next_idx].to_string();
        self.render();

        let res = WeatherUpdateResult {
            previous,
            current: self.current_weather.clone(),
            p_cerah: next_dist[0],
            p_berawan: next_dist[1],
            p_hujan: next_dist[2],
            seed: next_seed,
        };
        serde_json::to_string(&res).unwrap_or_else(|_| "{}".to_string())
    }

    /// Mengembalikan objek interaktif terdekat di Area 0 (Prolog Penjara) atau Area 3 (Pelataran Menara).
    pub fn get_nearby_interactable(&self) -> String {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut best: Option<(f32, String)> = None;

        if self.map_id == LEVEL_PRISON_ID {
            let mut candidates: Vec<(&str, f32, f32, f32)> = vec![
                ("wall_note", PRISON_WALL_NOTE_POS.0, PRISON_WALL_NOTE_POS.1, 28.0),
                ("darma", PRISON_DARMA_POS.0, PRISON_DARMA_POS.1, PRISON_INTERACT_RANGE),
                ("saksi", PRISON_SAKSI_POS.0, PRISON_SAKSI_POS.1, PRISON_INTERACT_RANGE),
                ("claw_marks", PRISON_CLAW_MARKS_POS.0, PRISON_CLAW_MARKS_POS.1, 30.0),
                ("generator", PRISON_GENERATOR_POS.0, PRISON_GENERATOR_POS.1, 28.0),
                ("gate_panel", PRISON_GATE_PANEL_POS.0, PRISON_GATE_PANEL_POS.1, 28.0),
            ];
            if !self.cell_unlocked {
                candidates.push(("cell_door", PRISON_CELL_DOOR_POS.0, PRISON_CELL_DOOR_POS.1, 28.0));
            }
            if !self.has_evidence {
                candidates.push(("evidence", PRISON_EVIDENCE_POS.0, PRISON_EVIDENCE_POS.1, 26.0));
            }
            if !self.has_keycard {
                candidates.push(("keycard", PRISON_KEYCARD_POS.0, PRISON_KEYCARD_POS.1, 26.0));
            }
            for (tag, ox, oy, range) in candidates {
                let center = Vec2::new(ox + 8.0, oy + 8.0);
                let dist = player_center.sub(center).norm();
                if dist <= range {
                    match &best {
                        Some((best_dist, _)) if dist >= *best_dist => {}
                        _ => best = Some((dist, tag.to_string())),
                    }
                }
            }
            return best.map(|(_, tag)| tag).unwrap_or_default();
        }

        if self.map_id != LEVEL_COURTYARD_ID {
            return String::new();
        }

        let candidates = [
            ("sign".to_string(), COURTYARD_SIGN_POS.0, COURTYARD_SIGN_POS.1),
            (
                "trainer".to_string(),
                COURTYARD_TRAINER_POS.0,
                COURTYARD_TRAINER_POS.1,
            ),
            (
                "boat".to_string(),
                COURTYARD_BOAT_POS.0 + 4.0,
                COURTYARD_BOAT_POS.1,
            ),
            (
                format!("wild:{}", WILD_SLIME_SPAWNS[0].0),
                WILD_SLIME_SPAWNS[0].1,
                WILD_SLIME_SPAWNS[0].2,
            ),
            (
                format!("wild:{}", WILD_SLIME_SPAWNS[1].0),
                WILD_SLIME_SPAWNS[1].1,
                WILD_SLIME_SPAWNS[1].2,
            ),
        ];

        for (tag, ox, oy) in candidates {
            let center = Vec2::new(ox + 8.0, oy + 8.0);
            let dist = player_center.sub(center).norm();
            if dist <= INTERACT_RANGE {
                match &best {
                    Some((best_dist, _)) if dist >= *best_dist => {}
                    _ => best = Some((dist, tag)),
                }
            }
        }

        best.map(|(_, tag)| tag).unwrap_or_default()
    }

    /// Menjalankan interaksi tombol `E` dengan objek terdekat (Area 0 Prolog Penjara atau Area 3 Pelataran Menara).
    pub fn interact(&mut self, battle_id: &str) -> String {
        let nearby = self.get_nearby_interactable();
        if nearby.is_empty() {
            let msg = if self.map_id == LEVEL_PRISON_ID {
                "Dekati Pak Darma (jeruji bawah Sel 01), pintu sel, NPC, atau konsol lalu tekan E."
            } else {
                "Dekati Papan JTK POLBAN, Trainer Menara, Slime liar, atau Perahu lalu tekan E."
            };
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "none",
                error: msg.to_string(),
            })
            .unwrap();
        }

        if self.map_id == LEVEL_PRISON_ID {
            return self.interact_prison(&nearby);
        }

        if nearby == "boat" {
            self.escaped = true;
            self.render();
            let (title, message) = if self.has_evidence {
                (
                    "TRUE ENDING: KABUR MEMBAWA BUKTI KEBENARAN!",
                    "Anda mendayung menjauh dari Pulau Nusakambangan sambil menggenggam erat Berkas Daftar Pemindahan dan bukti rekayasa kasus dari Ruang Arsip. Anda bukan hanya selamat dari kawanan Kawuk—kini kebenaran siap dibongkar!",
                )
            } else {
                (
                    "BERHASIL KABUR DARI NUSAKAMBANGAN!",
                    "Anda melompat ke perahu kayu di dermaga pesisir dan mendayung menjauh menembus ombak gelap, meninggalkan jeruji besi dan kawanan Kawuk di belakang.",
                )
            };
            let esc = EscapeResult {
                ok: true,
                kind: "escape",
                title,
                message,
                true_ending: self.has_evidence,
            };
            return serde_json::to_string(&esc).unwrap();
        }
        if nearby == "sign" {
            let info = SignInfoResult {
                ok: true,
                kind: "sign",
                title: "Papan Informasi JTK POLBAN — Pelataran Menara (Bab 5)",
                lines: vec![
                    "Selamat datang di Pelataran Menara (Level 3) — Rantai Markov.",
                    "Matriks transisi Trainer Menara (urutan: Serang, Bertahan): P = [[0.8, 0.3], [0.2, 0.7]].",
                    "Keadaan awal x(0) = (1, 0) menghasilkan x(1) = P·x(0) = (0.8, 0.2), x(2) = (0.7, 0.3), dan stasioner π = (0.6, 0.4).",
                    "Peluang x(t) dihitung dari perkalian matriks, sedangkan aksi Trainer dipilih dengan sampling acak.",
                    "Penangkapan slime liar hanya sah saat slime masih hidup (HP > 0) dan HP ≤ 50% HP maksimum.",
                ],
            };
            return serde_json::to_string(&info).unwrap();
        }
        self.start_battle(&nearby, battle_id)
    }

    /// Memulai duel Trainer (`"trainer"`) atau pertemuan slime liar (`"wild:<slime_id>"`).
    pub fn start_battle(&mut self, target: &str, battle_id: &str) -> String {
        let active = slime_by_id(self.active_slime_id).unwrap_or(&SLIME_CATALOG[0]);
        let clean_battle_id = if battle_id.trim().is_empty() {
            format!("battle-{}", self.frame_tick + 1)
        } else {
            battle_id.trim().to_string()
        };

        let battle = if target == "trainer" {
            BattleState {
                battle_id: clean_battle_id,
                opponent_kind: "trainer",
                opponent_slime_id: None,
                opponent_name: "Trainer Menara (Slime Baja)".to_string(),
                active_slime_id: active.id,
                active_slime_name: active.name,
                active_slime_element: active.element,
                player_hp: active.max_hp,
                player_max_hp: active.max_hp,
                player_attack: active.attack,
                enemy_hp: 40,
                enemy_max_hp: 40,
                enemy_attack: 9,
                transition: TRAINER_TRANSITION,
                distribution: [1.0, 0.0],
                turn_no: 0,
                finished: false,
                outcome: "ongoing",
            }
        } else if let Some(wild_id) = target.strip_prefix("wild:") {
            let Some(wild_spec) = slime_by_id(wild_id) else {
                return serde_json::to_string(&ActionErrorResult {
                    ok: false,
                    kind: "error",
                    error: "Slime liar tidak dikenal.".to_string(),
                })
                .unwrap();
            };
            BattleState {
                battle_id: clean_battle_id,
                opponent_kind: "wild",
                opponent_slime_id: Some(wild_spec.id),
                opponent_name: format!("{} (Liar)", wild_spec.name),
                active_slime_id: active.id,
                active_slime_name: active.name,
                active_slime_element: active.element,
                player_hp: active.max_hp,
                player_max_hp: active.max_hp,
                player_attack: active.attack,
                enemy_hp: wild_spec.max_hp,
                enemy_max_hp: wild_spec.max_hp,
                enemy_attack: wild_spec.attack,
                transition: WILD_TRANSITION,
                distribution: [1.0, 0.0],
                turn_no: 0,
                finished: false,
                outcome: "ongoing",
            }
        } else {
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "error",
                error: "Target duel tidak dikenal.".to_string(),
            })
            .unwrap();
        };

        let st = stationary(battle.transition);
        let note = if battle.opponent_kind == "trainer" {
            "Duel Trainer dimulai! Keadaan awal x(0) = (1.00, 0.00). Pilih aksi untuk menjalankan giliran pertama (x(1) = P·x(0) = (0.80, 0.20)).".to_string()
        } else {
            format!(
                "{} liar muncul! Turunkan HP-nya hingga ≤ {} (separuh HP maks) saat masih hidup untuk menangkap.",
                battle.opponent_name,
                battle.enemy_max_hp / 2
            )
        };

        let snapshot = BattleSnapshot {
            ok: true,
            kind: "battle_start",
            battle_id: battle.battle_id.clone(),
            turn_no: 0,
            opponent_kind: battle.opponent_kind,
            opponent_slime_id: battle.opponent_slime_id,
            opponent_name: battle.opponent_name.clone(),
            active_slime_id: battle.active_slime_id,
            active_slime_name: battle.active_slime_name,
            player_hp: battle.player_hp,
            player_max_hp: battle.player_max_hp,
            enemy_hp: battle.enemy_hp,
            enemy_max_hp: battle.enemy_max_hp,
            p_attack: battle.distribution[0],
            p_defend: battle.distribution[1],
            stationary_attack: st[0],
            stationary_defend: st[1],
            player_action: None,
            enemy_action: None,
            catchable: false,
            caught_slime_id: None,
            finished: false,
            outcome: "ongoing",
            weather: self.current_weather.clone(),
            note,
        };

        self.active_battle = Some(battle);
        self.render();
        serde_json::to_string(&snapshot).unwrap()
    }

    /// Menjalankan satu giliran duel/pertemuan (`"attack"`, `"defend"`, atau `"catch"`).
    /// Memakai `markov::advance`, `markov::stationary`, dan `markov::sample`.
    pub fn battle_step(&mut self, player_action: &str) -> String {
        let Some(battle) = self.active_battle.as_mut() else {
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "error",
                error: "Tidak ada duel aktif. Dekati Trainer atau Slime liar lalu tekan E."
                    .to_string(),
            })
            .unwrap();
        };

        if battle.finished {
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "error",
                error: "Pertarungan sudah selesai. Tutup duel atau mulai pertarungan baru."
                    .to_string(),
            })
            .unwrap();
        }

        if player_action == "catch" {
            if battle.opponent_kind != "wild" {
                return serde_json::to_string(&ActionErrorResult {
                    ok: false,
                    kind: "error",
                    error: "Slime milik Trainer tidak dapat ditangkap.".to_string(),
                })
                .unwrap();
            }
            if battle.enemy_hp <= 0 || battle.enemy_hp * 2 > battle.enemy_max_hp {
                return serde_json::to_string(&ActionErrorResult {
                    ok: false,
                    kind: "error",
                    error: format!(
                        "Belum bisa menangkap: HP {} saat ini {}/{}. Syarat tangkap: masih hidup (HP > 0) dan HP ≤ {} (separuh HP maksimum).",
                        battle.opponent_name,
                        battle.enemy_hp,
                        battle.enemy_max_hp,
                        battle.enemy_max_hp / 2
                    ),
                })
                .unwrap();
            }
        } else if player_action != "attack" && player_action != "defend" {
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "error",
                error: "Aksi tidak dikenal. Gunakan Serang, Bertahan, atau Tangkap.".to_string(),
            })
            .unwrap();
        }

        // 1. Hitung distribusi peluang giliran ini: x(t) = P * x(t-1)
        let next_dist = advance(battle.distribution, battle.transition);
        let st = stationary(battle.transition);

        // 2. Sampling aksi aktual lawan dari distribusi x(t)
        let (enemy_idx, next_seed) = sample(next_dist, self.battle_seed);
        self.battle_seed = next_seed;
        battle.distribution = next_dist;
        battle.turn_no += 1;

        let enemy_action_label = if enemy_idx == 0 { "Serang" } else { "Bertahan" };
        let weather_bonus = match (self.current_weather.as_str(), battle.active_slime_element) {
            ("Cerah", "Api") => 2,
            ("Hujan", "Air") | ("Hujan", "Daun") => 2,
            ("Berawan", "Angin") => 1,
            _ => 0,
        };

        let mut caught_slime_id: Option<&'static str> = None;
        let player_action_label;
        let note;

        match player_action {
            "catch" => {
                player_action_label = "Tangkap";
                battle.finished = true;
                battle.outcome = "caught";
                if let Some(wild_id) = battle.opponent_slime_id {
                    if !self.owned_slimes.contains(&wild_id) {
                        self.owned_slimes.push(wild_id);
                    }
                    caught_slime_id = Some(wild_id);
                }
                note = format!(
                    "Berhasil menangkap {} saat HP tersisa {}/{} (≤ 50%)! Masuk ke koleksi slime.",
                    battle.opponent_name, battle.enemy_hp, battle.enemy_max_hp
                );
            }
            "attack" => {
                player_action_label = "Serang";
                let raw_dmg = battle.player_attack + weather_bonus;
                let dealt = if enemy_idx == 1 {
                    (raw_dmg / 2).max(1)
                } else {
                    raw_dmg
                };
                battle.enemy_hp = (battle.enemy_hp - dealt).max(0);

                if battle.enemy_hp == 0 {
                    battle.finished = true;
                    battle.outcome = "victory";
                    note = format!(
                        "{} menyerang (-{} HP) dan mengalahkan {}! (Lawan memilih {}, peluang Serang {:.0}% / Bertahan {:.0}%).",
                        battle.active_slime_name,
                        dealt,
                        battle.opponent_name,
                        enemy_action_label,
                        next_dist[0] * 100.0,
                        next_dist[1] * 100.0
                    );
                } else if enemy_idx == 0 {
                    let taken = battle.enemy_attack;
                    battle.player_hp = (battle.player_hp - taken).max(0);
                    if battle.player_hp == 0 {
                        battle.finished = true;
                        battle.outcome = "defeat";
                    }
                    note = format!(
                        "{} menyerang (-{} HP). Lawan terpilih {} (-{} HP ke pemain). Peluang x({}): Serang {:.0}% / Bertahan {:.0}%.",
                        battle.active_slime_name,
                        dealt,
                        enemy_action_label,
                        taken,
                        battle.turn_no,
                        next_dist[0] * 100.0,
                        next_dist[1] * 100.0
                    );
                } else {
                    note = format!(
                        "{} menyerang (-{} HP, tertahan). Lawan terpilih {} sehingga damage teredam. Peluang x({}): Serang {:.0}% / Bertahan {:.0}%.",
                        battle.active_slime_name,
                        dealt,
                        enemy_action_label,
                        battle.turn_no,
                        next_dist[0] * 100.0,
                        next_dist[1] * 100.0
                    );
                }
            }
            _ => {
                player_action_label = "Bertahan";
                battle.player_hp = (battle.player_hp + 2).min(battle.player_max_hp);
                if enemy_idx == 0 {
                    let taken = (battle.enemy_attack / 2).max(1);
                    battle.player_hp = (battle.player_hp - taken).max(0);
                    if battle.player_hp == 0 {
                        battle.finished = true;
                        battle.outcome = "defeat";
                    }
                    note = format!(
                        "{} bertahan (+2 HP, lalu menerima -{} HP). Lawan terpilih {}. Peluang x({}): Serang {:.0}% / Bertahan {:.0}%.",
                        battle.active_slime_name,
                        taken,
                        enemy_action_label,
                        battle.turn_no,
                        next_dist[0] * 100.0,
                        next_dist[1] * 100.0
                    );
                } else {
                    note = format!(
                        "{} bertahan (+2 HP). Lawan juga terpilih {}. Peluang x({}): Serang {:.0}% / Bertahan {:.0}%.",
                        battle.active_slime_name,
                        enemy_action_label,
                        battle.turn_no,
                        next_dist[0] * 100.0,
                        next_dist[1] * 100.0
                    );
                }
            }
        }

        let catchable = !battle.finished
            && battle.opponent_kind == "wild"
            && battle.enemy_hp > 0
            && battle.enemy_hp * 2 <= battle.enemy_max_hp;

        let snapshot = BattleSnapshot {
            ok: true,
            kind: "battle_turn",
            battle_id: battle.battle_id.clone(),
            turn_no: battle.turn_no,
            opponent_kind: battle.opponent_kind,
            opponent_slime_id: battle.opponent_slime_id,
            opponent_name: battle.opponent_name.clone(),
            active_slime_id: battle.active_slime_id,
            active_slime_name: battle.active_slime_name,
            player_hp: battle.player_hp,
            player_max_hp: battle.player_max_hp,
            enemy_hp: battle.enemy_hp,
            enemy_max_hp: battle.enemy_max_hp,
            p_attack: next_dist[0],
            p_defend: next_dist[1],
            stationary_attack: st[0],
            stationary_defend: st[1],
            player_action: Some(player_action_label),
            enemy_action: Some(enemy_action_label),
            catchable,
            caught_slime_id,
            finished: battle.finished,
            outcome: battle.outcome,
            weather: self.current_weather.clone(),
            note,
        };

        self.render();
        serde_json::to_string(&snapshot).unwrap()
    }

    pub fn set_level(&mut self, map_id: &str) {
        if let Some(lvl) = level(map_id) {
            self.map_id = lvl.id.to_string();
            self.player_pos = Vec2::new(lvl.spawn_x, lvl.spawn_y);
            self.player_vel = Vec2::new(0.0, 0.0);
            self.spotted = false;
            self.active_battle = None;
            self.portal_cooldown = 20;
            self.kawuks = spawn_kawuks_for_level(lvl.id);
            self.guards = spawn_guards_for_level(lvl.id);
            self.survival_hp = SURVIVAL_MAX_HP;
            self.game_over = false;
            self.escaped = false;
            self.hit_flash = 0;
            self.in_mud = false;
            self.in_shadow = false;
            self.dialogue_paused = false;
            self.nearest_kawuk_dist = 999.0;
            self.render();
        }
    }

    /// Menguji pasangan vektor (first_id, second_id) dan koefisien (c1, c2)
    /// untuk membuka Jembatan Vektor menuju bendera target (4, 2).
    /// Mengembalikan JSON berisi status, determinan, titik hasil, dan pesan.
    pub fn try_build_bridge(
        &mut self,
        first_id: u8,
        second_id: u8,
        c1: f32,
        c2: f32,
    ) -> String {
        let result = self.evaluate_bridge(first_id, second_id, c1, c2);
        self.render();
        serde_json::to_string(&result).unwrap_or_else(|_| {
            r#"{"ok":false,"status":"error","det":0.0,"result_x":null,"result_y":null,"message":"Gagal memproses hasil jembatan."}"#.to_string()
        })
    }

    pub fn update(&mut self) {
        self.frame_tick = self.frame_tick.wrapping_add(1);
        if self.hit_flash > 0 {
            self.hit_flash -= 1;
        }
        if self.lightning_flash > 0 {
            self.lightning_flash -= 1;
        } else if self.current_weather == "Hujan" && self.frame_tick % 320 == 180 {
            self.lightning_flash = 14;
            self.audio_events |= AUDIO_THUNDER;
        }

        // Kunci gerakan peta saat duel aktif, dialog prolog terbuka, Game Over, atau sudah berhasil kabur.
        if self.active_battle.is_some() || self.dialogue_paused || self.game_over || self.escaped {
            self.player_vel = Vec2::new(0.0, 0.0);
            self.render();
            return;
        }

        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        self.in_mud = tile == 10;
        self.in_shadow = self.map_id == LEVEL_PRISON_ID && tile == 15;
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            let speed = if tile == 10 { 0.75 } else { 1.5 };
            self.player_vel = input.normalize().scale(speed);
            if tile == 3 {
                // Opsi 1 - Wind Zone: tambahkan vektor dorong tetap w = (0.3, 0.0) setiap frame
                self.player_vel = self.player_vel.add(WIND_FORCE);
            }
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;

        if self.player_vel.norm() > 0.35 && self.frame_tick % 16 == 0 {
            self.audio_events |= AUDIO_STEP;
        }

        if self.portal_cooldown > 0 {
            self.portal_cooldown -= 1;
        }

        let center_tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if self.map_id == LEVEL_PRISON_ID && center_tile == 16 && self.gate_unlocked && self.portal_cooldown == 0 {
            self.prison_escaped_notice = true;
            self.audio_events |= AUDIO_ALARM;
            self.set_level(LEVEL_VALLEY_ID);
            return;
        }
        if center_tile == 4 && self.portal_cooldown == 0 {
            let target_level = match self.map_id.as_str() {
                LEVEL_VALLEY_ID => LEVEL_BRIDGE_ID,
                LEVEL_BRIDGE_ID => LEVEL_COURTYARD_ID,
                _ => LEVEL_VALLEY_ID,
            };
            self.set_level(target_level);
            return;
        }

        if self.map_id == LEVEL_PRISON_ID {
            self.update_prison_guards();
        } else if self.map_id == LEVEL_BRIDGE_ID {
            self.pickup_nearby_vectors();
            self.update_kawuk_pack();
        } else if self.map_id == LEVEL_COURTYARD_ID {
            self.spotted = false;
            self.nearest_kawuk_dist = 999.0;
        } else {
            self.update_kawuk_pack();
        }

        self.render();
    }

    fn interact_prison(&mut self, target: &str) -> String {
        let res = match target {
            "wall_note" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Coretan Dinding Sel 01",
                role: "Catatan Tahanan Sebelumnya",
                pages: vec![
                    "\"Sudah 7 nama hilang dari Blok Isolasi Tua bulan ini. Bukan dipindah ke lapas lain...\"",
                    "\"Setiap malam berkabut, sipir korup melempar tahanan yang masuk Daftar Pemindahan ke luar pagar utara. Sesuatu yang besar menunggu di balik hutan.\"",
                ],
                item_gained: None,
            },
            "darma" => {
                if !self.has_lockpick {
                    self.has_lockpick = true;
                    self.audio_events |= AUDIO_LOCK;
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Pak Darma",
                        role: "Tahanan Senior — Sel 02",
                        pages: vec![
                            "\"Psst... bangun, Nak! Barusan petir menyambar gardu luar. Listrik blok ini melemah, tapi jangan diam saja di sini.\"",
                            "\"Aku dengar sipir menyebut namamu paling atas di Daftar Pemindahan Tengah Malam. Mereka mau membuangmu ke luar pagar tempat makhluk 'Kawuk' berburu!\"",
                            "\"Kau tidak bersalah—ambil Kawat Kunci ini lewat jeruji. Buka pintu Sel 01, menyelinap ke Pos Jaga di timur laut untuk ambil Kartu Akses, lalu buka Gerbang Blok Timur!\"",
                        ],
                        item_gained: Some("Kawat Pembuka Kunci"),
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Pak Darma",
                        role: "Tahanan Senior — Sel 02",
                        pages: vec![
                            "\"Gunakan Kawat Kunci di pintu jeruji kanan Sel 01. Hati-hati sorotan senter Sipir Patroli—ceruk bayangan gelap di pinggir koridor bisa menyembunyikanmu.\"",
                            "\"Jika sempat, periksa Ruang Arsip di timur laut. Berkas kasusmu yang direkayasa disimpan di sana.\"",
                        ],
                        item_gained: None,
                    }
                }
            }
            "cell_door" => {
                if self.has_lockpick {
                    self.cell_unlocked = true;
                    self.audio_events |= AUDIO_LOCK;
                    self.render();
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Pintu Jeruji Sel 01",
                        role: "Kunci Terbuka",
                        pages: vec![
                            "*KLIK!* Gembok berkarat Sel 01 berhasil dicongkel dengan Kawat Kunci. Jalur ke Koridor Utama kini terbuka.",
                            "Waspadai sorotan senter Sipir Patroli di aula tengah! Manfaatkan pilar beton dan ceruk bayangan gelap.",
                        ],
                        item_gained: None,
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Pintu Jeruji Sel 01",
                        role: "Terkunci Rapat",
                        pages: vec![
                            "Gembok besi ini terkunci rapat dari luar. Coba dekati jeruji bawah selmu dan bicara dengan Pak Darma di Sel 02 (tekan E).",
                        ],
                        item_gained: None,
                    }
                }
            }
            "saksi" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Napi Saksi",
                role: "Tahanan — Sel 03",
                pages: vec![
                    "\"Kau benar-benar mau kabur malam ini?! Dengar... di dinding utara aula ada bekas cakaran raksasa. Itu ulah Kawuk dari hutan luar!\"",
                    "\"Kalau mau lewat aula dengan lebih aman, masuklah ke Lorong Servis di selatan dan matikan Sakelar Generator. Lampu blok akan meredup dan jarak senter sipir memendek drastis.\"",
                ],
                item_gained: None,
            },
            "claw_marks" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Bekas Cakaran Dinding Utara",
                role: "Jejak Misterius",
                pages: vec![
                    "Tiga guratan cakar dalam merobek beton dinding luar, setinggi bahu manusia dewasa, masih berbau amis lumpur hutan.",
                    "\"Sesuatu di luar sana lebih besar dari komodo biasa... dan ia tahu ada manusia di balik tembok ini.\"",
                ],
                item_gained: None,
            },
            "generator" => {
                self.generator_off = !self.generator_off;
                self.audio_events |= AUDIO_LOCK;
                self.render();
                if self.generator_off {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Generator Cadangan Selatan",
                        role: "Listrik Koridor Diredupkan",
                        pages: vec![
                            "*BZZZT...* Generator cadangan dimatikan! Lampu koridor Blok Isolasi meredup gelap.",
                            "Jarak pandang senter seluruh Sipir Patroli kini memendek (76 px → 48 px). Kesempatan emas untuk menyelinap ke Pos Jaga dan Gerbang Timur!",
                        ],
                        item_gained: None,
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Generator Cadangan Selatan",
                        role: "Listrik Menyala Kembali",
                        pages: vec![
                            "Generator cadangan dinyalakan kembali. Penerangan koridor dan jangkauan senter sipir kembali normal.",
                        ],
                        item_gained: None,
                    }
                }
            }
            "evidence" => {
                self.has_evidence = true;
                self.audio_events |= AUDIO_LOCK;
                self.render();
                DialogueResult {
                    ok: true,
                    kind: "dialogue",
                    speaker: "Berkas Daftar Pemindahan & Bukti Kasus",
                    role: "Item Kunci Cerita (True Ending)",
                    pages: vec![
                        "Anda menemukan map rahasia berstempel merah! Namamu tercantum di baris pertama: \"PEMINDAHAN TENGAH MALAM — ZONA LUAR PAGAR\".",
                        "Di balik lembar itu terselip dokumen asli yang membuktikan dakwaanmu direkayasa. Bawa berkas ini hingga mencapai Perahu Pelarian di Area 3 untuk membuka True Ending!",
                    ],
                    item_gained: Some("Berkas Bukti Ketidakbersalahan"),
                }
            }
            "keycard" => {
                self.has_keycard = true;
                self.audio_events |= AUDIO_LOCK;
                self.render();
                DialogueResult {
                    ok: true,
                    kind: "dialogue",
                    speaker: "Kartu Akses Sipir",
                    role: "Meja Pos Jaga Timur Laut",
                    pages: vec![
                        "Anda mengambil Kartu Akses magnetik milik Kepala Sipir dari meja Pos Jaga!",
                        "Menuju Panel Gerbang di sisi timur blok (baris tengah-kanan), aktifkan panel dengan E, lalu lewati gerbang besi keluar menuju Area 1.",
                    ],
                    item_gained: Some("Kartu Akses Sipir"),
                }
            }
            "gate_panel" => {
                if self.gate_unlocked {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Panel Gerbang Blok Timur",
                        role: "Gerbang Sudah Terbuka",
                        pages: vec![
                            "Lampu indikator hijau menyala. Berjalanlah ke kanan melewati Gerbang Besi Timur untuk kabur ke halaman luar penjara (Area 1)!",
                        ],
                        item_gained: None,
                    }
                } else if self.has_keycard {
                    self.gate_unlocked = true;
                    self.audio_events |= AUDIO_LOCK;
                    self.render();
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Panel Gerbang Blok Timur",
                        role: "Akses Diterima!",
                        pages: vec![
                            "*BEEP! KLANG!* Kartu Akses diterima. Kunci berat Gerbang Besi Timur terlepas dengan derit keras!",
                            "Cepat lewati gerbang di sebelah kanan sebelum sipir menutup blok—kabut luar Nusakambangan telah menunggumu.",
                        ],
                        item_gained: None,
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Panel Gerbang Blok Timur",
                        role: "Akses Ditolak",
                        pages: vec![
                            "Panel keamanan berkedip merah: \"BUTUH KARTU AKSES SIPIR\".",
                            "Menyelinaplah ke Pos Jaga & Ruang Arsip di sudut timur laut blok untuk mengambil Kartu Akses.",
                        ],
                        item_gained: None,
                    }
                }
            }
            _ => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Blok Isolasi Penjara",
                role: "Pengamatan",
                pages: vec!["Dinding beton lembap dan bau besi berkarat menyelimuti ruangan."],
                item_gained: None,
            },
        };
        serde_json::to_string(&res).unwrap()
    }

    fn blocks_sight(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 12 | 13 => true,
            14 => !self.cell_unlocked,
            16 => !self.gate_unlocked,
            _ => false,
        }
    }

    /// Cek garis pandang (raycast sederhana) agar sorotan senter sipir tidak menembus tembok beton/jeruji.
    fn has_line_of_sight(&self, from: Vec2, to: Vec2) -> bool {
        let delta = to.sub(from);
        let dist = delta.norm();
        if dist < 2.0 {
            return true;
        }
        let steps = (dist / 4.0).ceil().max(1.0) as i32;
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let p = from.add(delta.scale(t));
            if self.blocks_sight(p.x, p.y) {
                return false;
            }
        }
        true
    }

    fn update_prison_guards(&mut self) {
        let was_spotted = self.spotted;
        let mut any_spotted = false;
        let mut caught = false;
        let mut nearest = 999.0_f32;
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let in_shadow = self.in_shadow && self.player_vel.norm() < 0.2;
        let base_range = if self.generator_off { 48.0 } else { 76.0 };
        let effective_range = if in_shadow { 24.0 } else { base_range };

        let mut updated = std::mem::take(&mut self.guards);
        for g in &mut updated {
            let guard_center = g.pos.add(Vec2::new(8.0, 8.0));
            let dist = player_center.sub(guard_center).norm();
            if dist < nearest {
                nearest = dist;
            }

            // Bab 3.2 (Dot Product): deteksi kerucut senter + cek penghalang dinding
            let in_cone = trainer_can_see(guard_center, g.dir, player_center, effective_range, 54.0);
            let close_bump = dist < 16.0 && !in_shadow;
            let sees = (in_cone || close_bump) && self.has_line_of_sight(guard_center, player_center);

            if sees {
                any_spotted = true;
                g.alerted = true;
                g.detect_ticks = g.detect_ticks.saturating_add(1);
                g.dir = player_center.sub(guard_center).normalize();
                if g.detect_ticks >= 14 {
                    caught = true;
                }
            } else {
                g.alerted = false;
                g.detect_ticks = g.detect_ticks.saturating_sub(1);
                if g.pause_ticks > 0 {
                    g.pause_ticks -= 1;
                } else if !g.waypoints.is_empty() {
                    let target = g.waypoints[g.target_idx % g.waypoints.len()];
                    let to_target = target.sub(g.pos);
                    if to_target.norm() <= 1.5 {
                        g.pos = target;
                        g.target_idx = (g.target_idx + 1) % g.waypoints.len();
                        g.pause_ticks = 36;
                    } else {
                        let step_dir = to_target.normalize();
                        g.dir = step_dir;
                        g.pos = g.pos.add(step_dir.scale(0.55));
                    }
                }
            }
        }
        self.guards = updated;
        self.spotted = any_spotted;
        self.nearest_kawuk_dist = nearest;

        if !was_spotted && any_spotted {
            self.audio_events |= AUDIO_SPOTTED;
        }
        if caught {
            // Tertangkap senter sipir: kurangi HP ringan & kembalikan ke depan Sel 01 (item prolog tetap aman)
            self.survival_hp = (self.survival_hp - 10).max(20);
            self.hit_flash = 14;
            self.audio_events |= AUDIO_ALARM;
            self.spotted = false;
            self.player_pos = if self.cell_unlocked {
                Vec2::new(64.0, 112.0)
            } else {
                Vec2::new(32.0, 112.0)
            };
            self.player_vel = Vec2::new(0.0, 0.0);
            for g in &mut self.guards {
                g.detect_ticks = 0;
                g.alerted = false;
            }
        }
    }

    fn update_kawuk_pack(&mut self) {
        let was_spotted = self.spotted;
        let mut any_spotted = false;
        let mut nearest = 999.0_f32;
        let player_pos = self.player_pos;

        let mut updated = std::mem::take(&mut self.kawuks);
        for k in &mut updated {
            if k.attack_cooldown > 0 {
                k.attack_cooldown -= 1;
            }
            if k.attack_anim > 0 {
                k.attack_anim -= 1;
            }

            let to_player = player_pos.sub(k.pos);
            let dist = to_player.norm();
            if dist < nearest {
                nearest = dist;
            }

            let sees = trainer_can_see(k.pos, k.dir, player_pos, 72.0, 60.0) || dist < 30.0;
            if sees {
                any_spotted = true;
                k.alerted = true;
            } else if dist > 115.0 {
                k.alerted = false;
            }

            if k.alerted {
                if dist > 14.0 {
                    let chase_dir = to_player.normalize();
                    k.dir = chase_dir;
                    let step = chase_dir.scale(0.78);
                    let mut next = k.pos.add(step);
                    if self.hits_wall(next.x, k.pos.y) {
                        next.x = k.pos.x;
                    }
                    if self.hits_wall(next.x, next.y) {
                        next.y = k.pos.y;
                    }
                    k.pos = next;
                }
                if dist < 18.0 && k.attack_cooldown == 0 && !self.game_over {
                    self.survival_hp = (self.survival_hp - KAWUK_DAMAGE).max(0);
                    k.attack_cooldown = 48;
                    k.attack_anim = 18;
                    self.hit_flash = 10;
                    self.audio_events |= AUDIO_HURT;
                    if self.survival_hp == 0 {
                        self.game_over = true;
                    }
                }
            } else {
                // Patroli tenang antara titik home dan patrol_end
                let target = if k.going_to_end { k.patrol_end } else { k.home };
                let to_target = target.sub(k.pos);
                if to_target.norm() <= 2.0 {
                    k.going_to_end = !k.going_to_end;
                } else {
                    let patrol_dir = to_target.normalize();
                    k.dir = patrol_dir;
                    let next = k.pos.add(patrol_dir.scale(0.35));
                    if self.hits_wall(next.x, next.y) {
                        k.going_to_end = !k.going_to_end;
                    } else {
                        k.pos = next;
                    }
                }
            }

            if k.is_primary {
                self.trainer_pos = k.pos;
                self.trainer_dir = k.dir;
            }
        }
        self.kawuks = updated;
        self.spotted = any_spotted;
        self.nearest_kawuk_dist = nearest;
        if !was_spotted && any_spotted {
            self.audio_events |= AUDIO_SPOTTED;
        }
    }

    fn evaluate_bridge(
        &mut self,
        first_id: u8,
        second_id: u8,
        c1: f32,
        c2: f32,
    ) -> BridgeAttemptResult {
        if !c1.is_finite() || !c2.is_finite() {
            return BridgeAttemptResult {
                ok: false,
                status: "error",
                det: 0.0,
                result_x: None,
                result_y: None,
                message: "Koefisien c1 dan c2 harus berupa angka valid.".to_string(),
            };
        }
        let i1 = usize::from(first_id);
        let i2 = usize::from(second_id);
        if i1 >= VECTOR_ITEMS.len() || i2 >= VECTOR_ITEMS.len() {
            return BridgeAttemptResult {
                ok: false,
                status: "error",
                det: 0.0,
                result_x: None,
                result_y: None,
                message: "ID vektor tidak dikenal.".to_string(),
            };
        }
        if !self.collected_vectors[i1] || !self.collected_vectors[i2] {
            return BridgeAttemptResult {
                ok: false,
                status: "error",
                det: 0.0,
                result_x: None,
                result_y: None,
                message: "Pungut kedua vektor di tepi barat terlebih dahulu sebelum membangun jembatan.".to_string(),
            };
        }
        if i1 == i2 {
            let (label, ax, ay) = VECTOR_ITEMS[i1];
            return BridgeAttemptResult {
                ok: false,
                status: "dependent",
                det: 0.0,
                result_x: None,
                result_y: None,
                message: format!(
                    "Basis ditolak: vektor {label}({ax:.0}, {ay:.0}) dipilih dua kali (det = 0). Pilih dua vektor bebas linear."
                ),
            };
        }

        let (label1, ax, ay) = VECTOR_ITEMS[i1];
        let (label2, bx, by) = VECTOR_ITEMS[i2];
        let a = Vec2::new(ax, ay);
        let b = Vec2::new(bx, by);
        let det = determinant(a, b);

        if !spans_plane(a, b) {
            self.last_attempt = Some(BridgeAttempt::Dependent { dir: a.normalize() });
            return BridgeAttemptResult {
                ok: false,
                status: "dependent",
                det,
                result_x: None,
                result_y: None,
                message: format!(
                    "Basis ditolak: vektor {label1}({ax:.0}, {ay:.0}) dan {label2}({bx:.0}, {by:.0}) bergantung linear (det = {det:.2}), hanya merentang satu garis dan bukan basis R²."
                ),
            };
        }

        let expected = match coordinates_in_basis(a, b, BRIDGE_TARGET) {
            Some(coords) => coords,
            None => {
                self.last_attempt = Some(BridgeAttempt::Dependent { dir: a.normalize() });
                return BridgeAttemptResult {
                    ok: false,
                    status: "dependent",
                    det,
                    result_x: None,
                    result_y: None,
                    message: "Basis ditolak: pasangan vektor tidak merentang R².".to_string(),
                };
            }
        };

        let v1_scaled = a.scale(c1);
        let v2_scaled = b.scale(c2);
        let reached = v1_scaled.add(v2_scaled);
        let matched = (c1 - expected.x).abs() < 1e-3 && (c2 - expected.y).abs() < 1e-3;

        self.last_attempt = Some(BridgeAttempt::Coords {
            v1_scaled,
            v2_scaled,
            reached,
            matched,
        });

        if !matched {
            return BridgeAttemptResult {
                ok: false,
                status: "wrong_coords",
                det,
                result_x: Some(reached.x),
                result_y: Some(reached.y),
                message: format!(
                    "Koordinat belum tepat! {c1:.1}·{label1} + {c2:.1}·{label2} = ({:.1}, {:.1}), meleset dari bendera target (4, 2).",
                    reached.x, reached.y
                ),
            };
        }

        self.bridge_open = true;
        BridgeAttemptResult {
            ok: true,
            status: "opened",
            det,
            result_x: Some(reached.x),
            result_y: Some(reached.y),
            message: format!(
                "Jembatan terbuka! Basis ({label1}, {label2}) dengan koordinat ({c1:.1}, {c2:.1}) tepat mencapai bendera (4, 2). Silakan seberangi sungai ke tepi timur."
            ),
        }
    }

    fn pickup_nearby_vectors(&mut self) {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        for (idx, &(ix, iy)) in VECTOR_ITEM_POSITIONS.iter().enumerate() {
            if !self.collected_vectors[idx] {
                let item_center = Vec2::new(ix + 8.0, iy + 8.0);
                if player_center.sub(item_center).norm() <= 14.0 {
                    self.collected_vectors[idx] = true;
                }
            }
        }
    }

    fn map_dims(&self) -> (usize, usize) {
        match self.map_id.as_str() {
            LEVEL_PRISON_ID => (32, 22),
            LEVEL_BRIDGE_ID => (24, 16),
            _ => (15, 10),
        }
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let (cols, rows) = self.map_dims();
        let tx = (px.floor() as i32)
            .div_euclid(16)
            .clamp(0, (cols - 1) as i32) as usize;
        let ty = (py.floor() as i32)
            .div_euclid(16)
            .clamp(0, (rows - 1) as i32) as usize;
        match self.map_id.as_str() {
            LEVEL_PRISON_ID => MAP_PRISON[ty][tx],
            LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
            LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
            _ => MAP_VALLEY[ty][tx],
        }
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 5 | 9 | 12 | 13 | 17 | 19 => true,
            6 => !self.bridge_open,
            14 => !self.cell_unlocked,
            16 => !self.gate_unlocked,
            _ => false,
        }
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn camera_offset(&self) -> (i32, i32) {
        let (cols, rows) = self.map_dims();
        let max_x = (cols * 16).saturating_sub(WIDTH) as f32;
        let max_y = (rows * 16).saturating_sub(HEIGHT) as f32;
        let cam_x = (self.player_pos.x + 8.0 - (WIDTH as f32) * 0.5).clamp(0.0, max_x);
        let cam_y = (self.player_pos.y + 8.0 - (HEIGHT as f32) * 0.5).clamp(0.0, max_y);
        (cam_x.round() as i32, cam_y.round() as i32)
    }

    fn math_to_world(v: Vec2) -> (f32, f32) {
        (
            BRIDGE_ORIGIN_X + v.x * BRIDGE_GRID_SCALE,
            BRIDGE_ORIGIN_Y - v.y * BRIDGE_GRID_SCALE,
        )
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn tint_screen(&mut self, dr: i16, dg: i16, db: i16) {
        for chunk in self.buffer.chunks_exact_mut(4) {
            chunk[0] = (chunk[0] as i16 + dr).clamp(0, 255) as u8;
            chunk[1] = (chunk[1] as i16 + dg).clamp(0, 255) as u8;
            chunk[2] = (chunk[2] as i16 + db).clamp(0, 255) as u8;
        }
    }

    fn draw_sprite(&mut self, x: i32, y: i32, width: usize, pixels: &[u8], flip_x: bool) {
        for (index, rgba) in pixels.chunks_exact(4).enumerate() {
            if rgba[3] == 0 {
                continue;
            }
            let column = index % width;
            let column = if flip_x { width - 1 - column } else { column };
            let px = x + column as i32;
            let py = y + (index / width) as i32;
            if (0..WIDTH as i32).contains(&px) && (0..HEIGHT as i32).contains(&py) {
                let offset = (py as usize * WIDTH + px as usize) * 4;
                self.buffer[offset..offset + 4].copy_from_slice(rgba);
            }
        }
    }

    fn draw_dither(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in (0..h).step_by(4) {
            for dx in (0..w).step_by(4) {
                self.draw_rect(x + dx, y + dy, 2, 2, rgba);
            }
        }
    }

    fn blend_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: [u8; 3], alpha: u16) {
        let inv = 255u16.saturating_sub(alpha);
        for dy in 0..h {
            let py = y + dy;
            if py < 0 || py >= HEIGHT as i32 {
                continue;
            }
            for dx in 0..w {
                let px = x + dx;
                if px < 0 || px >= WIDTH as i32 {
                    continue;
                }
                let offset = (py as usize * WIDTH + px as usize) * 4;
                for ch in 0..3 {
                    let dst = u16::from(self.buffer[offset + ch]);
                    let src = u16::from(rgb[ch]);
                    self.buffer[offset + ch] = ((dst * inv + src * alpha) / 255) as u8;
                }
            }
        }
    }

    fn apply_lighting(&mut self, player_sx: i32, player_sy: i32) {
        let cx = (player_sx + 8).clamp(16, WIDTH as i32 - 16) as f32;
        let cy = (player_sy + 8).clamp(16, HEIGHT as i32 - 16) as f32;
        let is_prison = self.map_id == LEVEL_PRISON_ID;
        let is_fog = !is_prison && self.current_weather == "Berawan";
        let is_rain = !is_prison && self.current_weather == "Hujan";
        let (inner_r, outer_r, min_brightness) = if self.lightning_flash > 0 && !is_prison {
            (180.0_f32, 300.0_f32, 0.94_f32)
        } else if is_prison {
            if self.generator_off {
                (56.0, 150.0, 0.36)
            } else {
                (68.0, 170.0, 0.46)
            }
        } else if is_fog {
            (68.0, 175.0, 0.56)
        } else if is_rain {
            (74.0, 185.0, 0.58)
        } else {
            (84.0, 196.0, 0.65)
        };
        let span = (outer_r - inner_r).max(1.0);
        let spotted = self.spotted;
        let hurt_boost = if self.game_over {
            58u8
        } else if self.hit_flash > 0 {
            42u8
        } else {
            0u8
        };

        for y in 0..HEIGHT {
            let dy = y as f32 - cy;
            for x in 0..WIDTH {
                let dx = x as f32 - cx;
                let dist = (dx * dx + dy * dy).sqrt();
                let t = ((dist - inner_r) / span).clamp(0.0, 1.0);
                let smooth = t * t * (3.0 - 2.0 * t);
                let shade = ((1.0 - (1.0 - min_brightness) * smooth) * 255.0) as u16;
                let offset = (y * WIDTH + x) * 4;

                for ch in 0..3 {
                    let mut val = ((u16::from(self.buffer[offset + ch]) * shade) / 255) as u8;
                    if self.lightning_flash > 0 {
                        let flash = if ch == 2 { 34 } else { 24 };
                        val = val.saturating_add(flash);
                    } else if is_fog && smooth > 0.25 {
                        // Kabut tipis kebiruan di tepi layar agar lingkungan sekitar tetap jelas
                        let fog = (smooth * 12.0) as u8;
                        val = val.saturating_add(fog);
                    }
                    self.buffer[offset + ch] = val;
                }

                if spotted {
                    let glow = ((255 - shade) / 5) as u8;
                    self.buffer[offset] = self.buffer[offset].saturating_add(glow);
                }
                if hurt_boost > 0 {
                    let edge_hurt = (((255 - shade) * u16::from(hurt_boost)) / 255) as u8;
                    self.buffer[offset] = self.buffer[offset].saturating_add(edge_hurt.max(hurt_boost / 3));
                }
            }
        }
    }

    fn draw_dashed_line(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        cam_x: i32,
        cam_y: i32,
        rgba: [u8; 4],
    ) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as i32;
        for i in 0..=steps {
            if (i / 3) % 2 == 0 {
                let t = i as f32 / steps as f32;
                let sx = (x0 + dx * t).round() as i32 - cam_x;
                let sy = (y0 + dy * t).round() as i32 - cam_y;
                self.draw_rect(sx, sy, 2, 2, rgba);
            }
        }
    }

    fn draw_glyph(&mut self, x: i32, y: i32, ch: &str, rgba: [u8; 4]) {
        let rows: [u8; 5] = match ch {
            "A" => [0b010, 0b101, 0b111, 0b101, 0b101],
            "B" => [0b110, 0b101, 0b110, 0b101, 0b110],
            "C" => [0b011, 0b100, 0b100, 0b100, 0b011],
            "D" => [0b110, 0b101, 0b101, 0b101, 0b110],
            "E" => [0b111, 0b100, 0b110, 0b100, 0b111],
            _ => [0; 5],
        };
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..3 {
                if (bits >> (2 - rx)) & 1 == 1 {
                    self.draw_rect(x + rx as i32 * 2, y + ry as i32 * 2, 2, 2, rgba);
                }
            }
        }
    }

    fn draw_prompt_badge(&mut self, sx: i32, sy: i32) {
        self.draw_rect(sx + 2, sy - 14, 12, 12, [26, 27, 38, 255]);
        self.draw_rect(sx + 3, sy - 13, 10, 10, [245, 210, 95, 255]);
        self.draw_glyph(sx + 5, sy - 13, "E", [26, 27, 38, 255]);
    }

    fn render(&mut self) {
        let (cols, rows) = self.map_dims();
        let (cam_x, cam_y) = self.camera_offset();

        for ty in 0..rows {
            for tx in 0..cols {
                let tile = match self.map_id.as_str() {
                    LEVEL_PRISON_ID => MAP_PRISON[ty][tx],
                    LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
                    LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
                    _ => MAP_VALLEY[ty][tx],
                };
                let (px, py) = (tx as i32 * 16 - cam_x, ty as i32 * 16 - cam_y);
                if px + 16 <= 0 || px >= WIDTH as i32 || py + 16 <= 0 || py >= HEIGHT as i32 {
                    continue;
                }
                let base_color = match tile {
                    1 => {
                        if self.map_id == LEVEL_COURTYARD_ID {
                            [38, 40, 52, 255]
                        } else {
                            [26, 29, 34, 255]
                        }
                    }
                    2 => [32, 43, 54, 255],
                    3 => [20, 34, 43, 255],
                    4 => [42, 31, 51, 255],
                    5 => [13, 23, 32, 255],
                    6 => {
                        if self.bridge_open {
                            [42, 31, 22, 255]
                        } else {
                            [13, 23, 32, 255]
                        }
                    }
                    7 => [28, 34, 48, 255],
                    8 => [70, 68, 60, 255],
                    9 => [70, 68, 60, 255],
                    10 => [34, 27, 20, 255],
                    11 => [31, 34, 39, 255],
                    12 => [18, 20, 25, 255],
                    13 => [25, 28, 34, 255],
                    14 => [28, 31, 37, 255],
                    15 => [14, 16, 22, 255],
                    16 => {
                        if self.gate_unlocked {
                            [24, 44, 34, 255]
                        } else {
                            [40, 22, 24, 255]
                        }
                    }
                    17 => [31, 34, 39, 255],
                    18 => [24, 31, 37, 255],
                    19 => [24, 29, 38, 255],
                    _ => [18, 33, 26, 255],
                };
                self.draw_rect(px, py, 16, 16, base_color);

                match tile {
                    0 => self.draw_dither(px, py, 16, 16, [22, 40, 31, 255]),
                    1 if self.map_id == LEVEL_COURTYARD_ID => {
                        // Detail bata menara batu
                        self.draw_rect(px, py + 7, 16, 1, [48, 50, 64, 255]);
                        self.draw_rect(px + 7, py, 1, 7, [48, 50, 64, 255]);
                        self.draw_rect(px + 3, py + 8, 1, 8, [48, 50, 64, 255]);
                    }
                    1 => self.draw_rect(px, py, 16, 1, [42, 45, 51, 255]),
                    2 => self.draw_dither(px, py, 16, 16, [40, 54, 68, 255]),
                    3 => {
                        // Penanda visual arah angin w = (0.3, 0.0) ke kanan
                        let wind_mark = [111, 138, 146, 255];
                        self.draw_rect(px + 3, py + 5, 8, 1, wind_mark);
                        self.draw_rect(px + 10, py + 4, 1, 3, wind_mark);
                        self.draw_rect(px + 5, py + 11, 8, 1, wind_mark);
                        self.draw_rect(px + 12, py + 10, 1, 3, wind_mark);
                    }
                    4 => {
                        // Tangga / portal perpindahan lantai
                        let step = [138, 90, 43, 255];
                        self.draw_rect(px + 2, py + 3, 12, 2, step);
                        self.draw_rect(px + 2, py + 7, 12, 2, step);
                        self.draw_rect(px + 2, py + 11, 12, 2, step);
                    }
                    5 => {
                        let wave = [29, 53, 71, 255];
                        self.draw_rect(px + 2, py + 4, 6, 1, wave);
                        self.draw_rect(px + 8, py + 11, 6, 1, wave);
                    }
                    6 => {
                        if self.bridge_open {
                            let rail = [58, 42, 28, 255];
                            let gap = [24, 18, 12, 255];
                            if ty == 7 {
                                self.draw_rect(px, py, 16, 2, rail);
                            }
                            if ty == 8 {
                                self.draw_rect(px, py + 14, 16, 2, rail);
                            }
                            self.draw_rect(px + 7, py + 2, 1, 12, gap);
                            self.draw_rect(px + 15, py + 2, 1, 12, gap);
                        } else {
                            let guide = [45, 80, 105, 255];
                            self.draw_rect(px + 2, py + 7, 4, 2, guide);
                            self.draw_rect(px + 10, py + 7, 4, 2, guide);
                        }
                    }
                    7 => {
                        // Panel / konsol kontrol jembatan
                        self.draw_rect(px + 2, py + 2, 12, 12, [36, 42, 58, 255]);
                        let screen = if self.bridge_open {
                            [61, 107, 79, 255]
                        } else {
                            [50, 90, 100, 255]
                        };
                        self.draw_rect(px + 4, py + 4, 8, 5, screen);
                        self.draw_rect(px + 5, py + 11, 6, 2, [138, 90, 43, 255]);
                    }
                    8 => {
                        // Pola ubin batu pelataran
                        self.draw_rect(px, py + 15, 16, 1, [172, 168, 152, 255]);
                        self.draw_rect(px + 15, py, 1, 16, [172, 168, 152, 255]);
                    }
                    9 => {
                        // Papan Informasi JTK POLBAN
                        self.draw_rect(px + 6, py + 10, 4, 5, [112, 74, 42, 255]);
                        self.draw_rect(px + 1, py + 2, 14, 9, [48, 86, 150, 255]);
                        self.draw_rect(px + 2, py + 3, 12, 7, [240, 244, 252, 255]);
                        self.draw_rect(px + 3, py + 4, 10, 2, [230, 165, 45, 255]);
                        self.draw_rect(px + 3, py + 7, 8, 1, [60, 82, 122, 255]);
                    }
                    10 => {
                        // Rawa berlumpur Nusakambangan (memperlambat gerak tahanan)
                        self.draw_dither(px, py, 16, 16, [44, 34, 24, 255]);
                        self.draw_rect(px + 2, py + 4, 5, 2, [24, 38, 32, 255]);
                        self.draw_rect(px + 9, py + 10, 5, 2, [24, 38, 32, 255]);
                    }
                    11 => {
                        // Lantai beton penjara dingin dengan nat & retakan halus
                        self.draw_rect(px, py + 15, 16, 1, [24, 26, 31, 255]);
                        self.draw_rect(px + 15, py, 1, 16, [24, 26, 31, 255]);
                        if (tx + ty * 3) % 5 == 0 {
                            self.draw_rect(px + 4, py + 6, 4, 1, [22, 24, 28, 255]);
                            self.draw_rect(px + 7, py + 7, 1, 3, [22, 24, 28, 255]);
                        }
                    }
                    12 => {
                        // Dinding beton penjara gelap bertumpuk + lampu darurat merah berkedip di beberapa kolom
                        self.draw_rect(px, py, 16, 2, [44, 48, 56, 255]);
                        self.draw_rect(px, py + 8, 16, 1, [12, 14, 18, 255]);
                        self.draw_rect(px + 7, py + 2, 1, 6, [12, 14, 18, 255]);
                        self.draw_rect(px + 3, py + 9, 1, 7, [12, 14, 18, 255]);
                        if (ty == 0 || ty == 12) && (tx == 8 || tx == 16 || tx == 24) {
                            let blink = (self.frame_tick / 28 + tx as u32) % 3 != 0;
                            let led = if blink && !self.generator_off {
                                [215, 52, 58, 255]
                            } else {
                                [78, 24, 28, 255]
                            };
                            self.draw_rect(px + 6, py + 12, 4, 2, led);
                        }
                    }
                    13 => {
                        // Jeruji besi sel berkarat (vertikal/horizontal mengikuti orientasi)
                        if ty == 9 {
                            self.draw_rect(px, py + 6, 16, 4, [58, 62, 70, 255]);
                            for bx in (2..16).step_by(4) {
                                self.draw_rect(px + bx, py + 4, 2, 8, [96, 84, 76, 255]);
                            }
                        } else {
                            self.draw_rect(px + 6, py, 4, 16, [44, 48, 54, 255]);
                            for by in (2..16).step_by(4) {
                                self.draw_rect(px + 4, py + by, 8, 2, [96, 84, 76, 255]);
                            }
                        }
                    }
                    14 => {
                        // Pintu jeruji Sel 01 (terkunci vs terbuka)
                        if self.cell_unlocked {
                            self.draw_rect(px + 2, py, 12, 2, [74, 82, 92, 255]);
                            self.draw_rect(px + 2, py + 14, 12, 2, [74, 82, 92, 255]);
                        } else {
                            self.draw_rect(px + 5, py, 6, 16, [52, 44, 40, 255]);
                            for by in (2..16).step_by(4) {
                                self.draw_rect(px + 3, py + by, 10, 2, [118, 98, 84, 255]);
                            }
                            self.draw_rect(px + 6, py + 6, 4, 4, [218, 174, 68, 255]);
                        }
                    }
                    15 => {
                        // Zona bayangan/ceruk sembunyi dari senter sipir
                        self.draw_dither(px, py, 16, 16, [9, 11, 16, 255]);
                        self.draw_rect(px + 1, py + 1, 14, 1, [20, 24, 34, 255]);
                    }
                    16 => {
                        // Gerbang besi blok timur menuju Area 1
                        if self.gate_unlocked {
                            self.draw_rect(px + 2, py + 2, 12, 12, [34, 74, 52, 255]);
                            self.draw_rect(px + 5, py + 6, 6, 4, [110, 224, 148, 255]);
                        } else {
                            self.draw_rect(px + 2, py, 12, 16, [68, 34, 36, 255]);
                            for bx in (3..14).step_by(3) {
                                self.draw_rect(px + bx, py, 2, 16, [112, 86, 82, 255]);
                            }
                            self.draw_rect(px + 4, py + 7, 8, 2, [225, 72, 78, 255]);
                        }
                    }
                    17 => {
                        // Furnitur penjara (kasur sel di kiri, meja arsip di kanan, mesin di selatan)
                        if tx <= 4 {
                            // Kasur besi tahanan kusam
                            self.draw_rect(px + 2, py + 2, 12, 12, [58, 52, 48, 255]);
                            self.draw_rect(px + 3, py + 3, 10, 3, [126, 122, 112, 255]);
                            self.draw_rect(px + 3, py + 6, 10, 7, [78, 66, 58, 255]);
                        } else if ty >= 14 {
                            // Mesin / pipa generator berkarat
                            self.draw_rect(px + 2, py + 2, 12, 12, [48, 52, 58, 255]);
                            self.draw_rect(px + 4, py + 4, 8, 3, [86, 66, 48, 255]);
                            self.draw_rect(px + 4, py + 9, 8, 3, [32, 36, 42, 255]);
                        } else {
                            // Rak arsip / meja pos jaga sipir
                            self.draw_rect(px + 1, py + 2, 14, 12, [68, 52, 38, 255]);
                            self.draw_rect(px + 3, py + 4, 10, 3, [146, 138, 120, 255]);
                            self.draw_rect(px + 3, py + 9, 10, 3, [54, 40, 28, 255]);
                        }
                    }
                    18 => {
                        // Beton lembap & genangan bocor mencekam
                        self.draw_dither(px, py, 16, 16, [19, 26, 33, 255]);
                        self.draw_rect(px + 3, py + 5, 7, 3, [16, 28, 38, 255]);
                        self.draw_rect(px + 5, py + 6, 3, 1, [46, 68, 86, 255]);
                    }
                    19 => {
                        // Konsol elektronik: Generator Selatan atau Panel Gerbang Timur
                        self.draw_rect(px + 2, py + 2, 12, 12, [34, 40, 52, 255]);
                        let active = if tx >= 25 {
                            self.gate_unlocked
                        } else {
                            !self.generator_off
                        };
                        let led = if active {
                            [72, 210, 126, 255]
                        } else {
                            [228, 74, 82, 255]
                        };
                        self.draw_rect(px + 4, py + 4, 8, 4, led);
                        self.draw_rect(px + 4, py + 10, 8, 2, [96, 106, 126, 255]);
                    }
                    _ => {}
                }
            }
        }

        match self.map_id.as_str() {
            LEVEL_PRISON_ID => self.render_prison_overlay(cam_x, cam_y),
            LEVEL_BRIDGE_ID => {
                self.render_bridge_overlay(cam_x, cam_y);
                self.render_kawuks(cam_x, cam_y);
            }
            LEVEL_COURTYARD_ID => self.render_courtyard_overlay(cam_x, cam_y),
            _ => self.render_kawuks(cam_x, cam_y),
        }

        // Pemain (tahanan)
        let player_sx = self.player_pos.x.round() as i32 - cam_x;
        let player_sy = self.player_pos.y.round() as i32 - cam_y;
        let moving = self.player_vel.norm() > 0.1;
        let player_sprite = if moving {
            TAHANAN_WALK[(self.frame_tick as usize / 8) % TAHANAN_WALK.len()]
        } else {
            TAHANAN_IDLE
        };
        self.draw_sprite(player_sx, player_sy, 16, player_sprite, self.player_vel.x < 0.0);

        // Opsi 4 - Visualisasi Vektor: arah kecepatan = player_vel * 12
        if self.player_vel.norm() > 1e-6 {
            let vel_vec = self.player_vel.scale(12.0);
            for i in 0..=10 {
                let f = i as f32 / 10.0;
                self.draw_rect(
                    player_sx + 8 + (vel_vec.x * f) as i32,
                    player_sy + 8 + (vel_vec.y * f) as i32,
                    2,
                    2,
                    [255, 255, 255, 255],
                );
            }
        }
        if self.map_id != LEVEL_PRISON_ID {
            self.render_weather_overlay();
        }
        self.apply_lighting(player_sx, player_sy);
    }

    fn draw_flashlight_cone(&mut self, origin: Vec2, dir: Vec2, range: f32, cam_x: i32, cam_y: i32, alerted: bool) {
        let f_dir = dir.normalize();
        if f_dir.norm() < 1e-6 {
            return;
        }
        let perp = Vec2::new(-f_dir.y, f_dir.x);
        let rgb = if alerted {
            [245, 78, 72]
        } else {
            [238, 214, 128]
        };
        // Gambar kerucut cahaya senter sepanjang vektor hadap, berhenti bila terhalang tembok
        let steps = (range / 6.0).ceil() as i32;
        for step in 1..=steps {
            let d = step as f32 * 6.0;
            let half_w = d * 0.44;
            let samples = ((half_w * 2.0) / 5.0).ceil().max(1.0) as i32;
            let alpha = if alerted { 64 } else { (44 - (step * 2).min(26)) as u16 };
            for s in 0..=samples {
                let frac = if samples == 0 {
                    0.0
                } else {
                    (s as f32 / samples as f32) * 2.0 - 1.0
                };
                let pt = origin.add(f_dir.scale(d)).add(perp.scale(half_w * frac));
                if !self.has_line_of_sight(origin, pt) {
                    continue;
                }
                let sx = pt.x.round() as i32 - cam_x - 2;
                let sy = pt.y.round() as i32 - cam_y - 2;
                self.blend_rect(sx, sy, 5, 5, rgb, alpha);
            }
        }
    }

    fn render_prison_overlay(&mut self, cam_x: i32, cam_y: i32) {
        // 1. Coretan dinding Sel 01 & bekas cakaran dinding utara
        let wx = PRISON_WALL_NOTE_POS.0 as i32 - cam_x;
        let wy = PRISON_WALL_NOTE_POS.1 as i32 - cam_y;
        self.draw_rect(wx + 3, wy + 5, 10, 6, [156, 146, 124, 255]);
        self.draw_rect(wx + 4, wy + 7, 7, 1, [68, 42, 38, 255]);
        self.draw_rect(wx + 4, wy + 9, 5, 1, [68, 42, 38, 255]);

        let cx = PRISON_CLAW_MARKS_POS.0 as i32 - cam_x;
        let cy = PRISON_CLAW_MARKS_POS.1 as i32 - cam_y;
        self.draw_rect(cx + 3, cy + 4, 2, 10, [138, 34, 38, 255]);
        self.draw_rect(cx + 7, cy + 3, 2, 11, [158, 38, 42, 255]);
        self.draw_rect(cx + 11, cy + 5, 2, 9, [138, 34, 38, 255]);

        // 2. Item prolog yang belum diambil (Berkas Bukti & Kartu Akses Sipir)
        if !self.has_evidence {
            let ex = PRISON_EVIDENCE_POS.0 as i32 - cam_x;
            let ey = PRISON_EVIDENCE_POS.1 as i32 - cam_y;
            self.draw_rect(ex + 3, ey + 3, 10, 10, [214, 196, 152, 255]);
            self.draw_rect(ex + 5, ey + 5, 6, 2, [196, 54, 58, 255]);
            self.draw_rect(ex + 5, ey + 8, 6, 1, [74, 68, 60, 255]);
        }
        if !self.has_keycard {
            let kx = PRISON_KEYCARD_POS.0 as i32 - cam_x;
            let ky = PRISON_KEYCARD_POS.1 as i32 - cam_y;
            let pulse = if (self.frame_tick / 14) % 2 == 0 {
                [125, 224, 255, 255]
            } else {
                [82, 178, 232, 255]
            };
            self.draw_rect(kx + 2, ky + 4, 12, 8, [26, 36, 52, 255]);
            self.draw_rect(kx + 3, ky + 5, 10, 6, pulse);
            self.draw_rect(kx + 4, ky + 6, 3, 3, [245, 212, 92, 255]);
        }

        // 3. NPC Tahanan Ramah: Pak Darma (Sel 02) & Napi Saksi (Sel 03)
        let dx = PRISON_DARMA_POS.0 as i32 - cam_x;
        let dy = PRISON_DARMA_POS.1 as i32 - cam_y;
        self.draw_sprite(dx, dy, 16, NAPI_SENIOR_IDLE, false);

        let sx = PRISON_SAKSI_POS.0 as i32 - cam_x;
        let sy = PRISON_SAKSI_POS.1 as i32 - cam_y;
        self.draw_sprite(sx, sy, 16, NAPI_SAKSI_IDLE, false);

        // 4. Kerucut senter + Sprite Sipir Patroli
        let range = if self.generator_off { 48.0 } else { 76.0 };
        let guards = self.guards.clone();
        for g in &guards {
            let origin = g.pos.add(Vec2::new(8.0, 8.0));
            self.draw_flashlight_cone(origin, g.dir, range, cam_x, cam_y, g.alerted);
        }
        for g in &guards {
            let gx = g.pos.x.round() as i32 - cam_x;
            let gy = g.pos.y.round() as i32 - cam_y;
            if gx + 16 < 0 || gx >= WIDTH as i32 || gy + 16 < 0 || gy >= HEIGHT as i32 {
                continue;
            }
            let frame = if g.pause_ticks > 0 {
                SIPIR_IDLE
            } else {
                SIPIR_WALK[(self.frame_tick as usize / 10) % SIPIR_WALK.len()]
            };
            self.draw_sprite(gx, gy, 16, frame, g.dir.x < 0.0);
            if g.alerted || g.detect_ticks > 0 {
                self.draw_rect(gx + 6, gy - 10, 4, 6, [255, 70, 70, 255]);
                self.draw_rect(gx + 6, gy - 2, 4, 2, [255, 70, 70, 255]);
            }
        }

        // 5. Indikator tombol 'E' di atas NPC/objek terdekat
        let nearby = self.get_nearby_interactable();
        let prompt_pos = match nearby.as_str() {
            "wall_note" => Some(PRISON_WALL_NOTE_POS),
            "darma" => Some(PRISON_DARMA_POS),
            "cell_door" => Some(PRISON_CELL_DOOR_POS),
            "saksi" => Some(PRISON_SAKSI_POS),
            "claw_marks" => Some(PRISON_CLAW_MARKS_POS),
            "generator" => Some(PRISON_GENERATOR_POS),
            "evidence" => Some(PRISON_EVIDENCE_POS),
            "keycard" => Some(PRISON_KEYCARD_POS),
            "gate_panel" => Some(PRISON_GATE_PANEL_POS),
            _ => None,
        };
        if let Some((ox, oy)) = prompt_pos {
            self.draw_prompt_badge(ox as i32 - cam_x, oy as i32 - cam_y);
        }
    }

    fn render_courtyard_overlay(&mut self, cam_x: i32, cam_y: i32) {
        let nearby = self.get_nearby_interactable();
        let anim_idx = (self.frame_tick as usize / 20) % 2;

        // 1. Trainer Menara (sprite penjaga menara Aseprite)
        let tx = COURTYARD_TRAINER_POS.0.round() as i32 - cam_x;
        let ty = COURTYARD_TRAINER_POS.1.round() as i32 - cam_y;
        self.draw_sprite(tx, ty, 16, PENJAGA_IDLE, false);

        // 2. Perahu Pelarian di dermaga timur (sprite Aseprite 24x16)
        let bx = COURTYARD_BOAT_POS.0.round() as i32 - cam_x;
        let by = COURTYARD_BOAT_POS.1.round() as i32 - cam_y;
        self.draw_sprite(bx, by, 24, PERAHU_IDLE[anim_idx], false);

        // 3. Slime liar di area rumput pelataran (sprite Aseprite 16x16)
        for &(slime_id, wx, wy) in &WILD_SLIME_SPAWNS {
            let sx = wx.round() as i32 - cam_x;
            let sy = wy.round() as i32 - cam_y;
            let frame = if slime_id == "slime_embun" {
                SLIME_EMBUN_IDLE[anim_idx]
            } else {
                SLIME_ANGIN_IDLE[anim_idx]
            };
            self.draw_sprite(sx, sy, 16, frame, false);

            if self.owned_slimes.contains(&slime_id) {
                self.draw_rect(sx + 6, sy, 4, 2, [245, 210, 80, 255]);
            }
        }

        // 4. Indikator tombol 'E' di atas objek terdekat
        match nearby.as_str() {
            "sign" => {
                let sx = COURTYARD_SIGN_POS.0.round() as i32 - cam_x;
                let sy = COURTYARD_SIGN_POS.1.round() as i32 - cam_y;
                self.draw_prompt_badge(sx, sy);
            }
            "trainer" => self.draw_prompt_badge(tx, ty),
            "boat" => self.draw_prompt_badge(bx + 4, by),
            other => {
                if let Some(wild_id) = other.strip_prefix("wild:") {
                    if let Some(&(_, wx, wy)) =
                        WILD_SLIME_SPAWNS.iter().find(|&&(id, _, _)| id == wild_id)
                    {
                        let sx = wx.round() as i32 - cam_x;
                        let sy = wy.round() as i32 - cam_y;
                        self.draw_prompt_badge(sx, sy);
                    }
                }
            }
        }
    }

    fn render_weather_overlay(&mut self) {
        match self.current_weather.as_str() {
            "Cerah" => {
                if self.map_id == LEVEL_COURTYARD_ID {
                    self.draw_rect(222, 4, 8, 8, [235, 200, 90, 255]);
                }
            }
            "Berawan" => {
                // Kabut tipis transparan melayang + ikon awan (tidak menutupi objek peta)
                let drift = (self.frame_tick / 4) as i32;
                for i in 0..4 {
                    let fx = ((i * 67 + drift) % (WIDTH as i32 + 44)) - 34;
                    let fy = 20 + i * 36;
                    self.blend_rect(fx, fy, 38, 4, [155, 168, 184], 28);
                }
                self.draw_rect(214, 6, 18, 6, [185, 194, 208, 255]);
                self.draw_rect(218, 3, 10, 4, [206, 214, 226, 255]);
            }
            "Hujan" => {
                self.tint_screen(-18, -12, 12);
                // Hujan deras animasi diagonal
                let offset = (self.frame_tick * 4) as i32;
                for i in 0..40 {
                    let rx = ((i * 23 + offset) % (WIDTH as i32)).abs();
                    let ry = ((i * 17 + offset * 2) % (HEIGHT as i32)).abs();
                    self.draw_rect(rx, ry, 1, 6, [155, 210, 250, 255]);
                }
            }
            _ => {}
        }
    }

    fn render_kawuks(&mut self, cam_x: i32, cam_y: i32) {
        let kawuks = self.kawuks.clone();
        for k in &kawuks {
            let tx = k.pos.x.round() as i32 - cam_x;
            let ty = k.pos.y.round() as i32 - cam_y;
            if tx + 24 < 0 || tx - 8 >= WIDTH as i32 || ty + 24 < 0 || ty - 16 >= HEIGHT as i32 {
                continue;
            }
            let distance = self.player_pos.sub(k.pos).norm();
            let frames: &[KawukFrame] = if k.attack_anim > 0 || (k.alerted && distance < 22.0) {
                &KAWUK_ATTACK
            } else if k.alerted || k.dir.norm() > 0.1 {
                &KAWUK_WALK
            } else {
                &KAWUK_IDLE
            };
            let interval = if k.alerted { 6 } else { 14 };
            let frame = frames[(self.frame_tick as usize / interval) % frames.len()];
            self.draw_sprite(tx - 4, ty - 8, 24, frame, k.dir.x < 0.0);

            // Opsi 4 - Visualisasi Vektor: arah hadap Kawuk = normalize(dir) * 20
            let face_vec = k.dir.normalize().scale(20.0);
            let face_color = if k.alerted {
                [255, 80, 80, 255]
            } else {
                [255, 235, 120, 255]
            };
            for i in 0..=10 {
                let f = i as f32 / 10.0;
                self.draw_rect(
                    tx + 8 + (face_vec.x * f) as i32,
                    ty + 8 + (face_vec.y * f) as i32,
                    2,
                    2,
                    face_color,
                );
            }

            if k.alerted {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
            }
        }
    }

    fn render_bridge_overlay(&mut self, cam_x: i32, cam_y: i32) {
        // 1. Item vektor A-D yang belum dipungut
        for (idx, &(ix, iy)) in VECTOR_ITEM_POSITIONS.iter().enumerate() {
            if !self.collected_vectors[idx] {
                let sx = ix.round() as i32 - cam_x;
                let sy = iy.round() as i32 - cam_y;
                self.draw_rect(sx + 1, sy + 1, 14, 14, [45, 35, 20, 255]);
                self.draw_rect(sx + 2, sy + 2, 12, 12, [245, 200, 75, 255]);
                self.draw_glyph(sx + 5, sy + 3, VECTOR_ITEMS[idx].0, [35, 25, 15, 255]);
            }
        }

        // 2. Titik grid koordinat halus di sekitar sungai & titik asal (0, 0)
        for gx in 0..=5 {
            for gy in -2..=3 {
                let (wx, wy) = Self::math_to_world(Vec2::new(gx as f32, gy as f32));
                let sx = wx.round() as i32 - cam_x;
                let sy = wy.round() as i32 - cam_y;
                self.draw_rect(sx, sy, 2, 2, [220, 240, 255, 255]);
            }
        }
        let ox = BRIDGE_ORIGIN_X.round() as i32 - cam_x;
        let oy = BRIDGE_ORIGIN_Y.round() as i32 - cam_y;
        self.draw_rect(ox - 3, oy, 7, 1, [255, 255, 255, 255]);
        self.draw_rect(ox, oy - 3, 1, 7, [255, 255, 255, 255]);

        // 3. Bendera target (4, 2) di tepi timur
        let (fx, fy) = Self::math_to_world(BRIDGE_TARGET);
        let flag_sx = fx.round() as i32 - cam_x;
        let flag_sy = fy.round() as i32 - cam_y;
        self.draw_rect(flag_sx - 3, flag_sy - 3, 7, 7, [255, 245, 150, 255]);
        self.draw_rect(flag_sx - 1, flag_sy - 1, 3, 3, [235, 50, 50, 255]);
        // Tiang & bendera merah
        self.draw_rect(flag_sx, flag_sy - 14, 2, 14, [245, 245, 245, 255]);
        self.draw_rect(flag_sx + 2, flag_sy - 14, 9, 6, [235, 55, 70, 255]);
        self.draw_rect(flag_sx + 4, flag_sy - 12, 4, 2, [255, 225, 110, 255]);

        // 4. Visualisasi percobaan terakhir (garis span 1D atau titik kombinasi linear)
        if let Some(attempt) = self.last_attempt {
            match attempt {
                BridgeAttempt::Dependent { dir } => {
                    let p0 = Self::math_to_world(dir.scale(-4.0));
                    let p1 = Self::math_to_world(dir.scale(6.0));
                    self.draw_dashed_line(p0.0, p0.1, p1.0, p1.1, cam_x, cam_y, [255, 85, 85, 255]);
                }
                BridgeAttempt::Coords {
                    v1_scaled,
                    v2_scaled,
                    reached,
                    matched,
                } => {
                    let p0 = (BRIDGE_ORIGIN_X, BRIDGE_ORIGIN_Y);
                    let p1 = Self::math_to_world(v1_scaled);
                    let p2 = Self::math_to_world(v1_scaled.add(v2_scaled));
                    self.draw_dashed_line(p0.0, p0.1, p1.0, p1.1, cam_x, cam_y, [255, 235, 95, 255]);
                    self.draw_dashed_line(p1.0, p1.1, p2.0, p2.1, cam_x, cam_y, [255, 145, 70, 255]);
                    let (rx, ry) = Self::math_to_world(reached);
                    let sx = rx.round() as i32 - cam_x;
                    let sy = ry.round() as i32 - cam_y;
                    if matched {
                        self.draw_rect(sx - 4, sy - 4, 9, 9, [70, 235, 120, 255]);
                        self.draw_rect(sx - 2, sy - 2, 5, 5, [255, 255, 255, 255]);
                    } else {
                        let miss = [255, 70, 70, 255];
                        for d in -3..=3 {
                            self.draw_rect(sx + d, sy + d, 2, 2, miss);
                            self.draw_rect(sx + d, sy - d, 2, 2, miss);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_puzzle_rejects_dependent_and_wrong_coords_then_opens_on_correct_basis() {
        let mut engine = GameEngine::new(32.0, 112.0, LEVEL_BRIDGE_ID, false, &[0, 1, 2, 3]);
        assert_eq!(engine.get_map_id(), LEVEL_BRIDGE_ID);
        assert!(!engine.is_bridge_open());
        assert_eq!(engine.get_vector_ids(), vec![0, 1, 2, 3]);

        // 3.2A: A=(1,2) dan B=(2,4) dependen -> ditolak
        let dep: serde_json::Value =
            serde_json::from_str(&engine.try_build_bridge(0, 1, 1.0, 1.0)).unwrap();
        assert_eq!(dep["ok"], false);
        assert_eq!(dep["status"], "dependent");
        assert!(!engine.is_bridge_open());

        // 3.2B: C=(1,1) dan D=(1,-1) dengan koefisien salah (1, 1) -> meleset dari (4, 2)
        let wrong: serde_json::Value =
            serde_json::from_str(&engine.try_build_bridge(2, 3, 1.0, 1.0)).unwrap();
        assert_eq!(wrong["ok"], false);
        assert_eq!(wrong["status"], "wrong_coords");
        assert!(wrong["message"]
            .as_str()
            .unwrap()
            .contains("Koordinat belum tepat"));
        assert!(!engine.is_bridge_open());

        // 3.2C: C=(1,1) dan D=(1,-1) dengan koefisien benar (3, 1) -> jembatan terbuka
        let ok: serde_json::Value =
            serde_json::from_str(&engine.try_build_bridge(2, 3, 3.0, 1.0)).unwrap();
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["status"], "opened");
        assert!(engine.is_bridge_open());

        // Urutan basis ditukar (D, C) dengan koordinat (1, 3) juga sah
        let mut engine2 = GameEngine::new(32.0, 112.0, LEVEL_BRIDGE_ID, false, &[2, 3]);
        let swapped: serde_json::Value =
            serde_json::from_str(&engine2.try_build_bridge(3, 2, 1.0, 3.0)).unwrap();
        assert_eq!(swapped["ok"], true);
        assert!(engine2.is_bridge_open());
    }

    #[test]
    fn river_blocks_until_bridge_opens_and_items_can_be_picked_up() {
        let mut engine = GameEngine::new(64.0, 48.0, LEVEL_BRIDGE_ID, false, &[]);
        engine.update();
        assert_eq!(engine.get_vector_ids(), vec![0]);

        assert!(engine.is_solid(180.0, 120.0));

        engine.collected_vectors = [true; 4];
        engine.try_build_bridge(2, 3, 3.0, 1.0);
        assert!(!engine.is_solid(180.0, 120.0));
        assert!(engine.is_solid(180.0, 40.0));

        let east_engine = GameEngine::new(256.0, 112.0, LEVEL_BRIDGE_ID, true, &[2, 3]);
        assert!(east_engine.is_on_east_bank());
    }

    #[test]
    fn wind_zone_and_level_switching_work() {
        let mut engine = GameEngine::new(80.0, 128.0, LEVEL_VALLEY_ID, false, &[]);
        engine.update();
        assert!((engine.get_pos_x() - 80.3).abs() < 1e-4);
        assert!((engine.get_pos_y() - 128.0).abs() < 1e-4);

        engine.set_level(LEVEL_BRIDGE_ID);
        assert_eq!(engine.get_map_id(), LEVEL_BRIDGE_ID);
        assert!((engine.get_pos_x() - 32.0).abs() < 1e-4);
        assert!((engine.get_pos_y() - 112.0).abs() < 1e-4);
    }

    #[test]
    fn courtyard_trainer_duel_matches_classroom_markov_steps() {
        let mut engine = GameEngine::new(160.0, 48.0, LEVEL_COURTYARD_ID, false, &[]);
        assert_eq!(engine.get_nearby_interactable(), "trainer");
        assert!(engine.set_active_slime("slime_bara"));

        let start: serde_json::Value =
            serde_json::from_str(&engine.interact("duel-test-1")).unwrap();
        assert_eq!(start["ok"], true);
        assert_eq!(start["kind"], "battle_start");
        assert_eq!(start["p_attack"], 1.0);
        assert_eq!(start["p_defend"], 0.0);

        // Giliran 1: x(1) = P * x(0) = (0.8, 0.2), stasioner pi = (0.6, 0.4)
        let turn1: serde_json::Value = serde_json::from_str(&engine.battle_step("attack")).unwrap();
        assert_eq!(turn1["ok"], true);
        assert_eq!(turn1["turn_no"], 1);
        assert!((turn1["p_attack"].as_f64().unwrap() - 0.8).abs() < 1e-12);
        assert!((turn1["p_defend"].as_f64().unwrap() - 0.2).abs() < 1e-12);
        assert!((turn1["stationary_attack"].as_f64().unwrap() - 0.6).abs() < 1e-12);
        assert!((turn1["stationary_defend"].as_f64().unwrap() - 0.4).abs() < 1e-12);
        assert!(matches!(
            turn1["enemy_action"].as_str(),
            Some("Serang" | "Bertahan")
        ));

        // Giliran 2: x(2) = P * x(1) = (0.7, 0.3)
        let turn2: serde_json::Value = serde_json::from_str(&engine.battle_step("defend")).unwrap();
        assert_eq!(turn2["ok"], true);
        assert_eq!(turn2["turn_no"], 2);
        assert!((turn2["p_attack"].as_f64().unwrap() - 0.7).abs() < 1e-12);
        assert!((turn2["p_defend"].as_f64().unwrap() - 0.3).abs() < 1e-12);
    }

    #[test]
    fn wild_slime_catch_requires_alive_and_at_most_half_max_hp() {
        let mut engine = GameEngine::new(160.0, 112.0, LEVEL_COURTYARD_ID, false, &[]);
        assert_eq!(engine.get_nearby_interactable(), "wild:slime_embun");
        engine.interact("wild-test-1");

        // HP penuh (36/36): tangkap harus ditolak
        let too_high: serde_json::Value =
            serde_json::from_str(&engine.battle_step("catch")).unwrap();
        assert_eq!(too_high["ok"], false);
        assert!(!engine.get_owned_slime_ids_csv().contains("slime_embun"));

        // Serang sampai HP <= 18 dan masih hidup
        let mut catchable = false;
        for _ in 0..5 {
            let step: serde_json::Value =
                serde_json::from_str(&engine.battle_step("attack")).unwrap();
            assert_eq!(step["ok"], true);
            if step["catchable"] == true {
                catchable = true;
                break;
            }
        }
        assert!(catchable, "Slime Embun harus masuk rentang HP <= 50%");

        let caught: serde_json::Value =
            serde_json::from_str(&engine.battle_step("catch")).unwrap();
        assert_eq!(caught["ok"], true);
        assert_eq!(caught["outcome"], "caught");
        assert_eq!(caught["caught_slime_id"], "slime_embun");
        assert!(engine.get_owned_slime_ids_csv().contains("slime_embun"));
    }

    #[test]
    fn courtyard_sign_and_weather_markov_chain_work() {
        let mut engine = GameEngine::new(64.0, 48.0, LEVEL_COURTYARD_ID, false, &[]);
        assert_eq!(engine.get_nearby_interactable(), "sign");

        let sign: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(sign["ok"], true);
        assert_eq!(sign["kind"], "sign");
        assert!(sign["title"].as_str().unwrap().contains("JTK POLBAN"));

        assert_eq!(engine.get_weather(), "Cerah");
        let w1: serde_json::Value = serde_json::from_str(&engine.advance_weather()).unwrap();
        let sum = w1["p_cerah"].as_f64().unwrap()
            + w1["p_berawan"].as_f64().unwrap()
            + w1["p_hujan"].as_f64().unwrap();
        assert!((sum - 1.0).abs() < 1e-12);
        assert!(WEATHERS.contains(&w1["current"].as_str().unwrap()));
        assert_eq!(engine.get_weather(), w1["current"].as_str().unwrap());
    }

    #[test]
    fn kawuk_chases_and_damages_player_until_game_over_and_respawn_recovers() {
        // Tempatkan pemain tepat di depan Kawuk utama Area 1 (176, 96)
        let mut engine = GameEngine::new(160.0, 96.0, LEVEL_VALLEY_ID, false, &[]);
        assert_eq!(engine.get_survival_hp(), 100);
        assert!(!engine.is_game_over());

        for _ in 0..400 {
            engine.update();
            if engine.is_game_over() {
                break;
            }
        }
        assert!(engine.is_game_over(), "Serangan Kawuk berulang harus memicu Game Over");
        assert_eq!(engine.get_survival_hp(), 0);

        engine.respawn_level();
        assert!(!engine.is_game_over());
        assert_eq!(engine.get_survival_hp(), 100);
    }

    #[test]
    fn mud_tile_slows_player_movement_in_area_2() {
        // Tile rawa (10) ada di baris 5, kolom 5 (x=80, y=80) pada MAP_BRIDGE
        let mut engine = GameEngine::new(80.0, 80.0, LEVEL_BRIDGE_ID, false, &[]);
        engine.set_input(BTN_RIGHT);
        engine.update();
        assert!(engine.is_in_mud());
        assert!((engine.get_pos_x() - 80.75).abs() < 1e-4);
    }

    #[test]
    fn escape_boat_in_courtyard_triggers_victory_without_breaking_bab5() {
        let mut engine = GameEngine::new(192.0, 80.0, LEVEL_COURTYARD_ID, false, &[]);
        assert_eq!(engine.get_nearby_interactable(), "boat");
        let res: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(res["ok"], true);
        assert_eq!(res["kind"], "escape");
        assert_eq!(res["true_ending"], false);
        assert!(engine.is_escaped());
        assert!(!engine.is_game_over());
    }

    #[test]
    fn prison_prologue_quest_unlocks_cell_and_gate_to_area_1_and_true_ending() {
        let mut engine = GameEngine::new(32.0, 112.0, LEVEL_PRISON_ID, false, &[]);
        assert_eq!(engine.get_map_id(), LEVEL_PRISON_ID);
        // Pintu Sel 01 (80, 112) awalnya terkunci (solid)
        assert!(engine.is_solid(80.0, 112.0));

        // Dekati jeruji bawah Sel 01 -> bicara dengan Pak Darma untuk Kawat Kunci
        engine.player_pos = Vec2::new(32.0, 128.0);
        assert_eq!(engine.get_nearby_interactable(), "darma");
        let darma: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(darma["ok"], true);
        assert_eq!(darma["kind"], "dialogue");
        assert_eq!(darma["item_gained"], "Kawat Pembuka Kunci");

        // Buka pintu Sel 01
        engine.player_pos = Vec2::new(64.0, 112.0);
        assert_eq!(engine.get_nearby_interactable(), "cell_door");
        engine.interact("");
        assert!(!engine.is_solid(80.0, 112.0));

        // Ambil Berkas Bukti & Kartu Akses di Ruang Arsip Timur Laut
        engine.player_pos = Vec2::new(432.0, 32.0);
        assert_eq!(engine.get_nearby_interactable(), "evidence");
        engine.interact("");
        assert!(engine.has_evidence());

        engine.player_pos = Vec2::new(432.0, 96.0);
        assert_eq!(engine.get_nearby_interactable(), "keycard");
        engine.interact("");

        // Buka Panel Gerbang Timur -> gerbang (480, 224) terbuka
        assert!(engine.is_solid(480.0, 224.0));
        engine.player_pos = Vec2::new(448.0, 192.0);
        assert_eq!(engine.get_nearby_interactable(), "gate_panel");
        engine.interact("");
        assert!(!engine.is_solid(480.0, 224.0));

        // Melangkah melewati gerbang timur memindahkan pemain ke Area 1 (vector_valley)
        engine.player_pos = Vec2::new(480.0, 224.0);
        engine.portal_cooldown = 0;
        engine.update();
        assert_eq!(engine.get_map_id(), LEVEL_VALLEY_ID);
        assert!(engine.consume_prison_escaped_notice());

        // Berkas Bukti tetap aktif hingga Area 3 -> memicu True Ending di perahu
        engine.set_level(LEVEL_COURTYARD_ID);
        engine.player_pos = Vec2::new(192.0, 80.0);
        let esc: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(esc["true_ending"], true);
    }

    #[test]
    fn prison_guard_flashlight_respects_walls_and_generator_dimmer() {
        let mut engine = GameEngine::new(32.0, 112.0, LEVEL_PRISON_ID, false, &[]);
        // Sipir 1 di (112, 64) tidak boleh melihat menembus dinding Sel 01 ke (32, 112)
        assert!(!engine.has_line_of_sight(Vec2::new(120.0, 72.0), Vec2::new(40.0, 120.0)));

        // Di koridor terbuka pada garis lurus yang sama, garis pandang terbuka
        assert!(engine.has_line_of_sight(Vec2::new(120.0, 72.0), Vec2::new(200.0, 72.0)));

        // Generator selatan bisa dimatikan
        engine.player_pos = Vec2::new(208.0, 272.0);
        assert_eq!(engine.get_nearby_interactable(), "generator");
        engine.interact("");
        let state: serde_json::Value =
            serde_json::from_str(&engine.get_prison_state_json()).unwrap();
        assert_eq!(state["generator_off"], true);

        // Semua sipir mulai di tile berjalan (tidak nyangkut tembok)
        for g in &engine.guards {
            assert!(!engine.hits_wall(g.pos.x, g.pos.y));
        }
    }
}
