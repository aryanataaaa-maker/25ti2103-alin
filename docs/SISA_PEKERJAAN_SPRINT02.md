# Sisa Pekerjaan Sprint 02 (branch `sprint02-integrasi`)

Kondisi per 10 Des 2026 setelah seluruh kode program Sprint 02 (engine `lib.rs`, `basis.rs`, `public/index.html`, dan integrasi `server/src/main.rs`) dilengkapi dan lulus uji unit maupun uji persistensi.
Acuan: `pembagian_kerja_starter2.md`. **A** = Fatur, **B** = Arya.

## Status singkat

| Bagian | Pemilik | Status |
|---|---|---|
| 1 Toolchain | A | ✅ Verifikasi selesai (tinggal screenshot Bukti 1.1) |
| 2 `basis.rs` + `cargo test` | A | ✅ Selesai (8 uji `game_wasm` lulus; tinggal screenshot Bukti 2.1, 2.2) |
| 3 Build, server, puzzle jembatan | A | ✅ Kode & WASM selesai; tinggal uji browser & ambil Bukti 3.1, 3.2A–C |
| 4 Migrasi SQLite & simpan/login ulang | B | ✅ Kode server & UI simpan/muat selesai; tinggal uji DB & ambil Bukti 4.1, 4.2 |
| 5 Analisis 5.1–5.4 | B | ❓ Tidak ada di repo (cek di jobsheet) |

---

## 1. Status program (sudah lengkap)

Seluruh fitur program yang sebelumnya belum ada kini sudah terintegrasi penuh:

- `game_wasm/src/basis.rs` – `determinant`, `spans_plane`, `coordinates_in_basis` + 2 uji unit Bab 4.
- `game_wasm/src/lib.rs` – peta Lantai 2 `vector_bridge` (24×16 tile, kamera mengikuti pemain), portal tangga antar lantai, item vektor A–D yang bisa dipungut di tepi barat, bendera target `(4, 2)` di tepi timur, visualisasi garis span 1D dan titik kombinasi linear `c1·v1 + c2·v2`, pembukaan jembatan kayu, serta 3 uji unit tambahan.
- `public/index.html` – tombol pindah lantai (`Ke Lantai 2 (Jembatan)`), panel **Jembatan Vektor (Bab 4)** (inventori 4 vektor, pemilih basis `v1`/`v2`, input `c1`/`c2`, pesan status), dan sinkronisasi penuh `map_id`, `bridge_open`, serta `vector_ids` pada `/api/login` dan `/api/save`.
- `migrations/02b_player_vectors.sql` + `server/src/main.rs` – migrasi idempoten (`schema_migrations`), penyimpanan `player_vectors`, dan `bridge_open` monoton (2 uji unit lulus).

---

## 2. Yang tersisa untuk Fatur (A) – Pengambilan bukti & tabel

Jalankan server dari folder `server/` dengan `cargo run --locked`, lalu buka `http://localhost:3000` dengan **akun uji baru** (mis. `uji-sprint02`):

- [ ] **Bukti 1.1** – screenshot terminal 4 perintah toolchain (`rustc`, `cargo`, `rustup target list --installed`, `wasm-pack`).
- [ ] **Bukti 2.1** – screenshot `cargo test --locked` di `game_wasm` (8 passed, termasuk 2 uji `basis::tests::...`).
- [ ] **Bukti 2.2** – screenshot `game_wasm/src/basis.rs` di editor.
- [ ] **Bukti 3.1** – screenshot terminal `wasm-pack build ...` dan `cargo run --locked` + halaman `http://localhost:3000`.
- [ ] **Tabel 3.1 & Bukti 3.2A–C** (di Lantai 2 `Jembatan Vektor` setelah memungut A, B, C, D):
  - **3.2A**: pilih **A** lalu **B** → screenshot pesan penolakan (`bergantung linear (det = 0.00)`) + garis span merah.
  - **3.2B**: pilih **C** lalu **D**, kirim koefisien salah (mis. `c1 = 1, c2 = 1`) → screenshot pesan `"Koordinat belum tepat!"` + tanda silang merah meleset dari bendera `(4, 2)`.
  - **3.2C**: kirim `c1 = 3, c2 = 1` → jembatan terbuka, seberangi sungai, screenshot pemain berdiri di tepi timur.

---

## 3. Yang tersisa untuk Arya (B) – Tabel SQLite, bukti DB & analisis

- [ ] **Tabel 4.1** – isi dari `migrations/02b_player_vectors.sql`:
  - `player_vectors(id, user_id, item_id, label, x, y)`, `UNIQUE (user_id, item_id)` mencegah item ganda;
  - `player_saves.bridge_open` default `0` → `1` setelah jembatan terbuka;
  - nama migrasi tercatat di `schema_migrations`: `01_init.sql`, `02_add_stats.sql`, `02b_player_vectors.sql`.
- [ ] **Tabel 4.2 & Bukti 4.1–4.2** (langsung melanjutkan sesi uji Fatur di akun yang sama):
  - Klik **Simpan ke SQLite**, catat posisi/inventori/jembatan, stop & jalankan ulang server, login ulang dengan akun yang sama.
  - Buka `server/game.db` dengan DB Browser for SQLite → screenshot **Bukti 4.1** (`player_vectors`, `player_saves`, tanpa kata sandi) dan **Bukti 4.2** (kondisi game setelah login ulang).
- [ ] **Bagian 5 (5.1–5.4)** – cek/lengkapi di jobsheet Bab 4: 5.1 `det = 0` (`B = 2A`), 5.2 `c = (3, 1)`, 5.3 `c = (1, 3)`, 5.4 peran `schema_migrations`.
- [ ] Sertakan file `JOBSHEET_BAB4_VECTOR_VALLEY.docx` di folder `docs/` bila sudah dibagikan dosen.

---

## 4. Dikerjakan bersama sebelum kumpul ke Teams

- [ ] Review silang: B memeriksa `basis.rs`, A memeriksa jawaban Bagian 5 milik B.
- [ ] Lengkapi identitas jobsheet dan checklist 6.1.
- [ ] Buat arsip `.zip` berisi kode sumber, `migrations/02b_player_vectors.sql`, `server/game.db`, dan jobsheet terisi (**kecualikan** folder `target/` dan `public/pkg/`).
