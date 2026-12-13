use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::post,
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;

#[path = "../../game_wasm/src/slimes.rs"]
mod slimes;
#[path = "../../game_wasm/src/vector_items.rs"]
mod vector_items;
#[path = "../../game_wasm/src/world.rs"]
mod world;
use slimes::{is_valid_weather, slime_by_id, DEFAULT_WEATHER, SLIME_CATALOG};
use vector_items::VECTOR_ITEMS;
use world::DEFAULT_LEVEL_ID;

const SESSION_COOKIE: &str = "vector_valley_session";
const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);
const DEFAULT_PORT: u16 = 43104;

type ApiError = (StatusCode, Json<ErrRes>);

struct AppState {
    db: Mutex<Connection>,
    sessions: Mutex<HashMap<String, Session>>,
    auth_slots: Semaphore,
}

struct Session {
    user_id: i64,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct AuthReq {
    username: String,
    password: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
struct CatchRes {
    slime_id: String,
    slime_name: String,
    element: String,
    max_hp: i32,
    attack: i32,
    source: String,
    caught_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct BattleLogEntry {
    battle_id: String,
    turn_no: i64,
    opponent_kind: String,
    opponent_name: String,
    active_slime: String,
    player_action: String,
    enemy_action: String,
    p_attack: f64,
    p_defend: f64,
    player_hp: i64,
    enemy_hp: i64,
    weather: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    created_at: String,
}

#[derive(Serialize)]
struct AuthRes {
    user_id: i64,
    pos_x: f32,
    pos_y: f32,
    map_id: String,
    spotted_count: i64,
    bridge_open: bool,
    vector_ids: Vec<u8>,
    current_weather: String,
    catches: Vec<CatchRes>,
    battle_logs: Vec<BattleLogEntry>,
}

#[derive(Debug, Serialize)]
struct ErrRes {
    error: String,
}

#[derive(Deserialize)]
struct WeatherReq {
    current_weather: String,
}

#[derive(Serialize)]
struct WeatherRes {
    current_weather: String,
}

#[derive(Deserialize)]
struct CatchReq {
    slime_id: String,
}

#[derive(Serialize)]
struct CatchActionRes {
    inserted: bool,
    catches: Vec<CatchRes>,
}

#[derive(Clone, Debug, Deserialize)]
struct BattleTurnReq {
    battle_id: String,
    turn_no: i64,
    opponent_kind: String,
    opponent_name: String,
    active_slime: String,
    player_action: String,
    enemy_action: String,
    p_attack: f64,
    p_defend: f64,
    player_hp: i64,
    enemy_hp: i64,
    weather: String,
    #[serde(default)]
    note: String,
}

#[derive(Serialize)]
struct BattleTurnRes {
    inserted: bool,
    battle_id: String,
    turn_no: i64,
    battle_logs: Vec<BattleLogEntry>,
}

#[derive(Deserialize)]
struct SaveReq {
    pos_x: f32,
    pos_y: f32,
    #[serde(default)]
    map_id: Option<String>,
    #[serde(default)]
    spotted_count: i64,
    #[serde(default)]
    bridge_open: bool,
    #[serde(default)]
    vector_ids: Vec<u8>,
    #[serde(default)]
    current_weather: Option<String>,
    #[serde(default)]
    caught_slime_ids: Vec<String>,
    #[serde(default)]
    battle_logs: Vec<BattleTurnReq>,
}

fn api_error(status: StatusCode, message: &str) -> ApiError {
    (
        status,
        Json(ErrRes {
            error: message.to_string(),
        }),
    )
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    eprintln!("{error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Terjadi kesalahan server.",
    )
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ApiError> {
    mutex.lock().map_err(internal_error)
}

fn hash_password(password: &str) -> Result<String, PasswordError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

fn migrate_passwords(conn: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    conn.pragma_update(None, "secure_delete", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let legacy = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('users') WHERE name = 'password')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if legacy {
        tx.execute_batch("ALTER TABLE users RENAME COLUMN password TO password_hash;")?;
        let accounts = {
            let mut stmt = tx.prepare("SELECT id, password_hash FROM users")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, password) in accounts {
            let hash = hash_password(&password).map_err(|error| error.to_string())?;
            tx.execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![hash, id],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

// Salinan pernyataan migrasi untuk keadaan parsial (tabel atau kolom sudah ada sebagian).
// Berkas SQL di folder migrations/ tetap menjadi sumber utama saat semuanya belum diterapkan.
const PLAYER_VECTORS_TABLE_SQL: &str = "CREATE TABLE player_vectors (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL,
    label TEXT NOT NULL,
    x REAL NOT NULL,
    y REAL NOT NULL,
    UNIQUE (user_id, item_id)
);";
const BRIDGE_OPEN_COLUMN_SQL: &str = "ALTER TABLE player_saves
ADD COLUMN bridge_open INTEGER NOT NULL DEFAULT 0 CHECK (bridge_open IN (0, 1));";

const CURRENT_WEATHER_COLUMN_SQL: &str = "ALTER TABLE player_saves
ADD COLUMN current_weather TEXT NOT NULL DEFAULT 'Cerah'
CHECK (current_weather IN ('Cerah', 'Berawan', 'Hujan'));";
const PLAYER_CATCHES_TABLE_SQL: &str = "CREATE TABLE player_catches (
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
);";
const BATTLE_LOGS_TABLE_SQL: &str = "CREATE TABLE battle_logs (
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
);";

fn table_exists(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |row| row.get(0),
    )
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
        [table, column],
        |row| row.get(0),
    )
}

fn migration_applied(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE name = ?1)",
        [name],
        |row| row.get(0),
    )
}

fn record_migration(conn: &Connection, name: &str) -> rusqlite::Result<()> {
    conn.execute("INSERT INTO schema_migrations (name) VALUES (?1)", [name])?;
    Ok(())
}

/// Menjalankan migrasi secara idempoten dan mencatatnya di `schema_migrations`.
/// Database lama dari Sprint 1 dan Sprint 2 di-bootstrap secara aman tanpa
/// menduplikasi kolom/tabel dan tanpa menghapus progres sebelumnya.
fn migrate_schema(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            name TEXT PRIMARY KEY,
            applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );",
    )?;

    if !migration_applied(&tx, "01_init.sql")? {
        tx.execute_batch(include_str!("../../migrations/01_init.sql"))?;
        record_migration(&tx, "01_init.sql")?;
    }

    if !migration_applied(&tx, "02_add_stats.sql")? {
        if !column_exists(&tx, "player_saves", "spotted_count")? {
            tx.execute_batch(include_str!("../../migrations/02_add_stats.sql"))?;
        }
        record_migration(&tx, "02_add_stats.sql")?;
    }

    if !migration_applied(&tx, "02b_player_vectors.sql")? {
        let vectors_table = table_exists(&tx, "player_vectors")?;
        let bridge_column = column_exists(&tx, "player_saves", "bridge_open")?;
        if !vectors_table && !bridge_column {
            tx.execute_batch(include_str!("../../migrations/02b_player_vectors.sql"))?;
        } else {
            if !vectors_table {
                tx.execute_batch(PLAYER_VECTORS_TABLE_SQL)?;
            }
            if !bridge_column {
                tx.execute_batch(BRIDGE_OPEN_COLUMN_SQL)?;
            }
        }
        record_migration(&tx, "02b_player_vectors.sql")?;
    }

    if !migration_applied(&tx, "03_weather_and_battle.sql")? {
        let weather_col = column_exists(&tx, "player_saves", "current_weather")?;
        let catches_table = table_exists(&tx, "player_catches")?;
        let battle_logs_table = table_exists(&tx, "battle_logs")?;
        if !weather_col && !catches_table && !battle_logs_table {
            tx.execute_batch(include_str!("../../migrations/03_weather_and_battle.sql"))?;
        } else {
            if !weather_col {
                tx.execute_batch(CURRENT_WEATHER_COLUMN_SQL)?;
            }
            if !catches_table {
                tx.execute_batch(PLAYER_CATCHES_TABLE_SQL)?;
            }
            if !battle_logs_table {
                tx.execute_batch(BATTLE_LOGS_TABLE_SQL)?;
            }
        }
        record_migration(&tx, "03_weather_and_battle.sql")?;
    }

    tx.commit()
}

fn resolve_paths() -> (PathBuf, PathBuf) {
    if Path::new("../public").is_dir() {
        (PathBuf::from("game.db"), PathBuf::from("../public"))
    } else {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (manifest_dir.join("game.db"), manifest_dir.join("../public"))
    }
}

fn resolve_port() -> u16 {
    std::env::var("VECTOR_VALLEY_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .filter(|&port| port > 0)
        .unwrap_or(DEFAULT_PORT)
}

#[tokio::main]
async fn main() {
    let (db_path, public_dir) = resolve_paths();
    let mut conn = Connection::open(&db_path).expect("Gagal membuka game.db");
    migrate_schema(&mut conn).expect("Gagal menjalankan migrasi SQLite");
    migrate_passwords(&mut conn).expect("Gagal menjalankan migrasi kata sandi");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    let app = Router::new()
        .route("/api/login", post(login_or_register))
        .route("/api/save", post(save_progress))
        .route("/api/reset", post(reset_progress))
        .route("/api/weather", post(update_weather))
        .route("/api/catch", post(catch_slime))
        .route("/api/battle/turn", post(record_battle_turn))
        .nest_service("/", ServeDir::new(&public_dir))
        .with_state(state);

    let port = resolve_port();
    let bind_addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    println!("Database SQLite: {}", db_path.display());
    println!("Folder statis: {}", public_dir.display());
    println!("Server berjalan di http://localhost:{port}");
    axum::serve(listener, app).await.unwrap();
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

fn require_session_user(state: &AppState, headers: &HeaderMap) -> Result<i64, ApiError> {
    let sessions = lock(&state.sessions)?;
    session_token(headers)
        .and_then(|token| sessions.get(token))
        .filter(|session| session.expires_at > Instant::now())
        .map(|session| session.user_id)
        .ok_or_else(|| {
            api_error(
                StatusCode::UNAUTHORIZED,
                "Sesi berakhir. Silakan login kembali.",
            )
        })
}

fn find_user(conn: &Connection, username: &str) -> rusqlite::Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT id, password_hash FROM users WHERE username = ?1",
        [username],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

fn seed_starter_slimes(conn: &Connection, user_id: i64) -> rusqlite::Result<()> {
    for slime in SLIME_CATALOG.iter().filter(|s| s.is_starter) {
        conn.execute(
            "INSERT INTO player_catches (user_id, slime_id, slime_name, element, max_hp, attack, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'starter')
             ON CONFLICT (user_id, slime_id) DO NOTHING",
            params![
                user_id,
                slime.id,
                slime.name,
                slime.element,
                slime.max_hp,
                slime.attack
            ],
        )?;
    }
    Ok(())
}

fn load_catches(conn: &Connection, user_id: i64) -> rusqlite::Result<Vec<CatchRes>> {
    let mut stmt = conn.prepare(
        "SELECT slime_id, slime_name, element, max_hp, attack, source, caught_at
         FROM player_catches
         WHERE user_id = ?1
         ORDER BY CASE source WHEN 'starter' THEN 0 ELSE 1 END, id ASC",
    )?;
    let rows = stmt.query_map([user_id], |row| {
        Ok(CatchRes {
            slime_id: row.get(0)?,
            slime_name: row.get(1)?,
            element: row.get(2)?,
            max_hp: row.get(3)?,
            attack: row.get(4)?,
            source: row.get(5)?,
            caught_at: row.get(6)?,
        })
    })?;
    rows.collect()
}

fn load_battle_logs(conn: &Connection, user_id: i64) -> rusqlite::Result<Vec<BattleLogEntry>> {
    let mut stmt = conn.prepare(
        "SELECT battle_id, turn_no, opponent_kind, opponent_name, active_slime,
                player_action, enemy_action, p_attack, p_defend, player_hp,
                enemy_hp, weather, note, created_at
         FROM battle_logs
         WHERE user_id = ?1
         ORDER BY id DESC
         LIMIT 50",
    )?;
    let rows = stmt.query_map([user_id], |row| {
        Ok(BattleLogEntry {
            battle_id: row.get(0)?,
            turn_no: row.get(1)?,
            opponent_kind: row.get(2)?,
            opponent_name: row.get(3)?,
            active_slime: row.get(4)?,
            player_action: row.get(5)?,
            enemy_action: row.get(6)?,
            p_attack: row.get(7)?,
            p_defend: row.get(8)?,
            player_hp: row.get(9)?,
            enemy_hp: row.get(10)?,
            weather: row.get(11)?,
            note: row.get(12)?,
            created_at: row.get(13)?,
        })
    })?;
    rows.collect()
}

fn insert_catch(conn: &Connection, user_id: i64, slime_id: &str) -> Result<bool, ApiError> {
    let spec = slime_by_id(slime_id)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "ID slime tidak dikenal."))?;
    let source = if spec.is_starter { "starter" } else { "wild" };
    let affected = conn
        .execute(
            "INSERT INTO player_catches (user_id, slime_id, slime_name, element, max_hp, attack, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (user_id, slime_id) DO NOTHING",
            params![
                user_id,
                spec.id,
                spec.name,
                spec.element,
                spec.max_hp,
                spec.attack,
                source
            ],
        )
        .map_err(internal_error)?;
    Ok(affected > 0)
}

/// Menyimpan satu giliran pertarungan secara idempoten.
/// Kunci unik `UNIQUE (user_id, battle_id, turn_no)` pada `battle_logs` bersama
/// klausa `ON CONFLICT DO NOTHING` menjamin pengiriman ulang giliran yang sama
/// dari peramban tidak pernah menghasilkan baris duplikat di SQLite.
fn insert_battle_turn(
    conn: &Connection,
    user_id: i64,
    req: &BattleTurnReq,
) -> Result<bool, ApiError> {
    let battle_id = req.battle_id.trim();
    if battle_id.is_empty() || battle_id.len() > 80 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "battle_id tidak valid.",
        ));
    }
    if req.turn_no < 1 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nomor giliran (turn_no) harus >= 1.",
        ));
    }
    if req.opponent_kind != "trainer" && req.opponent_kind != "wild" {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Jenis lawan harus 'trainer' atau 'wild'.",
        ));
    }
    if !is_valid_weather(&req.weather) {
        return Err(api_error(StatusCode::BAD_REQUEST, "Cuaca tidak dikenal."));
    }
    if !req.p_attack.is_finite()
        || !req.p_defend.is_finite()
        || !(0.0..=1.0).contains(&req.p_attack)
        || !(0.0..=1.0).contains(&req.p_defend)
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nilai peluang harus berada dalam rentang [0, 1].",
        ));
    }
    if req.player_hp < 0 || req.enemy_hp < 0 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nilai HP tidak boleh negatif.",
        ));
    }

    let affected = conn
        .execute(
            "INSERT INTO battle_logs (
                user_id, battle_id, turn_no, opponent_kind, opponent_name,
                active_slime, player_action, enemy_action, p_attack, p_defend,
                player_hp, enemy_hp, weather, note
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ON CONFLICT (user_id, battle_id, turn_no) DO NOTHING",
            params![
                user_id,
                battle_id,
                req.turn_no,
                req.opponent_kind,
                req.opponent_name.trim(),
                req.active_slime.trim(),
                req.player_action.trim(),
                req.enemy_action.trim(),
                req.p_attack,
                req.p_defend,
                req.player_hp,
                req.enemy_hp,
                req.weather,
                req.note.trim(),
            ],
        )
        .map_err(internal_error)?;
    Ok(affected > 0)
}

fn authenticate(db: &Mutex<Connection>, req: AuthReq) -> Result<AuthRes, ApiError> {
    let username = req.username.trim();
    let existing = {
        let conn = lock(db)?;
        find_user(&conn, username).map_err(internal_error)?
    };
    let (user_id, stored_hash) = match existing {
        Some(user) => user,
        None => {
            let hash = hash_password(&req.password).map_err(internal_error)?;
            let conn = lock(db)?;
            conn.execute(
                "INSERT INTO users (username, password_hash) VALUES (?1, ?2) ON CONFLICT(username) DO NOTHING",
                params![username, hash],
            )
            .map_err(internal_error)?;
            find_user(&conn, username)
                .map_err(internal_error)?
                .ok_or_else(|| internal_error("Akun tidak ditemukan setelah registrasi"))?
        }
    };
    let parsed_hash = PasswordHash::new(&stored_hash).map_err(internal_error)?;
    match Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash) {
        Ok(()) => (),
        Err(PasswordError::Password) => {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Kata sandi untuk akun ini salah.",
            ))
        }
        Err(error) => return Err(internal_error(error)),
    }

    let conn = lock(db)?;
    conn.execute(
        "INSERT OR IGNORE INTO player_saves (user_id, map_id, current_weather)
         VALUES (?1, ?2, ?3)",
        params![user_id, DEFAULT_LEVEL_ID, DEFAULT_WEATHER],
    )
    .map_err(internal_error)?;
    seed_starter_slimes(&conn, user_id).map_err(internal_error)?;

    let (pos_x, pos_y, map_id, spotted_count, bridge_open, current_weather) = conn
        .query_row(
            "SELECT pos_x, pos_y, map_id, spotted_count, bridge_open, current_weather
             FROM player_saves WHERE user_id = ?1",
            [user_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .map_err(internal_error)?;

    let mut stmt = conn
        .prepare("SELECT item_id FROM player_vectors WHERE user_id = ?1 ORDER BY item_id")
        .map_err(internal_error)?;
    let vector_ids = stmt
        .query_map([user_id], |row| row.get(0))
        .map_err(internal_error)?
        .collect::<rusqlite::Result<Vec<u8>>>()
        .map_err(internal_error)?;

    let catches = load_catches(&conn, user_id).map_err(internal_error)?;
    let battle_logs = load_battle_logs(&conn, user_id).map_err(internal_error)?;

    Ok(AuthRes {
        user_id,
        pos_x,
        pos_y,
        map_id,
        spotted_count,
        bridge_open,
        vector_ids,
        current_weather,
        catches,
        battle_logs,
    })
}

async fn login_or_register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AuthReq>,
) -> Result<(HeaderMap, Json<AuthRes>), ApiError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nama pengguna dan kata sandi wajib diisi.",
        ));
    }
    let auth_state = Arc::clone(&state);
    let response = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Server sedang sibuk. Coba login lagi.",
            )
        })?;
        authenticate(&auth_state.db, req)
    })
    .await
    .map_err(internal_error)??;

    let mut random = [0; 32];
    OsRng.try_fill_bytes(&mut random).map_err(internal_error)?;
    let token = SaltString::encode_b64(&random)
        .map_err(internal_error)?
        .to_string();
    let mut response_headers = HeaderMap::new();
    let cookie = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}",
        SESSION_TTL.as_secs(),
    );
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let mut sessions = lock(&state.sessions)?;
    let now = Instant::now();
    sessions.retain(|_, session| session.expires_at > now);
    if let Some(previous) = session_token(&headers) {
        sessions.remove(previous);
    }
    sessions.insert(
        token,
        Session {
            user_id: response.user_id,
            expires_at: now + SESSION_TTL,
        },
    );
    Ok((response_headers, Json(response)))
}

async fn update_weather(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<WeatherReq>,
) -> Result<Json<WeatherRes>, ApiError> {
    let user_id = require_session_user(&state, &headers)?;
    if !is_valid_weather(&req.current_weather) {
        return Err(api_error(StatusCode::BAD_REQUEST, "Cuaca tidak dikenal."));
    }
    let conn = lock(&state.db)?;
    let affected = conn
        .execute(
            "UPDATE player_saves
             SET current_weather = ?1, updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?2",
            params![req.current_weather, user_id],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    Ok(Json(WeatherRes {
        current_weather: req.current_weather,
    }))
}

async fn catch_slime(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CatchReq>,
) -> Result<Json<CatchActionRes>, ApiError> {
    let user_id = require_session_user(&state, &headers)?;
    let conn = lock(&state.db)?;
    let inserted = insert_catch(&conn, user_id, req.slime_id.trim())?;
    let catches = load_catches(&conn, user_id).map_err(internal_error)?;
    Ok(Json(CatchActionRes { inserted, catches }))
}

async fn record_battle_turn(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<BattleTurnReq>,
) -> Result<Json<BattleTurnRes>, ApiError> {
    let user_id = require_session_user(&state, &headers)?;
    let conn = lock(&state.db)?;
    let inserted = insert_battle_turn(&conn, user_id, &req)?;
    let battle_logs = load_battle_logs(&conn, user_id).map_err(internal_error)?;
    Ok(Json(BattleTurnRes {
        inserted,
        battle_id: req.battle_id,
        turn_no: req.turn_no,
        battle_logs,
    }))
}

async fn save_progress(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SaveReq>,
) -> Result<&'static str, ApiError> {
    let user_id = require_session_user(&state, &headers)?;
    let map_id = req.map_id.as_deref().unwrap_or(DEFAULT_LEVEL_ID);
    let level = world::level(map_id)
        .ok_or_else(|| api_error(StatusCode::BAD_REQUEST, "Lantai tidak dikenal."))?;
    if !level.contains(req.pos_x, req.pos_y) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Posisi di luar batas lantai.",
        ));
    }
    if req
        .vector_ids
        .iter()
        .any(|&id| usize::from(id) >= VECTOR_ITEMS.len())
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "ID item vektor tidak dikenal.",
        ));
    }
    if let Some(ref weather) = req.current_weather {
        if !is_valid_weather(weather) {
            return Err(api_error(StatusCode::BAD_REQUEST, "Cuaca tidak dikenal."));
        }
    }

    let mut conn = lock(&state.db)?;
    let tx = conn.transaction().map_err(internal_error)?;
    let affected = tx
        .execute(
            "UPDATE player_saves
             SET pos_x = ?1, pos_y = ?2, map_id = ?3, spotted_count = ?4,
                 bridge_open = MAX(bridge_open, ?5),
                 current_weather = COALESCE(?6, current_weather),
                 updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?7",
            params![
                req.pos_x,
                req.pos_y,
                map_id,
                req.spotted_count.max(0),
                req.bridge_open,
                req.current_weather,
                user_id
            ],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    for id in req.vector_ids {
        let (label, x, y) = VECTOR_ITEMS[usize::from(id)];
        tx.execute(
            "INSERT INTO player_vectors (user_id, item_id, label, x, y)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (user_id, item_id) DO NOTHING",
            params![user_id, id, label, x, y],
        )
        .map_err(internal_error)?;
    }
    for slime_id in &req.caught_slime_ids {
        insert_catch(&tx, user_id, slime_id.trim())?;
    }
    for log in &req.battle_logs {
        insert_battle_turn(&tx, user_id, log)?;
    }
    tx.commit().map_err(internal_error)?;
    Ok("OK")
}

fn reset_user_progress(conn: &mut Connection, user_id: i64) -> Result<AuthRes, ApiError> {
    let default_lvl = world::level(DEFAULT_LEVEL_ID)
        .ok_or_else(|| internal_error("Default level tidak ditemukan"))?;
    let tx = conn.transaction().map_err(internal_error)?;
    let affected = tx
        .execute(
            "UPDATE player_saves
             SET pos_x = ?1, pos_y = ?2, map_id = ?3, spotted_count = 0,
                 bridge_open = 0, current_weather = ?4, updated_at = CURRENT_TIMESTAMP
             WHERE user_id = ?5",
            params![
                default_lvl.spawn_x,
                default_lvl.spawn_y,
                DEFAULT_LEVEL_ID,
                DEFAULT_WEATHER,
                user_id
            ],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    tx.execute("DELETE FROM player_vectors WHERE user_id = ?1", [user_id])
        .map_err(internal_error)?;
    tx.execute("DELETE FROM battle_logs WHERE user_id = ?1", [user_id])
        .map_err(internal_error)?;
    tx.execute("DELETE FROM player_catches WHERE user_id = ?1", [user_id])
        .map_err(internal_error)?;
    seed_starter_slimes(&tx, user_id).map_err(internal_error)?;
    tx.commit().map_err(internal_error)?;

    let catches = load_catches(conn, user_id).map_err(internal_error)?;
    let battle_logs = load_battle_logs(conn, user_id).map_err(internal_error)?;
    Ok(AuthRes {
        user_id,
        pos_x: default_lvl.spawn_x,
        pos_y: default_lvl.spawn_y,
        map_id: DEFAULT_LEVEL_ID.to_string(),
        spotted_count: 0,
        bridge_open: false,
        vector_ids: Vec::new(),
        current_weather: DEFAULT_WEATHER.to_string(),
        catches,
        battle_logs,
    })
}

async fn reset_progress(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<AuthRes>, ApiError> {
    let user_id = require_session_user(&state, &headers)?;
    let mut conn = lock(&state.db)?;
    let res = reset_user_progress(&mut conn, user_id)?;
    Ok(Json(res))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied_migrations(conn: &Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare("SELECT name FROM schema_migrations ORDER BY applied_at, name")
            .unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<String>>>()
            .unwrap()
    }

    #[test]
    fn bootstraps_legacy_database_without_duplicating_columns() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../../migrations/01_init.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../../migrations/02_add_stats.sql"))
            .unwrap();

        migrate_schema(&mut conn).unwrap();

        assert!(column_exists(&conn, "player_saves", "spotted_count").unwrap());
        assert!(table_exists(&conn, "player_vectors").unwrap());
        assert!(column_exists(&conn, "player_saves", "bridge_open").unwrap());
        assert!(column_exists(&conn, "player_saves", "current_weather").unwrap());
        assert!(table_exists(&conn, "player_catches").unwrap());
        assert!(table_exists(&conn, "battle_logs").unwrap());
        assert_eq!(
            applied_migrations(&conn),
            [
                "01_init.sql",
                "02_add_stats.sql",
                "02b_player_vectors.sql",
                "03_weather_and_battle.sql",
            ]
        );

        migrate_schema(&mut conn).unwrap();
        assert_eq!(applied_migrations(&conn).len(), 4);
    }

    #[test]
    fn fresh_database_applies_every_migration_once() {
        let mut conn = Connection::open_in_memory().unwrap();

        migrate_schema(&mut conn).unwrap();
        migrate_schema(&mut conn).unwrap();

        assert_eq!(
            applied_migrations(&conn),
            [
                "01_init.sql",
                "02_add_stats.sql",
                "02b_player_vectors.sql",
                "03_weather_and_battle.sql",
            ]
        );
    }

    #[test]
    fn battle_logs_unique_key_prevents_duplicate_turn_on_retry() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate_schema(&mut conn).unwrap();
        let db = Mutex::new(conn);

        let user = authenticate(
            &db,
            AuthReq {
                username: "uji-sprint03".to_string(),
                password: "Markov-Uji-2026!".to_string(),
            },
        )
        .unwrap();
        assert_eq!(user.map_id, "prison_block");
        assert_eq!(user.current_weather, "Cerah");
        assert_eq!(user.catches.len(), 2);

        let turn = BattleTurnReq {
            battle_id: "duel-trainer-001".to_string(),
            turn_no: 1,
            opponent_kind: "trainer".to_string(),
            opponent_name: "Trainer Menara".to_string(),
            active_slime: "Slime Tunas".to_string(),
            player_action: "Serang".to_string(),
            enemy_action: "Serang".to_string(),
            p_attack: 0.8,
            p_defend: 0.2,
            player_hp: 34,
            enemy_hp: 30,
            weather: "Cerah".to_string(),
            note: "Giliran pertama duel Trainer".to_string(),
        };

        let guard = db.lock().unwrap();
        let first = insert_battle_turn(&guard, user.user_id, &turn).unwrap();
        let retry = insert_battle_turn(&guard, user.user_id, &turn).unwrap();
        assert!(first, "Pengiriman pertama harus menyimpan 1 baris");
        assert!(
            !retry,
            "Pengiriman ulang giliran yang sama harus diabaikan oleh UNIQUE (user_id, battle_id, turn_no)"
        );

        let total: i64 = guard
            .query_row(
                "SELECT COUNT(*) FROM battle_logs WHERE user_id = ?1 AND battle_id = ?2 AND turn_no = ?3",
                params![user.user_id, "duel-trainer-001", 1],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(total, 1);
    }

    #[test]
    fn persistence_reloads_catches_weather_and_battle_logs() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate_schema(&mut conn).unwrap();
        let db = Mutex::new(conn);

        let initial = authenticate(
            &db,
            AuthReq {
                username: "uji-relogin".to_string(),
                password: "Markov-Uji-2026!".to_string(),
            },
        )
        .unwrap();
        {
            let guard = db.lock().unwrap();
            guard
                .execute(
                    "UPDATE player_saves SET current_weather = ?1 WHERE user_id = ?2",
                    params!["Hujan", initial.user_id],
                )
                .unwrap();
            assert!(insert_catch(&guard, initial.user_id, "slime_embun").unwrap());
            assert!(!insert_catch(&guard, initial.user_id, "slime_embun").unwrap());
            insert_battle_turn(
                &guard,
                initial.user_id,
                &BattleTurnReq {
                    battle_id: "wild-embun-001".to_string(),
                    turn_no: 1,
                    opponent_kind: "wild".to_string(),
                    opponent_name: "Slime Embun".to_string(),
                    active_slime: "Slime Bara".to_string(),
                    player_action: "Tangkap".to_string(),
                    enemy_action: "Bertahan".to_string(),
                    p_attack: 0.8,
                    p_defend: 0.2,
                    player_hp: 36,
                    enemy_hp: 16,
                    weather: "Hujan".to_string(),
                    note: "Berhasil menangkap Slime Embun".to_string(),
                },
            )
            .unwrap();
        }

        let reloaded = authenticate(
            &db,
            AuthReq {
                username: "uji-relogin".to_string(),
                password: "Markov-Uji-2026!".to_string(),
            },
        )
        .unwrap();
        assert_eq!(reloaded.current_weather, "Hujan");
        assert_eq!(reloaded.catches.len(), 3);
        assert!(reloaded.catches.iter().any(|c| c.slime_id == "slime_embun"));
        assert_eq!(reloaded.battle_logs.len(), 1);
        assert_eq!(reloaded.battle_logs[0].battle_id, "wild-embun-001");
        assert_eq!(reloaded.battle_logs[0].player_action, "Tangkap");
    }

    #[test]
    fn reset_progress_restores_initial_state_and_starter_slimes() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate_schema(&mut conn).unwrap();
        let db = Mutex::new(conn);

        let user = authenticate(
            &db,
            AuthReq {
                username: "uji-reset".to_string(),
                password: "Markov-Uji-2026!".to_string(),
            },
        )
        .unwrap();
        {
            let mut guard = db.lock().unwrap();
            guard
                .execute(
                    "UPDATE player_saves SET map_id = 'tower_courtyard', pos_x = 120.0, pos_y = 80.0,
                     spotted_count = 7, bridge_open = 1, current_weather = 'Hujan' WHERE user_id = ?1",
                    [user.user_id],
                )
                .unwrap();
            guard
                .execute(
                    "INSERT INTO player_vectors (user_id, item_id, label, x, y) VALUES (?1, 0, 'A', 1.0, 2.0)",
                    [user.user_id],
                )
                .unwrap();
            assert!(insert_catch(&guard, user.user_id, "slime_angin").unwrap());

            let reset = reset_user_progress(&mut guard, user.user_id).unwrap();
            assert_eq!(reset.map_id, DEFAULT_LEVEL_ID);
            assert_eq!(reset.spotted_count, 0);
            assert!(!reset.bridge_open);
            assert_eq!(reset.current_weather, "Cerah");
            assert!(reset.vector_ids.is_empty());
            assert_eq!(reset.catches.len(), 2);
            assert!(reset.battle_logs.is_empty());
        }
    }
}
