mod basis;
mod linalg;
mod markov;
mod prison_maps;
mod matrix_lab;
mod slimes;
mod sprites;
mod vector_items;
mod world;

use basis::{coordinates_in_basis, determinant, spans_plane};
use linalg::{trainer_can_see, Vec2};
use markov::{advance, sample, stationary, Distribution, Transition};
use prison_maps::{
    BRAZIERS_PRISON_BLOCK, BRAZIERS_PRISON_CAVES, BRAZIERS_PRISON_HALL, CAVES_CLAW_MARKS_POS,
    CAVES_STAIRS_POS, HALL_GENERATOR_POS, HALL_WELL_LORE_POS, LEVEL_CAVES_ID, LEVEL_HALL_ID,
    LEVEL_PRISON_ID, MAP_PRISON_BLOCK, MAP_PRISON_CAVES, MAP_PRISON_HALL, PRISON_CELL_DOOR_POS,
    PRISON_COLS, PRISON_DARMA_POS, PRISON_EVIDENCE_POS, PRISON_GATE_PANEL_POS, PRISON_HEARTH_POS,
    PRISON_INTERACT_RANGE, PRISON_KEYCARD_POS, PRISON_ROWS, PRISON_SAKSI_POS, PRISON_WALL_NOTE_POS,
};
use serde::{Deserialize, Serialize};
use slimes::{slime_by_id, weather_index, DEFAULT_WEATHER, SLIME_CATALOG, WEATHERS};
use sprites::{
    KawukFrame, KAWUK_ATTACK, KAWUK_IDLE, KAWUK_WALK, NAPI_SAKSI_IDLE, NAPI_SENIOR_IDLE,
    OBOR_FIRE, PENJAGA_IDLE, PERAHU_IDLE, SIPIR_IDLE, SIPIR_WALK, SLIME_ANGIN_IDLE,
    SLIME_EMBUN_IDLE, TAHANAN_IDLE, TAHANAN_WALK,
};
use std::collections::HashMap;
use vector_items::VECTOR_ITEMS;
use wasm_bindgen::prelude::*;
use world::{level, DEFAULT_LEVEL_ID};

const DEFAULT_WIDTH: usize = 240;
const DEFAULT_HEIGHT: usize = 160;

const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const WIND_FORCE: Vec2 = Vec2 { x: 0.3, y: 0.0 };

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
    zone: String,
    has_lockpick: bool,
    cell_unlocked: bool,
    has_keycard: bool,
    has_evidence: bool,
    generator_off: bool,
    gate_unlocked: bool,
    in_shadow: bool,
    guard_alert_ratio: f32,
}

#[derive(Serialize)]
struct MinimapMarker {
    tx: usize,
    ty: usize,
    kind: &'static str,
}

#[derive(Serialize)]
struct MinimapSnapshot {
    map_id: String,
    cols: usize,
    rows: usize,
    player_tx: usize,
    player_ty: usize,
    tiles: Vec<u8>,
    explored: Vec<u8>,
    markers: Vec<MinimapMarker>,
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
    match map_id {
        LEVEL_PRISON_ID => vec![
            // Sipir 1: Patroli Koridor Blok Sel Barat-Tengah
            GuardNpc::new(
                &[
                    (112.0, 80.0),
                    (352.0, 80.0),
                    (352.0, 160.0),
                    (112.0, 160.0),
                ],
                (1.0, 0.0),
            ),
            // Sipir 2: Patroli Koridor Dapur / Kantor Kepala Sipir
            GuardNpc::new(
                &[
                    (112.0, 240.0),
                    (352.0, 240.0),
                    (352.0, 288.0),
                    (112.0, 288.0),
                ],
                (1.0, 0.0),
            ),
        ],
        LEVEL_HALL_ID => vec![
            // Sipir Elit 1: Patroli Aula Tengah Oktagonal
            GuardNpc::new(
                &[
                    (144.0, 80.0),
                    (208.0, 80.0),
                    (208.0, 192.0),
                    (144.0, 192.0),
                ],
                (1.0, 0.0),
            ),
            // Sipir Elit 2: Penjaga Aula Sumur 4 Pilar Timur Laut
            GuardNpc::new(
                &[
                    (336.0, 64.0),
                    (432.0, 64.0),
                    (432.0, 144.0),
                    (336.0, 144.0),
                ],
                (0.0, 1.0),
            ),
        ],
        _ => Vec::new(),
    }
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
        LEVEL_CAVES_ID => vec![
            // 1 Ekor Kawuk Pengintai di ruang tengah Labirin Gua Bawah Tanah (pertemuan perdana!)
            KawukEnemy::new((288.0, 128.0), (288.0, 224.0), (0.0, 1.0), false),
        ],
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
    fb_width: usize,
    fb_height: usize,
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
    explored_maps: HashMap<String, Vec<u8>>,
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
            fb_width: DEFAULT_WIDTH,
            fb_height: DEFAULT_HEIGHT,
            buffer: vec![0; DEFAULT_WIDTH * DEFAULT_HEIGHT * 4],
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
            explored_maps: HashMap::new(),
        };
        engine.mark_explored();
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

    pub fn get_fb_width(&self) -> usize {
        self.fb_width
    }

    pub fn get_fb_height(&self) -> usize {
        self.fb_height
    }

    /// Mengubah ukuran framebuffer piksel agar game tampil penuh selayar tanpa piksel melar.
    pub fn resize_viewport(&mut self, width: usize, height: usize) {
        let w = width.clamp(240, 560);
        let h = height.clamp(160, 360);
        if w != self.fb_width || h != self.fb_height {
            self.fb_width = w;
            self.fb_height = h;
            self.buffer.resize(w * h * 4, 0);
        }
        self.render();
    }

    pub fn is_prison_zone(&self) -> bool {
        matches!(
            self.map_id.as_str(),
            LEVEL_PRISON_ID | LEVEL_HALL_ID | LEVEL_CAVES_ID
        )
    }

    /// Mereset seluruh state sesi WASM kembali ke awal (Sel 01 Blok Isolasi Penjara).
    pub fn reset_all(&mut self) {
        let starter_slimes: Vec<&'static str> = SLIME_CATALOG
            .iter()
            .filter(|s| s.is_starter)
            .map(|s| s.id)
            .collect();
        self.owned_slimes = starter_slimes;
        self.active_slime_id = self.owned_slimes.first().copied().unwrap_or("slime_tunas");
        self.current_weather = DEFAULT_WEATHER.to_string();
        self.bridge_open = false;
        self.collected_vectors = [false; 4];
        self.last_attempt = None;
        self.active_battle = None;
        self.has_lockpick = false;
        self.cell_unlocked = false;
        self.has_keycard = false;
        self.has_evidence = false;
        self.generator_off = false;
        self.gate_unlocked = false;
        self.dialogue_paused = false;
        self.prison_escaped_notice = false;
        self.explored_maps.clear();
        self.set_level(DEFAULT_LEVEL_ID);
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
            zone: self.map_id.clone(),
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

    /// Mengembalikan data minimap dengan fog-of-war (tile yang sudah dieksplorasi) dalam JSON.
    pub fn get_minimap_json(&self) -> String {
        let (cols, rows) = self.map_dims();
        let mut tiles = Vec::with_capacity(cols * rows);
        for ty in 0..rows {
            for tx in 0..cols {
                let t = match self.map_id.as_str() {
                    LEVEL_PRISON_ID => MAP_PRISON_BLOCK[ty][tx],
                    LEVEL_HALL_ID => MAP_PRISON_HALL[ty][tx],
                    LEVEL_CAVES_ID => MAP_PRISON_CAVES[ty][tx],
                    LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
                    LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
                    _ => MAP_VALLEY[ty][tx],
                };
                tiles.push(t);
            }
        }
        let explored = self
            .explored_maps
            .get(&self.map_id)
            .cloned()
            .unwrap_or_else(|| vec![0; cols * rows]);
        let player_tx = ((self.player_pos.x + 8.0).floor() as i32)
            .div_euclid(16)
            .clamp(0, (cols - 1) as i32) as usize;
        let player_ty = ((self.player_pos.y + 8.0).floor() as i32)
            .div_euclid(16)
            .clamp(0, (rows - 1) as i32) as usize;

        let mut markers = Vec::new();
        match self.map_id.as_str() {
            LEVEL_PRISON_ID => {
                markers.push(MinimapMarker { tx: 2, ty: 10, kind: "npc" });
                if !self.has_keycard {
                    markers.push(MinimapMarker { tx: 9, ty: 19, kind: "item" });
                }
                if !self.has_evidence {
                    markers.push(MinimapMarker { tx: 3, ty: 19, kind: "evidence" });
                }
                markers.push(MinimapMarker { tx: 28, ty: 8, kind: "exit" });
                markers.push(MinimapMarker { tx: 28, ty: 17, kind: "exit" });
            }
            LEVEL_HALL_ID => {
                markers.push(MinimapMarker { tx: 24, ty: 6, kind: "lore" });
                markers.push(MinimapMarker { tx: 27, ty: 2, kind: "item" });
                markers.push(MinimapMarker { tx: 28, ty: 9, kind: "exit" });
                markers.push(MinimapMarker { tx: 28, ty: 17, kind: "exit" });
            }
            LEVEL_CAVES_ID => {
                markers.push(MinimapMarker { tx: 12, ty: 4, kind: "lore" });
                markers.push(MinimapMarker {
                    tx: (CAVES_STAIRS_POS.0 as usize / 16).min(cols - 1),
                    ty: (CAVES_STAIRS_POS.1 as usize / 16).min(rows - 1),
                    kind: "exit",
                });
                for k in &self.kawuks {
                    markers.push(MinimapMarker {
                        tx: ((k.pos.x + 8.0) as usize / 16).min(cols - 1),
                        ty: ((k.pos.y + 8.0) as usize / 16).min(rows - 1),
                        kind: "enemy",
                    });
                }
            }
            _ => {}
        }

        let snap = MinimapSnapshot {
            map_id: self.map_id.clone(),
            cols,
            rows,
            player_tx,
            player_ty,
            tiles,
            explored,
            markers,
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

    /// Mengembalikan objek interaktif terdekat di Area 0 (Prolog Penjara 0A/0B/0C) atau Area 3 (Pelataran Menara).
    pub fn get_nearby_interactable(&self) -> String {
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut best: Option<(f32, String)> = None;

        if self.is_prison_zone() {
            let mut candidates: Vec<(&str, f32, f32, f32)> = Vec::new();
            match self.map_id.as_str() {
                LEVEL_PRISON_ID => {
                    candidates.push(("wall_note", PRISON_WALL_NOTE_POS.0, PRISON_WALL_NOTE_POS.1, 28.0));
                    candidates.push(("darma", PRISON_DARMA_POS.0, PRISON_DARMA_POS.1, PRISON_INTERACT_RANGE));
                    candidates.push(("saksi", PRISON_SAKSI_POS.0, PRISON_SAKSI_POS.1, PRISON_INTERACT_RANGE));
                    candidates.push(("hearth", PRISON_HEARTH_POS.0, PRISON_HEARTH_POS.1, 28.0));
                    candidates.push(("gate_panel", PRISON_GATE_PANEL_POS.0, PRISON_GATE_PANEL_POS.1, 28.0));
                    if !self.cell_unlocked {
                        candidates.push(("cell_door", PRISON_CELL_DOOR_POS.0, PRISON_CELL_DOOR_POS.1, 28.0));
                    }
                    if !self.has_evidence {
                        candidates.push(("evidence", PRISON_EVIDENCE_POS.0, PRISON_EVIDENCE_POS.1, 26.0));
                    }
                    if !self.has_keycard {
                        candidates.push(("keycard", PRISON_KEYCARD_POS.0, PRISON_KEYCARD_POS.1, 26.0));
                    }
                }
                LEVEL_HALL_ID => {
                    candidates.push(("well_lore", HALL_WELL_LORE_POS.0, HALL_WELL_LORE_POS.1, 32.0));
                    candidates.push(("generator", HALL_GENERATOR_POS.0, HALL_GENERATOR_POS.1, 28.0));
                }
                LEVEL_CAVES_ID => {
                    candidates.push(("claw_marks", CAVES_CLAW_MARKS_POS.0, CAVES_CLAW_MARKS_POS.1, 30.0));
                }
                _ => {}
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

    /// Menjalankan interaksi tombol `E` dengan objek terdekat (Area 0 Prolog Penjara 0A/0B/0C atau Area 3 Pelataran Menara).
    pub fn interact(&mut self, battle_id: &str) -> String {
        let nearby = self.get_nearby_interactable();
        if nearby.is_empty() {
            let msg = if self.is_prison_zone() {
                "Dekati NPC, pintu sel, sumur, panel, atau jejak misterius lalu tekan E."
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

        if self.is_prison_zone() {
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
            self.enter_level_at(lvl.id, lvl.spawn_x, lvl.spawn_y);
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
        self.in_shadow = self.is_prison_zone() && tile == 15;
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
        self.mark_explored();

        if self.player_vel.norm() > 0.35 && self.frame_tick % 16 == 0 {
            self.audio_events |= AUDIO_STEP;
        }

        if self.portal_cooldown > 0 {
            self.portal_cooldown -= 1;
        }

        let center_tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        let center_tx = ((self.player_pos.x + 8.0).floor() as i32).div_euclid(16);
        let center_ty = ((self.player_pos.y + 8.0).floor() as i32).div_euclid(16);

        if self.portal_cooldown == 0 {
            if self.map_id == LEVEL_PRISON_ID && center_tile == 16 && self.gate_unlocked {
                // Gerbang Utama Blok Sel -> Sisi barat Aula Tengah Oktagonal (`prison_hall`)
                self.enter_level_at(LEVEL_HALL_ID, 32.0, 144.0);
                return;
            }
            if self.map_id == LEVEL_PRISON_ID && center_tile == 27 {
                // Jalur Servis/Dapur Selatan -> Sisi barat Saluran Air Selatan (`prison_hall`)
                self.enter_level_at(LEVEL_HALL_ID, 32.0, 272.0);
                return;
            }
            if self.map_id == LEVEL_HALL_ID && center_tile == 27 {
                if center_tx <= 2 {
                    if center_ty < 14 {
                        self.enter_level_at(LEVEL_PRISON_ID, 432.0, 144.0);
                    } else {
                        self.enter_level_at(LEVEL_PRISON_ID, 432.0, 272.0);
                    }
                    return;
                } else if center_tx >= 27 {
                    if center_ty < 14 {
                        self.enter_level_at(LEVEL_CAVES_ID, 32.0, 144.0);
                    } else {
                        self.enter_level_at(LEVEL_CAVES_ID, 32.0, 272.0);
                    }
                    return;
                }
            }
            if self.map_id == LEVEL_CAVES_ID && center_tile == 27 && center_tx <= 2 {
                if center_ty < 14 {
                    self.enter_level_at(LEVEL_HALL_ID, 432.0, 144.0);
                } else {
                    self.enter_level_at(LEVEL_HALL_ID, 432.0, 272.0);
                }
                return;
            }
            if self.map_id == LEVEL_CAVES_ID && center_tile == 28 {
                // Tangga Spiral Batu Keluar Gua -> Area 1 (`vector_valley`)
                self.prison_escaped_notice = true;
                self.audio_events |= AUDIO_ALARM;
                self.set_level(LEVEL_VALLEY_ID);
                return;
            }
            if center_tile == 4 {
                let target_level = match self.map_id.as_str() {
                    LEVEL_VALLEY_ID => LEVEL_BRIDGE_ID,
                    LEVEL_BRIDGE_ID => LEVEL_COURTYARD_ID,
                    _ => LEVEL_VALLEY_ID,
                };
                self.set_level(target_level);
                return;
            }
        }

        if self.map_id == LEVEL_PRISON_ID || self.map_id == LEVEL_HALL_ID {
            self.update_prison_guards();
        } else if self.map_id == LEVEL_CAVES_ID {
            self.update_kawuk_pack();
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

    fn enter_level_at(&mut self, map_id: &str, spawn_x: f32, spawn_y: f32) {
        if let Some(lvl) = level(map_id) {
            self.map_id = lvl.id.to_string();
            let (x, y) = if lvl.contains(spawn_x, spawn_y) {
                (spawn_x, spawn_y)
            } else {
                (lvl.spawn_x, lvl.spawn_y)
            };
            self.player_pos = Vec2::new(x, y);
            self.player_vel = Vec2::new(0.0, 0.0);
            self.spotted = false;
            self.active_battle = None;
            self.portal_cooldown = 24;
            self.kawuks = spawn_kawuks_for_level(lvl.id);
            self.guards = spawn_guards_for_level(lvl.id);
            if !self.is_prison_zone() {
                self.survival_hp = SURVIVAL_MAX_HP;
            }
            self.game_over = false;
            self.escaped = false;
            self.hit_flash = 0;
            self.in_mud = false;
            self.in_shadow = false;
            self.dialogue_paused = false;
            self.nearest_kawuk_dist = 999.0;
            self.mark_explored();
            self.render();
        }
    }

    fn mark_explored(&mut self) {
        let (cols, rows) = self.map_dims();
        let entry = self
            .explored_maps
            .entry(self.map_id.clone())
            .or_insert_with(|| vec![0; cols * rows]);
        if entry.len() != cols * rows {
            *entry = vec![0; cols * rows];
        }
        let ptx = ((self.player_pos.x + 8.0).floor() as i32).div_euclid(16);
        let pty = ((self.player_pos.y + 8.0).floor() as i32).div_euclid(16);
        let radius = 4i32;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius + 2 {
                    let tx = ptx + dx;
                    let ty = pty + dy;
                    if tx >= 0 && tx < cols as i32 && ty >= 0 && ty < rows as i32 {
                        entry[ty as usize * cols + tx as usize] = 1;
                    }
                }
            }
        }
    }

    fn interact_prison(&mut self, target: &str) -> String {
        let res = match target {
            "wall_note" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Coretan Dinding Sel 01",
                role: "Catatan Tahanan Sebelumnya",
                pages: vec![
                    "\"Sudah 7 nama hilang dari Blok Sel Tua bulan ini. Mereka diseret melewati Aula Oktagonal ke arah sumur dan gua timur...\"",
                    "\"Katanya di dalam Labirin Gua Bawah Tanah ada jalur tangga spiral menuju luar pulau, tapi sesuatu yang buas berkeliaran di dalam gelap.\"",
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
                            "\"Psst... bangun, Nak! Barusan petir menyambar gardu luar. Lampu blok melemah, tapi jangan berdiam diri di sel!\"",
                            "\"Namamu masuk urutan teratas Daftar Pemindahan Tengah Malam di Kantor Kepala Sipir. Mereka hendak membuangmu ke gua bawah tanah sarang 'Kawuk'!\"",
                            "\"Ambil Kawat Kunci ini lewat jeruji. Buka Sel 01, lalu pilih jalanmu: ambil Kartu Akses & Berkas Bukti di Kantor Kepala Sipir (barat bawah) untuk membuka Gerbang Utama, atau menyelinap lewat Lorong Servis selatan di balik dapur!\"",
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
                            "\"Buka pintu kanan Sel 01 pakai Kawat Kunci. Tekan M kapan saja untuk membuka denah penjara (minimap).\"",
                            "\"Kantor Kepala Sipir ada di pojok barat bawah dekat dapur—di sana tersimpan Kartu Akses dan Berkas Bukti kasusmu.\"",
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
                            "*KLIK!* Gembok berkarat Sel 01 berhasil dicongkel. Koridor Blok Sel yang gelap kini terbuka di hadapanmu.",
                            "Waspadai sorotan senter Sipir Patroli! Sembunyi di ceruk bayangan gelap atau menyusuri dapur & barak di selatan.",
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
                            "Gembok besi ini terkunci rapat dari luar. Dekati jeruji bawah Sel 01 dan bicara dengan Pak Darma di Sel 02 (tekan E).",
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
                    "\"Dengar baik-baik! Di selatan setelah dapur ada jalur servis sempit menuju Saluran Air Bawah Tanah—bisa dipakai melewati Aula Oktagonal tanpa kartu akses!\"",
                    "\"Tapi di Aula Sumur timur laut ada Tuas Generator untuk meredupkan lampu senter sipir. Hati-hati kalau sudah masuk Labirin Gua Timur... aku sering mendengar geraman Kawuk dari sana!\"",
                ],
                item_gained: None,
            },
            "hearth" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Tungku Dapur Penjara",
                role: "Kantin Blok Barat",
                pages: vec![
                    "Bara api di tungku batu masih menyala redup, memancarkan cahaya jingga hangat ke meja makan kayu yang kosong.",
                    "Di sebelah barat daya dapur terdapat pintu menuju Kantor Kepala Sipir, sedangkan lorong timur mengarah ke Jalur Servis Saluran Air.",
                ],
                item_gained: None,
            },
            "well_lore" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Sumur Batu 4 Pilar",
                role: "Aula Timur Laut",
                pages: vec![
                    "Dari dasar sumur yang hitam pekat tercium bau lumpur rawa dan air laut yang menyengat.",
                    "Ukiran di bibir sumur berbunyi: \"Terowongan di timur menembus akar Pulau Nusakambangan. Hanya yang berani melewati sarang Kawuk yang dapat mencapai tangga spiral keluar.\"",
                ],
                item_gained: None,
            },
            "claw_marks" => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Bekas Cakaran & Catatan Korban Gua",
                role: "Labirin Gua Bawah Tanah",
                pages: vec![
                    "Tiga guratan cakar dalam merobek batu gua di dekat sisa pakaian tahanan yang robek. Bau amis hutan sangat pekat di lorong ini.",
                    "\"Seekor Kawuk Pengintai berpatroli di ruang gua tengah! Manfaatkan pulau batu atau lorong sempit untuk memutar dan capai Tangga Spiral Batu di ujung tenggara!\"",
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
                        speaker: "Tuas Generator Timur Laut",
                        role: "Listrik Penjara Diredupkan",
                        pages: vec![
                            "*KLANK! BZZZT...* Generator cadangan dimatikan! Jangkauan senter seluruh Sipir Patroli kini memendek drastis (76 px → 48 px).",
                        ],
                        item_gained: None,
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Tuas Generator Timur Laut",
                        role: "Listrik Menyala Kembali",
                        pages: vec![
                            "Generator cadangan dinyalakan kembali. Jangkauan senter sipir kembali normal.",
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
                    role: "Kantor Kepala Sipir — Item True Ending",
                    pages: vec![
                        "Di laci meja Kepala Sipir Anda menemukan map berstempel merah: namamu tertulis di baris pertama \"PEMINDAHAN TENGAH MALAM — GUA TIMUR\".",
                        "Di baliknya terselip bukti rekayasa kasus yang membuktikan ketidakbersalahanmu! Bawa berkas ini hingga Perahu Pelarian di Area 3 untuk membuka True Ending!",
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
                    speaker: "Kartu Akses Gerbang Utama",
                    role: "Kantor Kepala Sipir",
                    pages: vec![
                        "Anda mengambil Kartu Akses magnetik milik Kepala Sipir!",
                        "Kini Anda dapat membuka Panel Gerbang Utama di sisi timur Blok Sel menuju Aula Tengah Oktagonal (atau tetap lewat Jalur Servis selatan).",
                    ],
                    item_gained: Some("Kartu Akses Sipir"),
                }
            }
            "gate_panel" => {
                if self.gate_unlocked {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Panel Gerbang Utama Blok Sel",
                        role: "Gerbang Terbuka",
                        pages: vec![
                            "Gerbang besi timur sudah terbuka. Lewati gerbang untuk memasuki Area 0B: Aula Tengah Oktagonal!",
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
                        speaker: "Panel Gerbang Utama Blok Sel",
                        role: "Akses Diterima!",
                        pages: vec![
                            "*BEEP! KLANG!* Gerbang Besi Utama terbuka dengan derit berat! Jalan menuju Aula Tengah Oktagonal kini terbuka di sebelah kanan.",
                        ],
                        item_gained: None,
                    }
                } else {
                    DialogueResult {
                        ok: true,
                        kind: "dialogue",
                        speaker: "Panel Gerbang Utama Blok Sel",
                        role: "Akses Ditolak",
                        pages: vec![
                            "Panel berkedip merah: \"BUTUH KARTU AKSES SIPIR\". Ambil Kartu Akses di Kantor Kepala Sipir (pojok barat bawah), atau cari Jalur Servis selatan di balik dapur!",
                        ],
                        item_gained: None,
                    }
                }
            }
            _ => DialogueResult {
                ok: true,
                kind: "dialogue",
                speaker: "Kompleks Penjara Nusakambangan",
                role: "Pengamatan",
                pages: vec!["Dinding batu tua lembap dan aroma karat menyelimuti lorong gelap ini."],
                item_gained: None,
            },
        };
        serde_json::to_string(&res).unwrap()
    }

    fn blocks_sight(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 12 | 13 | 20 | 26 => true,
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
            // Tertangkap senter sipir: kurangi HP ringan & kembalikan ke titik aman sub-zona saat ini
            self.survival_hp = (self.survival_hp - 10).max(20);
            self.hit_flash = 14;
            self.audio_events |= AUDIO_ALARM;
            self.spotted = false;
            self.player_pos = if self.map_id == LEVEL_HALL_ID {
                Vec2::new(32.0, 144.0)
            } else if self.cell_unlocked {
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

            let raw_sees = trainer_can_see(k.pos, k.dir, player_pos, 72.0, 60.0) || dist < 30.0;
            let sees = if self.map_id == LEVEL_CAVES_ID {
                let in_shadow = self.in_shadow && self.player_vel.norm() < 0.2;
                let cave_detect = !in_shadow || dist < 24.0;
                raw_sees
                    && cave_detect
                    && self.has_line_of_sight(
                        k.pos.add(Vec2::new(8.0, 8.0)),
                        player_pos.add(Vec2::new(8.0, 8.0)),
                    )
            } else {
                raw_sees
            };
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
            LEVEL_PRISON_ID | LEVEL_HALL_ID | LEVEL_CAVES_ID => (PRISON_COLS, PRISON_ROWS),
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
            LEVEL_PRISON_ID => MAP_PRISON_BLOCK[ty][tx],
            LEVEL_HALL_ID => MAP_PRISON_HALL[ty][tx],
            LEVEL_CAVES_ID => MAP_PRISON_CAVES[ty][tx],
            LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
            LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
            _ => MAP_VALLEY[ty][tx],
        }
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 5 | 9 | 12 | 13 | 17 | 19 | 20 | 22 | 24 | 26 => true,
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
        let map_w = (cols * 16) as i32;
        let map_h = (rows * 16) as i32;
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;

        let cam_x = if map_w <= fb_w {
            -((fb_w - map_w) / 2)
        } else {
            let max_x = (map_w - fb_w) as f32;
            (self.player_pos.x + 8.0 - (fb_w as f32) * 0.5)
                .clamp(0.0, max_x)
                .round() as i32
        };
        let cam_y = if map_h <= fb_h {
            -((fb_h - map_h) / 2)
        } else {
            let max_y = (map_h - fb_h) as f32;
            (self.player_pos.y + 8.0 - (fb_h as f32) * 0.5)
                .clamp(0.0, max_y)
                .round() as i32
        };
        (cam_x, cam_y)
    }

    fn math_to_world(v: Vec2) -> (f32, f32) {
        (
            BRIDGE_ORIGIN_X + v.x * BRIDGE_GRID_SCALE,
            BRIDGE_ORIGIN_Y - v.y * BRIDGE_GRID_SCALE,
        )
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        for dy in 0..h {
            let py = y + dy;
            if py < 0 || py >= fb_h {
                continue;
            }
            for dx in 0..w {
                let px = x + dx;
                if px >= 0 && px < fb_w {
                    let idx = ((py as usize) * self.fb_width + (px as usize)) * 4;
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
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        for (index, rgba) in pixels.chunks_exact(4).enumerate() {
            if rgba[3] == 0 {
                continue;
            }
            let column = index % width;
            let column = if flip_x { width - 1 - column } else { column };
            let px = x + column as i32;
            let py = y + (index / width) as i32;
            if px >= 0 && px < fb_w && py >= 0 && py < fb_h {
                let offset = (py as usize * self.fb_width + px as usize) * 4;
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
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        for dy in 0..h {
            let py = y + dy;
            if py < 0 || py >= fb_h {
                continue;
            }
            for dx in 0..w {
                let px = x + dx;
                if px < 0 || px >= fb_w {
                    continue;
                }
                let offset = (py as usize * self.fb_width + px as usize) * 4;
                for ch in 0..3 {
                    let dst = u16::from(self.buffer[offset + ch]);
                    let src = u16::from(rgb[ch]);
                    self.buffer[offset + ch] = ((dst * inv + src * alpha) / 255) as u8;
                }
            }
        }
    }

    fn current_braziers(&self) -> &'static [(f32, f32)] {
        match self.map_id.as_str() {
            LEVEL_PRISON_ID => &BRAZIERS_PRISON_BLOCK,
            LEVEL_HALL_ID => &BRAZIERS_PRISON_HALL,
            LEVEL_CAVES_ID => &BRAZIERS_PRISON_CAVES,
            _ => &[],
        }
    }

    fn apply_lighting(&mut self, player_sx: i32, player_sy: i32, cam_x: i32, cam_y: i32) {
        let fb_w = self.fb_width;
        let fb_h = self.fb_height;
        let cx = (player_sx + 8).clamp(16, (fb_w as i32 - 16).max(16)) as f32;
        let cy = (player_sy + 8).clamp(16, (fb_h as i32 - 16).max(16)) as f32;
        let is_prison = self.is_prison_zone();
        let is_cave = self.map_id == LEVEL_CAVES_ID;
        let is_fog = !is_prison && self.current_weather == "Berawan";
        let is_rain = !is_prison && self.current_weather == "Hujan";
        let scale_r = (fb_w as f32 / DEFAULT_WIDTH as f32).clamp(1.0, 1.55);
        let (inner_r, outer_r, min_brightness) = if self.lightning_flash > 0 && !is_prison {
            (180.0_f32 * scale_r, 300.0_f32 * scale_r, 0.94_f32)
        } else if is_cave {
            (54.0 * scale_r, 150.0 * scale_r, 0.34)
        } else if is_prison {
            if self.generator_off {
                (56.0 * scale_r, 155.0 * scale_r, 0.38)
            } else {
                (70.0 * scale_r, 180.0 * scale_r, 0.48)
            }
        } else if is_fog {
            (68.0 * scale_r, 175.0 * scale_r, 0.56)
        } else if is_rain {
            (74.0 * scale_r, 185.0 * scale_r, 0.58)
        } else {
            (84.0 * scale_r, 196.0 * scale_r, 0.65)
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

        // Kumpulkan point lights obor/anglo api hangat yang tampak di layar (berkedip halus)
        let flicker = ((self.frame_tick / 8) % 3) as f32 * 2.5 - 2.5;
        let light_radius = if is_cave { 52.0 + flicker } else { 62.0 + flicker };
        let light_r2 = light_radius * light_radius;
        let screen_lights: Vec<(f32, f32)> = self
            .current_braziers()
            .iter()
            .filter_map(|&(bx, by)| {
                let sx = bx + 8.0 - cam_x as f32;
                let sy = by + 8.0 - cam_y as f32;
                if sx >= -light_radius
                    && sx <= fb_w as f32 + light_radius
                    && sy >= -light_radius
                    && sy <= fb_h as f32 + light_radius
                {
                    Some((sx, sy))
                } else {
                    None
                }
            })
            .collect();

        for y in 0..fb_h {
            let dy = y as f32 - cy;
            for x in 0..fb_w {
                let dx = x as f32 - cx;
                let dist = (dx * dx + dy * dy).sqrt();
                let t = ((dist - inner_r) / span).clamp(0.0, 1.0);
                let smooth = t * t * (3.0 - 2.0 * t);
                let mut brightness = 1.0 - (1.0 - min_brightness) * smooth;

                let mut warm_glow = 0.0_f32;
                if !screen_lights.is_empty() {
                    for &(lx, ly) in &screen_lights {
                        let ldx = x as f32 - lx;
                        let ldy = y as f32 - ly;
                        let d2 = ldx * ldx + ldy * ldy;
                        if d2 < light_r2 {
                            let f = 1.0 - (d2 / light_r2).sqrt();
                            let contrib = f * f;
                            brightness = (brightness + contrib * 0.55).min(1.08);
                            warm_glow = (warm_glow + contrib).min(1.0);
                        }
                    }
                }

                let shade = (brightness * 255.0).clamp(0.0, 275.0) as u16;
                let offset = (y * fb_w + x) * 4;

                // Jangan beri warm glow ke piksel void hitam murni (6, 7, 10)
                let is_void = self.buffer[offset] <= 7
                    && self.buffer[offset + 1] <= 8
                    && self.buffer[offset + 2] <= 11;

                for ch in 0..3 {
                    let mut val =
                        (((u32::from(self.buffer[offset + ch]) * u32::from(shade)) / 255).min(255))
                            as u8;
                    if !is_void && warm_glow > 0.01 {
                        let boost = match ch {
                            0 => (warm_glow * 46.0) as u8,
                            1 => (warm_glow * 24.0) as u8,
                            _ => (warm_glow * 5.0) as u8,
                        };
                        val = val.saturating_add(boost);
                    }
                    if self.lightning_flash > 0 && !is_prison {
                        let flash = if ch == 2 { 34 } else { 24 };
                        val = val.saturating_add(flash);
                    } else if is_fog && smooth > 0.25 {
                        let fog = (smooth * 12.0) as u8;
                        val = val.saturating_add(fog);
                    }
                    self.buffer[offset + ch] = val;
                }

                let edge_dark = (255u16).saturating_sub(shade.min(255));
                if spotted {
                    let glow = (edge_dark / 5) as u8;
                    self.buffer[offset] = self.buffer[offset].saturating_add(glow);
                }
                if hurt_boost > 0 {
                    let edge_hurt = ((edge_dark * u16::from(hurt_boost)) / 255) as u8;
                    self.buffer[offset] =
                        self.buffer[offset].saturating_add(edge_hurt.max(hurt_boost / 3));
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
        // Isi seluruh framebuffer dengan void hitam pekat (#06070a) agar peta kompak & luar ruangan menyatu mulus
        for chunk in self.buffer.chunks_exact_mut(4) {
            chunk.copy_from_slice(&[6, 7, 10, 255]);
        }

        let (cols, rows) = self.map_dims();
        let (cam_x, cam_y) = self.camera_offset();
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;

        for ty in 0..rows {
            for tx in 0..cols {
                let tile = match self.map_id.as_str() {
                    LEVEL_PRISON_ID => MAP_PRISON_BLOCK[ty][tx],
                    LEVEL_HALL_ID => MAP_PRISON_HALL[ty][tx],
                    LEVEL_CAVES_ID => MAP_PRISON_CAVES[ty][tx],
                    LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
                    LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
                    _ => MAP_VALLEY[ty][tx],
                };
                if tile == 20 {
                    continue;
                }
                let (px, py) = (tx as i32 * 16 - cam_x, ty as i32 * 16 - cam_y);
                if px + 16 <= 0 || px >= fb_w || py + 16 <= 0 || py >= fb_h {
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
                    11 => [52, 54, 58, 255],
                    12 => [27, 28, 33, 255],
                    13 => [36, 38, 43, 255],
                    14 => [44, 46, 51, 255],
                    15 => [19, 21, 27, 255],
                    16 => {
                        if self.gate_unlocked {
                            [30, 58, 42, 255]
                        } else {
                            [54, 28, 30, 255]
                        }
                    }
                    17 => [52, 54, 58, 255],
                    18 => {
                        if self.map_id == LEVEL_CAVES_ID {
                            [44, 38, 32, 255]
                        } else {
                            [38, 44, 48, 255]
                        }
                    }
                    19 => [34, 38, 46, 255],
                    21 => [16, 17, 20, 255],
                    22 => [24, 54, 68, 255],
                    23 => [94, 66, 40, 255],
                    24 => [52, 54, 58, 255],
                    25 => [64, 53, 43, 255],
                    26 => [32, 27, 23, 255],
                    27 => [46, 52, 58, 255],
                    28 => [48, 44, 39, 255],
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
                        // Lantai ubin batu penjara tua (gaya map-penjara.jpeg) + bayangan di bawah tembok
                        self.draw_rect(px, py + 7, 16, 1, [40, 42, 46, 255]);
                        self.draw_rect(px, py + 15, 16, 1, [38, 40, 44, 255]);
                        self.draw_rect(px + 7, py, 1, 7, [40, 42, 46, 255]);
                        self.draw_rect(px + 15, py + 8, 1, 8, [38, 40, 44, 255]);
                        if (tx + ty * 3) % 4 == 0 {
                            self.draw_rect(px + 2, py + 2, 4, 4, [58, 60, 64, 255]);
                        }
                        if ty > 0 && self.tile_at(tx as f32 * 16.0 + 8.0, (ty - 1) as f32 * 16.0 + 8.0) == 12 {
                            self.blend_rect(px, py, 16, 4, [8, 9, 12], 125);
                        }
                    }
                    12 => {
                        // Dinding batu 3/4 penjara tua dengan tepi mahkota terang & celah bata gelap
                        self.draw_rect(px, py, 16, 3, [68, 70, 76, 255]);
                        self.draw_rect(px, py + 3, 16, 1, [16, 17, 20, 255]);
                        self.draw_rect(px, py + 9, 16, 1, [14, 15, 18, 255]);
                        self.draw_rect(px + 7, py + 4, 1, 5, [14, 15, 18, 255]);
                        self.draw_rect(px + 3, py + 10, 1, 6, [14, 15, 18, 255]);
                        self.draw_rect(px + 12, py + 10, 1, 6, [14, 15, 18, 255]);
                    }
                    13 => {
                        // Jeruji besi berkarat vertikal/horizontal
                        if ty == 3 || ty == 9 || ty == 5 || ty == 15 {
                            self.draw_rect(px, py + 6, 16, 3, [54, 56, 62, 255]);
                            for bx in (2..16).step_by(4) {
                                self.draw_rect(px + bx, py + 1, 2, 14, [106, 94, 84, 255]);
                            }
                        } else {
                            self.draw_rect(px + 6, py, 3, 16, [54, 56, 62, 255]);
                            for by in (2..16).step_by(4) {
                                self.draw_rect(px + 2, py + by, 12, 2, [106, 94, 84, 255]);
                            }
                        }
                    }
                    14 => {
                        // Pintu jeruji Sel 01 (terkunci vs terbuka)
                        if self.cell_unlocked {
                            self.draw_rect(px + 2, py, 12, 2, [82, 88, 96, 255]);
                            self.draw_rect(px + 2, py + 14, 12, 2, [82, 88, 96, 255]);
                        } else {
                            self.draw_rect(px + 5, py, 6, 16, [52, 44, 40, 255]);
                            for by in (2..16).step_by(4) {
                                self.draw_rect(px + 3, py + by, 10, 2, [122, 102, 86, 255]);
                            }
                            self.draw_rect(px + 6, py + 6, 4, 4, [228, 184, 72, 255]);
                        }
                    }
                    15 => {
                        // Ceruk bayangan gelap untuk stealth dari senter sipir / Kawuk gua
                        self.draw_dither(px, py, 16, 16, [11, 13, 18, 255]);
                        self.draw_rect(px + 1, py + 1, 14, 1, [26, 30, 42, 255]);
                    }
                    16 => {
                        // Gerbang besi utama Blok Sel -> Aula Oktagonal
                        if self.gate_unlocked {
                            self.draw_rect(px + 2, py + 2, 12, 12, [34, 78, 54, 255]);
                            self.draw_rect(px + 5, py + 6, 6, 4, [116, 232, 152, 255]);
                        } else {
                            self.draw_rect(px + 2, py, 12, 16, [68, 34, 36, 255]);
                            for bx in (3..14).step_by(3) {
                                self.draw_rect(px + bx, py, 2, 16, [116, 90, 84, 255]);
                            }
                            self.draw_rect(px + 4, py + 7, 8, 2, [232, 74, 80, 255]);
                        }
                    }
                    17 => {
                        // Furnitur kontekstual: kasur jerami di sel, meja makan kayu di dapur, rak/meja di kantor
                        if self.map_id == LEVEL_PRISON_ID && ty >= 14 && ty <= 16 && tx >= 10 && tx <= 18 {
                            // Meja makan kayu panjang Kantin/Dapur
                            self.draw_rect(px + 1, py + 3, 14, 10, [98, 66, 38, 255]);
                            self.draw_rect(px + 2, py + 4, 12, 8, [120, 84, 48, 255]);
                            self.draw_rect(px + 2, py + 11, 12, 2, [68, 44, 24, 255]);
                        } else if self.map_id == LEVEL_PRISON_ID && ty >= 18 && tx <= 10 {
                            // Rak buku / meja Kantor Kepala Sipir
                            self.draw_rect(px + 1, py + 2, 14, 12, [76, 52, 34, 255]);
                            self.draw_rect(px + 3, py + 4, 10, 3, [148, 122, 88, 255]);
                            self.draw_rect(px + 3, py + 9, 10, 3, [52, 36, 24, 255]);
                        } else if self.map_id == LEVEL_CAVES_ID {
                            // Peti kayu tua di dalam gua
                            self.draw_rect(px + 3, py + 4, 10, 9, [84, 58, 34, 255]);
                            self.draw_rect(px + 3, py + 7, 10, 2, [46, 36, 28, 255]);
                            self.draw_rect(px + 7, py + 6, 2, 3, [202, 168, 86, 255]);
                        } else {
                            // Kasur jerami / ranjang sel kusam
                            self.draw_rect(px + 2, py + 2, 12, 12, [66, 56, 44, 255]);
                            self.draw_rect(px + 3, py + 3, 10, 3, [154, 142, 114, 255]);
                            self.draw_rect(px + 3, py + 6, 10, 7, [108, 88, 56, 255]);
                        }
                    }
                    18 => {
                        // Lantai lembap, lumut & genangan gelap
                        self.draw_dither(px, py, 16, 16, [26, 32, 36, 255]);
                        self.draw_rect(px + 3, py + 5, 7, 3, [20, 34, 42, 255]);
                        self.draw_rect(px + 5, py + 6, 3, 1, [54, 78, 92, 255]);
                    }
                    19 => {
                        // Tungku Dapur (9, 13 di prison_block) vs Panel/Tuas Keamanan
                        if self.map_id == LEVEL_PRISON_ID && tx == 9 && ty == 13 {
                            self.draw_rect(px + 1, py + 1, 14, 14, [66, 62, 60, 255]);
                            let glow = if (self.frame_tick / 10) % 2 == 0 {
                                [245, 142, 44, 255]
                            } else {
                                [222, 96, 32, 255]
                            };
                            self.draw_rect(px + 4, py + 6, 8, 6, glow);
                            self.draw_rect(px + 6, py + 8, 4, 3, [255, 226, 120, 255]);
                        } else {
                            self.draw_rect(px + 2, py + 2, 12, 12, [34, 40, 52, 255]);
                            let active = if self.map_id == LEVEL_PRISON_ID {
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
                    }
                    21 => {
                        // Kisi-kisi besi lantai Aula Oktagonal (floor grate)
                        self.draw_rect(px, py, 16, 1, [68, 70, 78, 255]);
                        self.draw_rect(px, py + 15, 16, 1, [68, 70, 78, 255]);
                        self.draw_rect(px, py, 1, 16, [68, 70, 78, 255]);
                        self.draw_rect(px + 15, py, 1, 16, [68, 70, 78, 255]);
                        for i in (3..15).step_by(4) {
                            self.draw_rect(px + i, py + 1, 2, 14, [52, 54, 62, 255]);
                            self.draw_rect(px + 1, py + i, 14, 2, [44, 46, 54, 255]);
                        }
                    }
                    22 => {
                        // Aliran air saluran/gorong-gorong beranimasi
                        let flow = ((self.frame_tick / 10) as i32) % 8;
                        self.draw_rect(px + ((2 + flow) % 11), py + 4, 5, 1, [54, 104, 124, 255]);
                        self.draw_rect(px + ((7 + flow) % 10), py + 11, 5, 1, [44, 88, 108, 255]);
                    }
                    23 => {
                        // Jembatan kayu melengkung di atas saluran air selatan
                        self.draw_rect(px, py, 16, 2, [64, 42, 24, 255]);
                        self.draw_rect(px, py + 14, 16, 2, [64, 42, 24, 255]);
                        for bx in (3..16).step_by(4) {
                            self.draw_rect(px + bx, py + 2, 1, 12, [58, 38, 22, 255]);
                        }
                    }
                    24 => {
                        // Sumur batu melingkar di Aula Timur Laut
                        self.draw_rect(px + 1, py + 1, 14, 14, [82, 86, 94, 255]);
                        self.draw_rect(px + 3, py + 3, 10, 10, [14, 22, 30, 255]);
                        self.draw_rect(px + 5, py + 5, 6, 6, [8, 14, 20, 255]);
                        self.draw_rect(px + 6, py + 7, 3, 1, [48, 86, 108, 255]);
                    }
                    25 => {
                        // Lantai tanah & kerikil gua bawah tanah
                        self.draw_dither(px, py, 16, 16, [54, 44, 36, 255]);
                        if (tx * 5 + ty * 3) % 7 == 0 {
                            self.draw_rect(px + 4, py + 6, 3, 2, [76, 64, 52, 255]);
                        }
                    }
                    26 => {
                        // Dinding batu gua organik gelap bergerigi
                        self.draw_rect(px, py, 16, 3, [50, 42, 36, 255]);
                        self.draw_dither(px, py + 3, 16, 13, [24, 20, 17, 255]);
                        self.draw_rect(px + 3, py + 6, 6, 2, [44, 37, 31, 255]);
                        self.draw_rect(px + 8, py + 11, 5, 2, [44, 37, 31, 255]);
                    }
                    27 => {
                        // Lengkungan/tangga transisi antar sub-zona penjara
                        self.draw_rect(px + 1, py + 1, 14, 14, [38, 44, 52, 255]);
                        self.draw_rect(px + 3, py + 3, 10, 2, [152, 128, 84, 255]);
                        self.draw_rect(px + 3, py + 7, 10, 2, [132, 108, 68, 255]);
                        self.draw_rect(px + 3, py + 11, 10, 2, [112, 88, 54, 255]);
                    }
                    28 => {
                        // Tangga spiral batu keluar gua menuju Area 1 (`vector_valley`)
                        self.draw_rect(px + 1, py + 1, 14, 14, [76, 72, 62, 255]);
                        self.draw_rect(px + 3, py + 3, 10, 10, [118, 112, 94, 255]);
                        self.draw_rect(px + 5, py + 5, 6, 6, [182, 214, 152, 255]);
                        self.draw_rect(px + 7, py + 7, 2, 2, [42, 46, 38, 255]);
                    }
                    _ => {}
                }
            }
        }

        match self.map_id.as_str() {
            LEVEL_PRISON_ID | LEVEL_HALL_ID | LEVEL_CAVES_ID => {
                self.render_prison_overlay(cam_x, cam_y);
                if self.map_id == LEVEL_CAVES_ID {
                    self.render_kawuks(cam_x, cam_y);
                }
            }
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
        if !self.is_prison_zone() {
            self.render_weather_overlay();
        }
        self.apply_lighting(player_sx, player_sy, cam_x, cam_y);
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
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        let fire_idx = (self.frame_tick as usize / 10) % OBOR_FIRE.len();

        // 1. Anglo / Obor Api Hangat Aseprite di setiap sub-zona penjara
        for &(bx, by) in self.current_braziers() {
            // Skip posisi tungku dapur yang sudah digambar sebagai tile 19
            if self.map_id == LEVEL_PRISON_ID && (bx - PRISON_HEARTH_POS.0).abs() < 1.0 && (by - PRISON_HEARTH_POS.1).abs() < 1.0 {
                continue;
            }
            let sx = bx as i32 - cam_x;
            let sy = by as i32 - cam_y;
            self.draw_sprite(sx, sy, 16, OBOR_FIRE[fire_idx], false);
        }

        // 2. Elemen spesifik per sub-zona (0A Blok Sel, 0B Aula Oktagonal & Sumur, 0C Labirin Gua)
        match self.map_id.as_str() {
            LEVEL_PRISON_ID => {
                // Coretan dinding Sel 01
                let wx = PRISON_WALL_NOTE_POS.0 as i32 - cam_x;
                let wy = PRISON_WALL_NOTE_POS.1 as i32 - cam_y;
                self.draw_rect(wx + 3, wy + 5, 10, 6, [156, 146, 124, 255]);
                self.draw_rect(wx + 4, wy + 7, 7, 1, [68, 42, 38, 255]);
                self.draw_rect(wx + 4, wy + 9, 5, 1, [68, 42, 38, 255]);

                // Item Kantor Kepala Sipir (Berkas Bukti & Kartu Akses)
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

                // NPC Tahanan Ramah: Pak Darma (Sel 02) & Napi Saksi (Sel 03)
                self.draw_sprite(
                    PRISON_DARMA_POS.0 as i32 - cam_x,
                    PRISON_DARMA_POS.1 as i32 - cam_y,
                    16,
                    NAPI_SENIOR_IDLE,
                    false,
                );
                self.draw_sprite(
                    PRISON_SAKSI_POS.0 as i32 - cam_x,
                    PRISON_SAKSI_POS.1 as i32 - cam_y,
                    16,
                    NAPI_SAKSI_IDLE,
                    false,
                );
            }
            LEVEL_CAVES_ID => {
                // Bekas cakaran Kawuk & kain sobek korban di lorong gua atas
                let cx = CAVES_CLAW_MARKS_POS.0 as i32 - cam_x;
                let cy = CAVES_CLAW_MARKS_POS.1 as i32 - cam_y;
                self.draw_rect(cx + 2, cy + 4, 2, 10, [146, 36, 40, 255]);
                self.draw_rect(cx + 6, cy + 3, 2, 11, [168, 42, 46, 255]);
                self.draw_rect(cx + 10, cy + 5, 2, 9, [146, 36, 40, 255]);
                self.draw_rect(cx + 4, cy + 12, 6, 3, [196, 112, 48, 255]);
            }
            _ => {}
        }

        // 3. Kerucut senter + Sprite Sipir Patroli (di Area 0A & 0B)
        let range = if self.generator_off { 48.0 } else { 76.0 };
        let guards = self.guards.clone();
        for g in &guards {
            let origin = g.pos.add(Vec2::new(8.0, 8.0));
            self.draw_flashlight_cone(origin, g.dir, range, cam_x, cam_y, g.alerted);
        }
        for g in &guards {
            let gx = g.pos.x.round() as i32 - cam_x;
            let gy = g.pos.y.round() as i32 - cam_y;
            if gx + 16 < 0 || gx >= fb_w || gy + 16 < 0 || gy >= fb_h {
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

        // 4. Indikator tombol 'E' di atas NPC/objek terdekat
        let nearby = self.get_nearby_interactable();
        let prompt_pos = match nearby.as_str() {
            "wall_note" => Some(PRISON_WALL_NOTE_POS),
            "darma" => Some(PRISON_DARMA_POS),
            "cell_door" => Some(PRISON_CELL_DOOR_POS),
            "saksi" => Some(PRISON_SAKSI_POS),
            "hearth" => Some(PRISON_HEARTH_POS),
            "evidence" => Some(PRISON_EVIDENCE_POS),
            "keycard" => Some(PRISON_KEYCARD_POS),
            "gate_panel" => Some(PRISON_GATE_PANEL_POS),
            "well_lore" => Some(HALL_WELL_LORE_POS),
            "generator" => Some(HALL_GENERATOR_POS),
            "claw_marks" => Some(CAVES_CLAW_MARKS_POS),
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
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        match self.current_weather.as_str() {
            "Cerah" => {
                if self.map_id == LEVEL_COURTYARD_ID {
                    self.draw_rect(fb_w - 18, 4, 8, 8, [235, 200, 90, 255]);
                }
            }
            "Berawan" => {
                // Kabut tipis transparan melayang + ikon awan (tidak menutupi objek peta)
                let drift = (self.frame_tick / 4) as i32;
                for i in 0..5 {
                    let fx = ((i * 79 + drift) % (fb_w + 48)) - 36;
                    let fy = 20 + i * ((fb_h / 5).max(24));
                    self.blend_rect(fx, fy, 42, 4, [155, 168, 184], 26);
                }
                self.draw_rect(fb_w - 26, 6, 18, 6, [185, 194, 208, 255]);
                self.draw_rect(fb_w - 22, 3, 10, 4, [206, 214, 226, 255]);
            }
            "Hujan" => {
                self.tint_screen(-18, -12, 12);
                // Hujan deras animasi diagonal
                let offset = (self.frame_tick * 4) as i32;
                for i in 0..52 {
                    let rx = ((i * 23 + offset) % fb_w).abs();
                    let ry = ((i * 17 + offset * 2) % fb_h).abs();
                    self.draw_rect(rx, ry, 1, 6, [155, 210, 250, 255]);
                }
            }
            _ => {}
        }
    }

    fn render_kawuks(&mut self, cam_x: i32, cam_y: i32) {
        let fb_w = self.fb_width as i32;
        let fb_h = self.fb_height as i32;
        let kawuks = self.kawuks.clone();
        for k in &kawuks {
            let tx = k.pos.x.round() as i32 - cam_x;
            let ty = k.pos.y.round() as i32 - cam_y;
            if tx + 24 < 0 || tx - 8 >= fb_w || ty + 24 < 0 || ty - 16 >= fb_h {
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
        assert!(engine.is_solid(80.0, 112.0));

        // 1. Area 0A (`prison_block`): Bicara dengan Pak Darma -> dapat Kawat Kunci
        engine.player_pos = Vec2::new(32.0, 128.0);
        assert_eq!(engine.get_nearby_interactable(), "darma");
        let darma: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(darma["ok"], true);
        assert_eq!(darma["kind"], "dialogue");
        assert_eq!(darma["item_gained"], "Kawat Pembuka Kunci");

        // 2. Buka pintu Sel 01
        engine.player_pos = Vec2::new(64.0, 112.0);
        assert_eq!(engine.get_nearby_interactable(), "cell_door");
        engine.interact("");
        assert!(!engine.is_solid(80.0, 112.0));

        // 3. Ambil Berkas Bukti & Kartu Akses di Kantor Kepala Sipir (barat bawah)
        engine.player_pos = Vec2::new(64.0, 304.0);
        assert_eq!(engine.get_nearby_interactable(), "evidence");
        engine.interact("");
        assert!(engine.has_evidence());

        engine.player_pos = Vec2::new(128.0, 304.0);
        assert_eq!(engine.get_nearby_interactable(), "keycard");
        engine.interact("");

        // 4. Buka Panel Gerbang Utama (27, 7) -> gerbang (28, 8) terbuka menuju Area 0B (`prison_hall`)
        assert!(engine.is_solid(448.0, 128.0));
        engine.player_pos = Vec2::new(416.0, 112.0);
        assert_eq!(engine.get_nearby_interactable(), "gate_panel");
        engine.interact("");
        assert!(!engine.is_solid(448.0, 128.0));

        engine.player_pos = Vec2::new(448.0, 128.0);
        engine.portal_cooldown = 0;
        engine.update();
        assert_eq!(engine.get_map_id(), LEVEL_HALL_ID);

        // 5. Area 0B (`prison_hall`) -> lewati gerbang timur (28, 9) menuju Area 0C (`prison_caves`)
        engine.player_pos = Vec2::new(448.0, 144.0);
        engine.portal_cooldown = 0;
        engine.update();
        assert_eq!(engine.get_map_id(), LEVEL_CAVES_ID);
        assert_eq!(engine.kawuks.len(), 1, "Labirin Gua harus memiliki 1 Kawuk Pengintai");

        // 6. Area 0C (`prison_caves`) -> naik Tangga Spiral Batu (27, 15) menuju Area 1 (`vector_valley`)
        engine.player_pos = Vec2::new(CAVES_STAIRS_POS.0, CAVES_STAIRS_POS.1);
        engine.portal_cooldown = 0;
        engine.update();
        assert_eq!(engine.get_map_id(), LEVEL_VALLEY_ID);
        assert!(engine.consume_prison_escaped_notice());

        // 7. Berkas Bukti tetap aktif hingga Area 3 -> memicu True Ending di perahu
        engine.set_level(LEVEL_COURTYARD_ID);
        engine.player_pos = Vec2::new(192.0, 80.0);
        let esc: serde_json::Value = serde_json::from_str(&engine.interact("")).unwrap();
        assert_eq!(esc["true_ending"], true);
    }

    #[test]
    fn prison_guard_flashlight_respects_walls_generator_minimap_viewport_and_reset() {
        let mut engine = GameEngine::new(32.0, 112.0, LEVEL_PRISON_ID, false, &[]);
        // Sipir 1 tidak boleh melihat menembus dinding Sel 01
        assert!(!engine.has_line_of_sight(Vec2::new(120.0, 88.0), Vec2::new(40.0, 120.0)));
        assert!(engine.has_line_of_sight(Vec2::new(120.0, 88.0), Vec2::new(220.0, 88.0)));

        // Semua sipir & Kawuk Pengintai di ketiga sub-zona tidak boleh nyangkut tembok
        for zone in [LEVEL_PRISON_ID, LEVEL_HALL_ID, LEVEL_CAVES_ID] {
            engine.set_level(zone);
            for g in &engine.guards {
                assert!(!engine.hits_wall(g.pos.x, g.pos.y), "Guard nyangkut di {zone}");
                for wp in &g.waypoints {
                    assert!(!engine.hits_wall(wp.x, wp.y), "Waypoint guard nyangkut di {zone}");
                }
            }
            for k in &engine.kawuks {
                assert!(!engine.hits_wall(k.pos.x, k.pos.y), "Kawuk nyangkut di {zone}");
            }
        }

        // Tuas Generator di Area 0B (`prison_hall`) bisa dimatikan
        engine.set_level(LEVEL_HALL_ID);
        engine.player_pos = Vec2::new(416.0, 32.0);
        assert_eq!(engine.get_nearby_interactable(), "generator");
        engine.interact("");
        let state: serde_json::Value =
            serde_json::from_str(&engine.get_prison_state_json()).unwrap();
        assert_eq!(state["generator_off"], true);

        // Minimap fog-of-war menandai tile sekitar pemain sebagai explored
        let mm: serde_json::Value = serde_json::from_str(&engine.get_minimap_json()).unwrap();
        assert_eq!(mm["cols"], 30);
        assert_eq!(mm["rows"], 22);
        let explored_count = mm["explored"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v.as_u64() == Some(1))
            .count();
        assert!(explored_count > 10);

        // Resize viewport fullscreen dinamis bekerja aman
        engine.resize_viewport(426, 240);
        assert_eq!(engine.get_fb_width(), 426);
        assert_eq!(engine.get_fb_height(), 240);

        // Reset mengembalikan seluruh progres ke awal Sel 01
        engine.reset_all();
        assert_eq!(engine.get_map_id(), LEVEL_PRISON_ID);
        assert!(!engine.has_evidence());
        let reset_state: serde_json::Value =
            serde_json::from_str(&engine.get_prison_state_json()).unwrap();
        assert_eq!(reset_state["generator_off"], false);
        assert_eq!(reset_state["cell_unlocked"], false);
    }
}
