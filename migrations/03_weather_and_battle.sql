-- Sprint 03 (Bab 5 - Rantai Markov di Pelataran Menara):
-- 1. Menyimpan cuaca aktif pada player_saves.
-- 2. Menyimpan koleksi slime pemain (starter dan tangkapan liar) di player_catches.
-- 3. Menyimpan riwayat giliran pertarungan di battle_logs dengan kunci unik
--    UNIQUE (user_id, battle_id, turn_no) agar pengiriman ulang giliran yang sama
--    dari peramban tidak menghasilkan baris ganda.

ALTER TABLE player_saves
ADD COLUMN current_weather TEXT NOT NULL DEFAULT 'Cerah'
CHECK (current_weather IN ('Cerah', 'Berawan', 'Hujan'));

CREATE TABLE player_catches (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    slime_id TEXT NOT NULL,
    slime_name TEXT NOT NULL,
    element TEXT NOT NULL,
    max_hp INTEGER NOT NULL,
    attack INTEGER NOT NULL,
    source TEXT NOT NULL DEFAULT 'wild' CHECK (source IN ('starter', 'wild')),
    caught_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (user_id, slime_id)
);

CREATE TABLE battle_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    battle_id TEXT NOT NULL,
    turn_no INTEGER NOT NULL CHECK (turn_no >= 1),
    opponent_kind TEXT NOT NULL CHECK (opponent_kind IN ('trainer', 'wild')),
    opponent_name TEXT NOT NULL,
    active_slime TEXT NOT NULL,
    player_action TEXT NOT NULL,
    enemy_action TEXT NOT NULL,
    p_attack REAL NOT NULL,
    p_defend REAL NOT NULL,
    player_hp INTEGER NOT NULL,
    enemy_hp INTEGER NOT NULL,
    weather TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE (user_id, battle_id, turn_no)
);
