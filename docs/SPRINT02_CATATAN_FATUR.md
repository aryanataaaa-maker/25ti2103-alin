# Catatan Pengerjaan Sprint 02 – Anggota A (Fatur)

Bahan isian jobsheet Bab 4 (Jembatan Vektor) untuk Bagian 1, 2, dan 3.
Branch: `sprint02-integrasi`.

## Bagian 1 – Toolchain (Tabel 1.3)

| Perintah | Hasil |
|---|---|
| `rustc --version` | `rustc 1.98.1 (48a229cea 2026-09-01)` |
| `cargo --version` | `cargo 1.98.1 (797e8a9bc 2026-08-05)` |
| `rustup target list --installed` | `wasm32-unknown-unknown`, `x86_64-pc-windows-msvc` |
| `wasm-pack --version` | `wasm-pack 0.15.1` |

> **Bukti 1.1**: screenshot terminal yang menjalankan keempat perintah di atas.

## Bagian 2 – `game_wasm/src/basis.rs`

Tiga fungsi diisi (sebelumnya `todo!()` di starter):

| Fungsi | Isi |
|---|---|
| `determinant(a, b)` | `a.x * b.y - a.y * b.x` (det matriks kolom `[a b]`) |
| `spans_plane(a, b)` | `determinant(a, b).abs() > 1e-6` |
| `coordinates_in_basis(a, b, t)` | `None` jika tidak merentang; selain itu Cramer `c1 = det[t b]/det`, `c2 = det[a t]/det` |

### Isian Kode 2.1

```rust
pub fn determinant(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

pub fn spans_plane(a: Vec2, b: Vec2) -> bool {
    determinant(a, b).abs() > DET_EPSILON // 1e-6
}

pub fn coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2> {
    if !spans_plane(a, b) {
        return None;
    }
    let det = determinant(a, b);
    let c1 = determinant(target, b) / det;
    let c2 = determinant(a, target) / det;
    Some(Vec2::new(c1, c2))
}
```

### Hasil `cargo test --locked` (folder `game_wasm`)

```text
running 8 tests
test basis::tests::test_coordinates_in_basis_follow_basis_order ... ok
test basis::tests::test_dependent_vectors_do_not_span_plane ... ok
test linalg::tests::test_dot_and_norm ... ok
test linalg::tests::test_projection_and_slide ... ok
test linalg::tests::test_trainer_los ... ok
test tests::bridge_puzzle_rejects_dependent_and_wrong_coords_then_opens_on_correct_basis ... ok
test tests::river_blocks_until_bridge_opens_and_items_can_be_picked_up ... ok
test tests::wind_zone_and_level_switching_work ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Dua uji Bab 4:
- `test_dependent_vectors_do_not_span_plane`: A=(1,2), B=(2,4) → det 0, bukan basis, koordinat `None`; C=(1,1), D=(1,−1) → det −2, merentang ℝ².
- `test_coordinates_in_basis_follow_basis_order`: t=(4,2) terhadap (C, D) = (3, 1), terhadap (D, C) = (1, 3).

> **Bukti 2.1**: screenshot output `cargo test --locked` (nama dua uji `basis::tests::...` + ringkasan).
> **Bukti 2.2**: screenshot `basis.rs` di editor.

### Ekspor ke JavaScript (untuk puzzle jembatan)

`lib.rs` mengekspor fungsi `#[wasm_bindgen]` berikut (terlihat di `public/pkg/game_wasm.d.ts`):

```ts
basis_determinant(ax, ay, bx, by): number
basis_spans_plane(ax, ay, bx, by): boolean
basis_coordinates(ax, ay, bx, by, tx, ty): Float32Array | undefined  // [c1, c2]
```

## Bagian 3 – Build dan server

```powershell
cd game_wasm
wasm-pack build --target web --out-dir ../public/pkg   # [INFO]: :-) Done
cd ../server
cargo test --locked    # 2 uji migrasi milik Arya lulus
cargo run --locked     # Server berjalan di http://localhost:3000
```

Hasil verifikasi otomatis (akun sementara, `game.db` dikembalikan setelahnya):

| Uji | Hasil |
|---|---|
| `GET /` dan `GET /pkg/game_wasm_bg.wasm` | 200 |
| `POST /api/login` akun baru | `pos (32, 112)`, `map_id vector_valley`, `bridge_open false`, `vector_ids []` |
| `POST /api/save` dengan `bridge_open: true`, `vector_ids: [2, 3]` | `OK` |
| Login ulang | `pos (40, 100)`, `bridge_open true`, `vector_ids [2, 3]` (C dan D tersimpan) |

> **Bukti 3.1**: screenshot terminal `cargo run --locked` + halaman `http://localhost:3000`.
> **Bukti 3.2A–3.2C & Tabel 3.1**: puzzle Jembatan Vektor sudah lengkap di `lib.rs` dan `public/index.html`; tinggal dijalankan di browser (`http://localhost:3000`, klik **Ke Lantai 2 (Jembatan)**) untuk mengambil tangkapan layar. Lihat `docs/SISA_PEKERJAAN_SPRINT02.md`.
