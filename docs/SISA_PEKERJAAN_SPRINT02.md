# Sisa Pekerjaan Sprint 02 (branch `sprint02-integrasi`)

Kondisi per 10 Des 2026, setelah bagian Anggota A (Fatur) dikerjakan.
Acuan: `pembagian_kerja_starter2.md`. **A** = Fatur, **B** = Arya.

## Status singkat

| Bagian | Pemilik | Status |
|---|---|---|
| 1 Toolchain | A | ✅ Selesai (tinggal screenshot Bukti 1.1) |
| 2 `basis.rs` + `cargo test` | A | ✅ Selesai (tinggal screenshot Bukti 2.1, 2.2) |
| 3 Build, server, uji puzzle | A | ⚠️ Build & server OK; **uji puzzle terblokir** |
| 4 Migrasi SQLite & simpan/login ulang | B | ⚠️ Kode server selesai; uji di game + bukti belum |
| 5 Analisis 5.1–5.4 | B | ❓ Tidak ada di repo (cek di jobsheet) |

---

## 1. Pemblokir utama: puzzle jembatan belum ada di game

Dokumen pembagian kerja menganggap kode starter2 (engine + UI puzzle) "sudah jadi", tetapi di branch ini **tidak ada**. Yang sudah ada hanya sisi data/server:

- `game_wasm/src/world.rs` – metadata level `vector_valley` (15×10) dan `vector_bridge` (24×16).
- `game_wasm/src/vector_items.rs` – katalog item A, B, C, D.
- `migrations/02b_player_vectors.sql` + `server/src/main.rs` – penyimpanan `map_id`, `bridge_open`, `vector_ids`.
- `game_wasm/src/basis.rs` + ekspor `basis_determinant`, `basis_spans_plane`, `basis_coordinates` (dari A).

**Belum ada (perlu disepakati siapa yang mengerjakan; usul: B, karena melanjutkan `world.rs`/API-nya, atau ambil dari kode resmi `starter2` dosen bila tersedia):**

- [ ] `lib.rs`: peta Lantai 2 `vector_bridge` (sungai, tepi timur, bendera target (4, 2)), perpindahan level dari `vector_valley`, posisi spawn (32, 112).
- [ ] `lib.rs`: item vektor A–D yang bisa dipungut + getter inventori (`vector_ids`) dan `map_id` untuk disimpan.
- [ ] `lib.rs`: logika jembatan memakai `basis.rs`:
  - pasangan dependen (A, B) → ditolak (`spans_plane == false`);
  - pasangan (C, D) + koefisien salah → pesan **"Koordinat belum tepat"**, titik `c1·C + c2·D` digambar meleset dari bendera;
  - koefisien benar (3, 1) → jembatan terbuka (`bridge_open = true`), pemain bisa menyeberang.
- [ ] `public/index.html`: UI pilih dua vektor + input `c1`, `c2`, tampilkan pesan penolakan/berhasil.
- [ ] `public/index.html`: tombol **Simpan ke SQLite** belum mengirim `map_id`, `bridge_open`, `vector_ids` (sekarang hanya `pos_x`, `pos_y`, `spotted_count`); saat login, data `map_id`/`bridge_open`/`vector_ids` dari server juga belum dipakai untuk memulihkan engine.
- [ ] `GameEngine::new` perlu menerima/mengatur `map_id`, `bridge_open`, dan inventori hasil login.

> [!NOTE]
> Jika ternyata ada `basis.rs` resmi dari starter2 dengan tanda tangan fungsi berbeda (mis. mengembalikan `Option<(f32, f32)>`), sesuaikan pemanggilnya atau tipe kembaliannya; logika rumusnya tetap sama.

---

## 2. Bagian Arya (B) yang masih kurang

- [ ] **Tabel 4.1** – isi dari `migrations/02b_player_vectors.sql`:
  - `player_vectors(id, user_id, item_id, label, x, y)`, `UNIQUE (user_id, item_id)` mencegah item ganda;
  - `player_saves.bridge_open` default 0 → 1 setelah jembatan terbuka (server memakai `MAX(bridge_open, ?)` sehingga tidak bisa kembali 0);
  - nama migrasi tercatat di `schema_migrations`: `01_init.sql`, `02_add_stats.sql`, `02b_player_vectors.sql`.
- [ ] **Tabel 4.2 + Bukti 4.1, 4.2** – simpan → restart server → login ulang → buka `server/game.db` di DB Browser. **Menunggu puzzle (poin 1)** agar `bridge_open`/inventori terisi lewat gameplay, bukan manual.
- [ ] **Bagian 5 (5.1–5.4)** – tidak ditemukan di repo. Jika sudah ditulis di jobsheet, abaikan. Kunci jawaban yang cocok dengan uji unit `basis.rs`: 5.1 det = 0 (B = 2A), 5.2 c = (3, 1), 5.3 c = (1, 3), 5.4 peran `schema_migrations`.
- [ ] `README.md` masih berjudul Bab 3; tambahkan bagian Sprint 02 (migrasi `02b`, cara uji jembatan) bila diminta.
- [ ] Jobsheet Bab 4 (`JOBSHEET_BAB4_VECTOR_VALLEY.docx`) belum ada di `docs/`.

---

## 3. Bagian Fatur (A) yang menunggu / belum bisa diselesaikan

**Bisa langsung dikerjakan sendiri (hanya perlu screenshot):**
- [ ] Bukti 1.1 – terminal 4 perintah toolchain.
- [ ] Bukti 2.1 – `cargo test --locked` di `game_wasm` (5 passed, dua uji `basis::tests::...`).
- [ ] Bukti 2.2 – `basis.rs` di editor.
- [ ] Bukti 3.1 – `wasm-pack build ...` + `cargo run --locked` + halaman `http://localhost:3000`.

**Menunggu puzzle jembatan (poin 1):**
- [ ] Tabel 3.1.
- [ ] Bukti 3.2A – pilih A lalu B → pesan penolakan.
- [ ] Bukti 3.2B – C, D, target (4, 2), koefisien salah → "Koordinat belum tepat", titik meleset dari bendera.
- [ ] Bukti 3.2C – koefisien (3, 1), menyeberang, pemain di tepi timur.

**Bersama:**
- [ ] Review silang: B memeriksa `basis.rs`; A memeriksa Bagian 5 milik B.
- [ ] Identitas jobsheet, checklist 6.1, zip (tanpa `target/` dan `public/pkg/`), kumpulkan di Teams.

> [!IMPORTANT]
> Bukti game (3.2A–C) dan SQLite (4.1–4.2) harus dari satu sesi/komputer dan **akun uji baru** (mis. `uji-sprint02`). Jangan tampilkan kata sandi.
