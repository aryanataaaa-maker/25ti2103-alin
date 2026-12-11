mod basis;
mod linalg;
#[allow(dead_code)]
mod markov;
mod vector_items;
mod world;

use basis::{coordinates_in_basis, determinant, spans_plane};
use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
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

// Tile legend:
// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Wind Zone,
// 4 = Portal/Tangga antar lantai, 5 = Sungai, 6 = Jembatan, 7 = Panel Jembatan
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
        };
        engine.render();
        engine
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

    pub fn set_level(&mut self, map_id: &str) {
        if let Some(lvl) = level(map_id) {
            self.map_id = lvl.id.to_string();
            self.player_pos = Vec2::new(lvl.spawn_x, lvl.spawn_y);
            self.player_vel = Vec2::new(0.0, 0.0);
            self.spotted = false;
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
            let target_level = if self.map_id == LEVEL_VALLEY_ID {
                LEVEL_BRIDGE_ID
            } else {
                LEVEL_VALLEY_ID
            };
            self.set_level(target_level);
            return;
        }

        if self.map_id == LEVEL_BRIDGE_ID {
            self.spotted = false;
            self.pickup_nearby_vectors();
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
        if self.map_id == LEVEL_BRIDGE_ID {
            MAP_BRIDGE[ty][tx]
        } else {
            MAP_VALLEY[ty][tx]
        }
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 5 => true,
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

    fn render(&mut self) {
        let (cols, rows) = self.map_dims();
        let (cam_x, cam_y) = self.camera_offset();

        for ty in 0..rows {
            for tx in 0..cols {
                let tile = if self.map_id == LEVEL_BRIDGE_ID {
                    MAP_BRIDGE[ty][tx]
                } else {
                    MAP_VALLEY[ty][tx]
                };
                let (px, py) = (tx as i32 * 16 - cam_x, ty as i32 * 16 - cam_y);
                if px + 16 <= 0 || px >= WIDTH as i32 || py + 16 <= 0 || py >= HEIGHT as i32 {
                    continue;
                }
                let base_color = match tile {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [70, 180, 215, 255],
                    4 => [155, 115, 225, 255],
                    5 => [50, 125, 210, 255],
                    6 => {
                        if self.bridge_open {
                            [185, 125, 65, 255]
                        } else {
                            [50, 125, 210, 255]
                        }
                    }
                    7 => [95, 110, 145, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(px, py, 16, 16, base_color);

                match tile {
                    3 => {
                        // Penanda visual arah angin w = (0.3, 0.0) ke kanan
                        let wind_mark = [205, 245, 255, 255];
                        self.draw_rect(px + 3, py + 5, 8, 1, wind_mark);
                        self.draw_rect(px + 10, py + 4, 1, 3, wind_mark);
                        self.draw_rect(px + 5, py + 11, 8, 1, wind_mark);
                        self.draw_rect(px + 12, py + 10, 1, 3, wind_mark);
                    }
                    4 => {
                        // Tangga / portal perpindahan lantai
                        let step = [245, 220, 110, 255];
                        self.draw_rect(px + 2, py + 3, 12, 2, step);
                        self.draw_rect(px + 2, py + 7, 12, 2, step);
                        self.draw_rect(px + 2, py + 11, 12, 2, step);
                    }
                    5 => {
                        let wave = [95, 170, 240, 255];
                        self.draw_rect(px + 2, py + 4, 6, 1, wave);
                        self.draw_rect(px + 8, py + 11, 6, 1, wave);
                    }
                    6 => {
                        if self.bridge_open {
                            let rail = [115, 70, 30, 255];
                            let gap = [145, 92, 42, 255];
                            if ty == 7 {
                                self.draw_rect(px, py, 16, 2, rail);
                            }
                            if ty == 8 {
                                self.draw_rect(px, py + 14, 16, 2, rail);
                            }
                            self.draw_rect(px + 7, py + 2, 1, 12, gap);
                            self.draw_rect(px + 15, py + 2, 1, 12, gap);
                        } else {
                            let guide = [130, 195, 245, 255];
                            self.draw_rect(px + 2, py + 7, 4, 2, guide);
                            self.draw_rect(px + 10, py + 7, 4, 2, guide);
                        }
                    }
                    7 => {
                        // Panel / konsol kontrol jembatan
                        self.draw_rect(px + 2, py + 2, 12, 12, [60, 72, 100, 255]);
                        let screen = if self.bridge_open {
                            [130, 235, 130, 255]
                        } else {
                            [115, 235, 255, 255]
                        };
                        self.draw_rect(px + 4, py + 4, 8, 5, screen);
                        self.draw_rect(px + 5, py + 11, 6, 2, [245, 200, 90, 255]);
                    }
                    _ => {}
                }
            }
        }

        if self.map_id == LEVEL_BRIDGE_ID {
            self.render_bridge_overlay(cam_x, cam_y);
        } else {
            self.render_trainer(cam_x, cam_y);
        }

        // Pemain (kotak merah 12x12)
        let player_sx = self.player_pos.x.round() as i32 - cam_x;
        let player_sy = self.player_pos.y.round() as i32 - cam_y;
        self.draw_rect(player_sx + 2, player_sy + 2, 12, 12, [225, 55, 55, 255]);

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
    }

    fn render_trainer(&mut self, cam_x: i32, cam_y: i32) {
        let tx = self.trainer_pos.x.round() as i32 - cam_x;
        let ty = self.trainer_pos.y.round() as i32 - cam_y;
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);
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
                        // Tanda silang merah/oranye menandakan titik meleset dari bendera (4, 2)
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
        assert_eq!(engine.get_vector_ids(), vec![0]); // Item A di (64, 48) langsung terpungut

        // Jembatan belum terbuka: tile jembatan (kolom 11, baris 7 -> x=176, y=112) padat
        assert!(engine.is_solid(180.0, 120.0));

        // Setelah jembatan dibuka, tile jembatan bisa dilalui sampai tepi timur
        engine.collected_vectors = [true; 4];
        engine.try_build_bridge(2, 3, 3.0, 1.0);
        assert!(!engine.is_solid(180.0, 120.0));
        assert!(engine.is_solid(180.0, 40.0)); // Air sungai di luar jembatan tetap padat

        let east_engine = GameEngine::new(256.0, 112.0, LEVEL_BRIDGE_ID, true, &[2, 3]);
        assert!(east_engine.is_on_east_bank());
    }

    #[test]
    fn wind_zone_and_level_switching_work() {
        // Wind Zone (tile 3) di baris 8, kolom 5 (x=80, y=128) mendorong +0.3 px/frame ke kanan
        let mut engine = GameEngine::new(80.0, 128.0, LEVEL_VALLEY_ID, false, &[]);
        engine.update();
        assert!((engine.get_pos_x() - 80.3).abs() < 1e-4);
        assert!((engine.get_pos_y() - 128.0).abs() < 1e-4);

        // Perpindahan level ke Lantai 2 memakai spawn (32, 112)
        engine.set_level(LEVEL_BRIDGE_ID);
        assert_eq!(engine.get_map_id(), LEVEL_BRIDGE_ID);
        assert!((engine.get_pos_x() - 32.0).abs() < 1e-4);
        assert!((engine.get_pos_y() - 112.0).abs() < 1e-4);
    }
}
