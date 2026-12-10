// Bab 4: dipakai puzzle Jembatan Vektor; diekspor ke JS lewat fungsi `basis_*`.
mod basis;
mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

const WIND_FORCE: Vec2 = Vec2 { x: 0.3, y: 0.0 };

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Wind Zone
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

/// Bab 4: `det [a b]` untuk dua vektor kolom `a`, `b`.
#[wasm_bindgen]
pub fn basis_determinant(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    basis::determinant(Vec2::new(ax, ay), Vec2::new(bx, by))
}

/// Bab 4: `true` jika `a`, `b` bebas linear (merentang R^2) dan sah sebagai basis jembatan.
#[wasm_bindgen]
pub fn basis_spans_plane(ax: f32, ay: f32, bx: f32, by: f32) -> bool {
    basis::spans_plane(Vec2::new(ax, ay), Vec2::new(bx, by))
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
    basis::coordinates_in_basis(Vec2::new(ax, ay), Vec2::new(bx, by), Vec2::new(tx, ty))
        .map(|c| vec![c.x, c.y])
}

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            input_mask: 0,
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

        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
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

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let tile = MAP[ty][tx];
                let c = match tile {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [70, 180, 215, 255],
                    _ => [130, 200, 100, 255],
                };
                let (px, py) = (tx as i32 * 16, ty as i32 * 16);
                self.draw_rect(px, py, 16, 16, c);
                if tile == 3 {
                    // Penanda visual arah angin w = (0.3, 0.0) ke kanan
                    let wind_mark = [205, 245, 255, 255];
                    self.draw_rect(px + 3, py + 5, 8, 1, wind_mark);
                    self.draw_rect(px + 10, py + 4, 1, 3, wind_mark);
                    self.draw_rect(px + 5, py + 11, 8, 1, wind_mark);
                    self.draw_rect(px + 12, py + 10, 1, 3, wind_mark);
                }
            }
        }
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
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
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );

        // Opsi 4 - Visualisasi Vektor: arah kecepatan = player_vel * 12
        if self.player_vel.norm() > 1e-6 {
            let vel_vec = self.player_vel.scale(12.0);
            for i in 0..=10 {
                let f = i as f32 / 10.0;
                self.draw_rect(
                    self.player_pos.x as i32 + 8 + (vel_vec.x * f) as i32,
                    self.player_pos.y as i32 + 8 + (vel_vec.y * f) as i32,
                    2,
                    2,
                    [255, 255, 255, 255],
                );
            }
        }
    }
}
