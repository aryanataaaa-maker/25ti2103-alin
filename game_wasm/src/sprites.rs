// Sprite raw RGBA hasil tools/png_to_rgba.py. Jangan edit manual:
// perbarui sumber .aseprite / PNG di assets/png lalu jalankan skrip konversi.

pub type KawukFrame = &'static [u8; 24 * 24 * 4];
pub type TahananFrame = &'static [u8; 16 * 16 * 4];
pub type PerahuFrame = &'static [u8; 24 * 16 * 4];
pub type Sprite16Frame = &'static [u8; 16 * 16 * 4];

pub const KAWUK_IDLE: [KawukFrame; 2] = [
    include_bytes!("../../assets/sprites/kawuk_idle_0.rgba"),
    include_bytes!("../../assets/sprites/kawuk_idle_1.rgba"),
];

pub const KAWUK_WALK: [KawukFrame; 4] = [
    include_bytes!("../../assets/sprites/kawuk_walk_0.rgba"),
    include_bytes!("../../assets/sprites/kawuk_walk_1.rgba"),
    include_bytes!("../../assets/sprites/kawuk_walk_2.rgba"),
    include_bytes!("../../assets/sprites/kawuk_walk_3.rgba"),
];

pub const KAWUK_ATTACK: [KawukFrame; 2] = [
    include_bytes!("../../assets/sprites/kawuk_attack_0.rgba"),
    include_bytes!("../../assets/sprites/kawuk_attack_1.rgba"),
];

pub const TAHANAN_IDLE: TahananFrame = include_bytes!("../../assets/sprites/tahanan_idle.rgba");

pub const TAHANAN_WALK: [TahananFrame; 2] = [
    include_bytes!("../../assets/sprites/tahanan_walk_0.rgba"),
    include_bytes!("../../assets/sprites/tahanan_walk_1.rgba"),
];

pub const PERAHU_IDLE: [PerahuFrame; 2] = [
    include_bytes!("../../assets/sprites/perahu_0.rgba"),
    include_bytes!("../../assets/sprites/perahu_1.rgba"),
];

pub const PENJAGA_IDLE: Sprite16Frame = include_bytes!("../../assets/sprites/penjaga_idle.rgba");

pub const SLIME_EMBUN_IDLE: [Sprite16Frame; 2] = [
    include_bytes!("../../assets/sprites/slime_embun_0.rgba"),
    include_bytes!("../../assets/sprites/slime_embun_1.rgba"),
];

pub const SLIME_ANGIN_IDLE: [Sprite16Frame; 2] = [
    include_bytes!("../../assets/sprites/slime_angin_0.rgba"),
    include_bytes!("../../assets/sprites/slime_angin_1.rgba"),
];

pub const SIPIR_IDLE: Sprite16Frame = include_bytes!("../../assets/sprites/sipir_idle.rgba");

pub const SIPIR_WALK: [Sprite16Frame; 2] = [
    include_bytes!("../../assets/sprites/sipir_walk_0.rgba"),
    include_bytes!("../../assets/sprites/sipir_walk_1.rgba"),
];

pub const NAPI_SENIOR_IDLE: Sprite16Frame =
    include_bytes!("../../assets/sprites/napi_senior_idle.rgba");

pub const NAPI_SAKSI_IDLE: Sprite16Frame =
    include_bytes!("../../assets/sprites/napi_saksi_idle.rgba");

#[allow(dead_code)]
pub const OBOR_FIRE: [Sprite16Frame; 2] = [
    include_bytes!("../../assets/sprites/obor_0.rgba"),
    include_bytes!("../../assets/sprites/obor_1.rgba"),
];
