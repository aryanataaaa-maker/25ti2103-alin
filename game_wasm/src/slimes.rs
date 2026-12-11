/// Katalog slime dan keadaan cuaca yang dipakai bersama oleh engine WASM dan server.
/// Server meng-include berkas ini lewat `#[path]` agar validasi `slime_id`
/// dan `current_weather` selalu konsisten dengan engine.

#[derive(Clone, Copy, Debug)]
pub struct SlimeSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub element: &'static str,
    pub max_hp: i32,
    pub attack: i32,
    pub is_starter: bool,
}

pub const SLIME_CATALOG: [SlimeSpec; 4] = [
    SlimeSpec {
        id: "slime_tunas",
        name: "Slime Tunas",
        element: "Daun",
        max_hp: 42,
        attack: 10,
        is_starter: true,
    },
    SlimeSpec {
        id: "slime_bara",
        name: "Slime Bara",
        element: "Api",
        max_hp: 40,
        attack: 12,
        is_starter: true,
    },
    SlimeSpec {
        id: "slime_embun",
        name: "Slime Embun",
        element: "Air",
        max_hp: 36,
        attack: 8,
        is_starter: false,
    },
    SlimeSpec {
        id: "slime_angin",
        name: "Slime Angin",
        element: "Angin",
        max_hp: 34,
        attack: 9,
        is_starter: false,
    },
];

pub const WEATHERS: [&str; 3] = ["Cerah", "Berawan", "Hujan"];
#[allow(dead_code)]
pub const DEFAULT_WEATHER: &str = "Cerah";

pub fn slime_by_id(id: &str) -> Option<&'static SlimeSpec> {
    SLIME_CATALOG.iter().find(|slime| slime.id == id)
}

#[allow(dead_code)]
pub fn is_valid_weather(weather: &str) -> bool {
    WEATHERS.contains(&weather)
}

#[allow(dead_code)]
pub fn weather_index(weather: &str) -> usize {
    WEATHERS
        .iter()
        .position(|&candidate| candidate == weather)
        .unwrap_or(0)
}
