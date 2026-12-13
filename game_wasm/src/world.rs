/// Metadata setiap level yang dipakai bersama oleh engine dan server.
/// Server meng-include berkas ini lewat `#[path]` agar validasi `map_id`
/// dan batas posisi selalu sama dengan dunia di engine.
pub struct Level {
    pub id: &'static str,
    pub columns: usize,
    pub rows: usize,
    // Dipakai engine saat perpindahan level diintegrasikan.
    #[allow(dead_code)]
    pub spawn_x: f32,
    #[allow(dead_code)]
    pub spawn_y: f32,
}

pub const LEVELS: [Level; 6] = [
    Level {
        id: "prison_block",
        columns: 30,
        rows: 22,
        spawn_x: 32.0,
        spawn_y: 112.0,
    },
    Level {
        id: "prison_hall",
        columns: 30,
        rows: 22,
        spawn_x: 32.0,
        spawn_y: 144.0,
    },
    Level {
        id: "prison_caves",
        columns: 30,
        rows: 22,
        spawn_x: 32.0,
        spawn_y: 144.0,
    },
    Level {
        id: "vector_valley",
        columns: 15,
        rows: 10,
        spawn_x: 32.0,
        spawn_y: 112.0,
    },
    Level {
        id: "vector_bridge",
        columns: 24,
        rows: 16,
        spawn_x: 32.0,
        spawn_y: 112.0,
    },
    Level {
        id: "tower_courtyard",
        columns: 15,
        rows: 10,
        spawn_x: 32.0,
        spawn_y: 112.0,
    },
];

pub const DEFAULT_LEVEL_ID: &str = "prison_block";

pub fn level(id: &str) -> Option<&'static Level> {
    LEVELS.iter().find(|level| level.id == id)
}

impl Level {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        (0.0..(self.columns * 16) as f32).contains(&x)
            && (0.0..(self.rows * 16) as f32).contains(&y)
    }
}
