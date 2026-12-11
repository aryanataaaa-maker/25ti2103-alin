mod basis;
mod linalg;
mod markov;
mod slimes;
mod sprites;
mod vector_items;
mod world;

use basis::{coordinates_in_basis, determinant, spans_plane};
use linalg::{trainer_can_see, Vec2};
use markov::{advance, sample, stationary, Distribution, Transition};
use sprites::{KawukFrame, KAWUK_ATTACK, KAWUK_IDLE, KAWUK_WALK, TAHANAN_IDLE, TAHANAN_WALK};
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

// Tile legend:
// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Wind Zone,
// 4 = Portal/Tangga antar lantai, 5 = Sungai, 6 = Jembatan, 7 = Panel Jembatan,
// 8 = Ubin Pelataran Menara, 9 = Papan JTK POLBAN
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

// Lantai 2 (vector_bridge): 24 x 16 tile = 384 x 256 px
// Tepi barat (kolom 1..10): spawn (32, 112), item vektor A-D, panel jembatan (7).
// Sungai (kolom 11..14): tile 5 (air) dan tile 6 (jembatan di baris 7..8).
// Tepi timur (kolom 15..22): bendera target (4, 2) dan area tujuan.
const MAP_BRIDGE: [[u8; 24]; 16] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Lantai 3 (tower_courtyard / Pelataran Menara): 15 x 10 tile = 240 x 160 px
// - (1, 1)  : Tangga portal ke lantai lain (tile 4)
// - (4, 2)  : Papan JTK POLBAN (tile 9)
// - (11, 3) : Trainer Menara (duel Rantai Markov)
// - (6, 7)  : Slime Angin liar
// - (11, 7) : Slime Embun liar
const MAP_COURTYARD: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 4, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 8, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 8, 8, 0, 0, 8, 8, 8, 8, 8, 0, 0, 8, 8, 1],
    [1, 8, 8, 0, 0, 8, 8, 8, 8, 8, 0, 0, 8, 8, 1],
    [1, 8, 8, 8, 8, 0, 0, 0, 8, 8, 0, 0, 0, 8, 1],
    [1, 8, 8, 8, 8, 0, 0, 0, 8, 8, 0, 0, 0, 8, 1],
    [1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Posisi objek interaktif di Pelataran Menara (piksel dunia)
const COURTYARD_SIGN_POS: (f32, f32) = (64.0, 32.0);
const COURTYARD_TRAINER_POS: (f32, f32) = (176.0, 48.0);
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
    vignette: Vec<u8>,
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
            vignette: vignette_lut(),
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

    /// Mengembalikan objek interaktif terdekat di Pelataran Menara:
    /// `"sign"`, `"trainer"`, `"wild:slime_angin"`, `"wild:slime_embun"`, atau `""`.
    pub fn get_nearby_interactable(&self) -> String {
        if self.map_id != LEVEL_COURTYARD_ID {
            return String::new();
        }
        let player_center = self.player_pos.add(Vec2::new(8.0, 8.0));
        let mut best: Option<(f32, String)> = None;

        let candidates = [
            ("sign".to_string(), COURTYARD_SIGN_POS.0, COURTYARD_SIGN_POS.1),
            (
                "trainer".to_string(),
                COURTYARD_TRAINER_POS.0,
                COURTYARD_TRAINER_POS.1,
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

    /// Menjalankan interaksi tombol `E` dengan objek terdekat di Pelataran Menara.
    pub fn interact(&mut self, battle_id: &str) -> String {
        let nearby = self.get_nearby_interactable();
        if nearby.is_empty() {
            return serde_json::to_string(&ActionErrorResult {
                ok: false,
                kind: "none",
                error: "Dekati Papan JTK POLBAN, Trainer Menara, atau Slime liar lalu tekan E."
                    .to_string(),
            })
            .unwrap();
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

        // Kunci gerakan peta saat duel aktif di Pelataran Menara.
        if self.active_battle.is_some() {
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
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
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

        if self.portal_cooldown > 0 {
            self.portal_cooldown -= 1;
        }

        let center_tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if center_tile == 4 && self.portal_cooldown == 0 {
            let target_level = match self.map_id.as_str() {
                LEVEL_VALLEY_ID => LEVEL_BRIDGE_ID,
                LEVEL_BRIDGE_ID => LEVEL_COURTYARD_ID,
                _ => LEVEL_VALLEY_ID,
            };
            self.set_level(target_level);
            return;
        }

        if self.map_id == LEVEL_BRIDGE_ID {
            self.spotted = false;
            self.pickup_nearby_vectors();
        } else if self.map_id == LEVEL_COURTYARD_ID {
            self.spotted = false;
        } else {
            self.spotted = trainer_can_see(
                self.trainer_pos,
                self.trainer_dir,
                self.player_pos,
                72.0,
                60.0,
            );
        }

        self.render();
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
        if self.map_id == LEVEL_BRIDGE_ID {
            (24, 16)
        } else {
            (15, 10)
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
            LEVEL_BRIDGE_ID => MAP_BRIDGE[ty][tx],
            LEVEL_COURTYARD_ID => MAP_COURTYARD[ty][tx],
            _ => MAP_VALLEY[ty][tx],
        }
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 5 | 9 => true,
            6 => !self.bridge_open,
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

    fn apply_lighting(&mut self) {
        let spotted = self.spotted;
        for (index, shade) in self.vignette.iter().enumerate() {
            let offset = index * 4;
            let shade = u16::from(*shade);
            for channel in 0..3 {
                self.buffer[offset + channel] =
                    ((u16::from(self.buffer[offset + channel]) * shade) / 255) as u8;
            }
            if spotted {
                let glow = ((255 - shade) / 5) as u8;
                self.buffer[offset] = self.buffer[offset].saturating_add(glow);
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
                    _ => {}
                }
            }
        }

        match self.map_id.as_str() {
            LEVEL_BRIDGE_ID => self.render_bridge_overlay(cam_x, cam_y),
            LEVEL_COURTYARD_ID => self.render_courtyard_overlay(cam_x, cam_y),
            _ => self.render_trainer(cam_x, cam_y),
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
        if self.map_id == LEVEL_COURTYARD_ID {
            self.render_weather_overlay();
        }
        self.apply_lighting();
    }

    fn render_courtyard_overlay(&mut self, cam_x: i32, cam_y: i32) {
        let nearby = self.get_nearby_interactable();
        let bob = if (self.frame_tick / 18) % 2 == 0 { 0 } else { 1 };

        // 1. Trainer Menara (biru + mahkota emas)
        let tx = COURTYARD_TRAINER_POS.0.round() as i32 - cam_x;
        let ty = COURTYARD_TRAINER_POS.1.round() as i32 - cam_y;
        self.draw_rect(tx + 2, ty + 2, 12, 12, [45, 88, 220, 255]);
        self.draw_rect(tx + 4, ty + 1, 8, 3, [245, 200, 75, 255]);
        self.draw_rect(tx + 4, ty + 6, 2, 2, [255, 255, 255, 255]);
        self.draw_rect(tx + 10, ty + 6, 2, 2, [255, 255, 255, 255]);

        // 2. Slime liar di area rumput pelataran
        for &(slime_id, wx, wy) in &WILD_SLIME_SPAWNS {
            let sx = wx.round() as i32 - cam_x;
            let sy = wy.round() as i32 - cam_y + bob;
            let (body, highlight) = if slime_id == "slime_embun" {
                ([62, 182, 232, 255], [180, 240, 255, 255])
            } else {
                ([86, 212, 154, 255], [198, 255, 224, 255])
            };
            // Bentuk tubuh slime membulat
            self.draw_rect(sx + 3, sy + 5, 10, 8, body);
            self.draw_rect(sx + 2, sy + 7, 12, 5, body);
            self.draw_rect(sx + 5, sy + 3, 6, 2, body);
            self.draw_rect(sx + 4, sy + 6, 3, 2, highlight);
            // Mata slime
            self.draw_rect(sx + 5, sy + 9, 2, 2, [26, 27, 38, 255]);
            self.draw_rect(sx + 9, sy + 9, 2, 2, [26, 27, 38, 255]);

            if self.owned_slimes.contains(&slime_id) {
                // Penanda kecil bahwa spesies ini sudah masuk koleksi
                self.draw_rect(sx + 6, sy, 4, 2, [245, 210, 80, 255]);
            }
        }

        // 3. Indikator tombol 'E' di atas objek terdekat
        match nearby.as_str() {
            "sign" => {
                let sx = COURTYARD_SIGN_POS.0.round() as i32 - cam_x;
                let sy = COURTYARD_SIGN_POS.1.round() as i32 - cam_y;
                self.draw_prompt_badge(sx, sy);
            }
            "trainer" => self.draw_prompt_badge(tx, ty),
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
                self.tint_screen(8, 6, -4);
                // Ikon matahari kecil di sudut kanan atas
                self.draw_rect(222, 4, 8, 8, [255, 220, 80, 255]);
                self.draw_rect(224, 2, 4, 12, [255, 235, 130, 255]);
                self.draw_rect(220, 6, 12, 4, [255, 235, 130, 255]);
            }
            "Berawan" => {
                self.tint_screen(-12, -10, -4);
                // Ikon awan di sudut kanan atas
                self.draw_rect(214, 6, 18, 6, [215, 222, 236, 255]);
                self.draw_rect(218, 3, 10, 4, [232, 238, 248, 255]);
            }
            "Hujan" => {
                self.tint_screen(-22, -16, 14);
                // Tetes hujan animasi diagonal
                let offset = (self.frame_tick * 3) as i32;
                for i in 0..28 {
                    let rx = ((i * 29 + offset) % (WIDTH as i32)).abs();
                    let ry = ((i * 19 + offset * 2) % (HEIGHT as i32)).abs();
                    self.draw_rect(rx, ry, 1, 5, [155, 215, 255, 255]);
                }
            }
            _ => {}
        }
    }

    fn render_trainer(&mut self, cam_x: i32, cam_y: i32) {
        let tx = self.trainer_pos.x.round() as i32 - cam_x;
        let ty = self.trainer_pos.y.round() as i32 - cam_y;
        let distance = self.player_pos.sub(self.trainer_pos).norm();
        let frames: &[KawukFrame] = if self.spotted && distance < 28.0 {
            &KAWUK_ATTACK
        } else if self.spotted {
            &KAWUK_WALK
        } else {
            &KAWUK_IDLE
        };
        let interval = if self.spotted { 6 } else { 16 };
        let frame = frames[(self.frame_tick as usize / interval) % frames.len()];
        self.draw_sprite(tx - 4, ty - 8, 24, frame, self.trainer_dir.x < 0.0);
        // Indikator arah hadap Trainer
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        // Opsi 4 - Visualisasi Vektor: arah hadap = normalize(trainer_dir) * 20
        let face_vec = self.trainer_dir.normalize().scale(20.0);
        let face_color = if self.spotted {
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

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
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

/// Tabel penggelap radial: terang penuh di dekat pemain, gelap di tepi layar.
fn vignette_lut() -> Vec<u8> {
    let center_x = WIDTH as f32 / 2.0;
    let center_y = HEIGHT as f32 / 2.0;
    let mut lut = vec![255u8; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let distance = (dx * dx + dy * dy).sqrt();
            let t = ((distance - 64.0) / (150.0 - 64.0)).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            lut[y * WIDTH + x] = ((1.0 - 0.78 * smooth) * 255.0) as u8;
        }
    }
    lut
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
}
