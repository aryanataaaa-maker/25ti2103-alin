# Escape Nusakambangan - Vector Valley (Sprint 1-3)

Game RPG horor-adventure bergaya Game Boy Advance ($240 \times 160$ piksel) yang berjalan di peramban dengan **Rust + WebAssembly (WASM)** dan menggunakan **Axum + SQLite** di sisi server. Tema: seorang tahanan yang kabur dari Nusakambangan sambil diincar kawanan **Kawuk**, predator bipedal bermata merah.

Proyek ini adalah satu game bersambung dengan tiga lantai, masing-masing dibangun di atas jobsheet praktikum Aljabar Linear (*Elementary Linear Algebra* - Howard Anton):

- **Lantai 1 · Vector Valley (Bab 3):** fisika vektor, lantai licin, Wind Zone, dan deteksi Trainer dengan hasil kali titik.
- **Lantai 2 · Jembatan Vektor (Bab 4):** determinan, span, koordinat dalam basis, dan puzzle jembatan.
- **Lantai 3 · Pelataran Menara (Bab 5):** rantai Markov, duel turn-based, cuaca, tangkapan, dan riwayat giliran di SQLite.

Bagian 1-8 di bawah adalah materi starter Bab 3 yang dipertahankan sebagai arsip; rincian Sprint 2 dan 3 ada di Bagian 9 dan 10.

| Atribut | Keterangan |
| :--- | :--- |
| **Mata Kuliah** | Aljabar Linear (Praktikum) / *Linear Algebra (Practicum)* |
| **Kode / SKS / Sifat** | `25TI2103` • 1 SKS • Wajib • Semester III (Kelompok: Multimedia) |
| **Bentuk & Metode** | Tutorial, Praktik • *Problem-Based Learning, Project-Based Learning* |
| **Media** | Luring atau daring (pengembangan lokal dengan Cargo dan `rust-analyzer`) |
| **Program Studi / Jurusan** | Sarjana Terapan (D4) Teknik Informatika - Teknik Komputer & Informatika |
| **Penyusun** | Muhammad Rizqi Sholahuddin |
| **Repositori Starter (GitHub)** | **[`kyeiki/25ti2103-alin`](https://github.com/kyeiki/25ti2103-alin.git)** (branch `main`) |
| **Pengumpulan & Penilaian** | **Microsoft Teams (Assignments - LMS Kampus)** |

---

## 1. Prasyarat dan Perangkat Lunak yang Diperlukan

Pasang perangkat lunak berikut sebelum mulai. Petunjuk untuk Windows, macOS, dan Linux tersedia di [panduan instalasi](docs/PANDUAN_INSTALASI.md).

### Perangkat Lunak Wajib
1. **C/C++ Build Tools** *(untuk menautkan program Rust dan mengompilasi SQLite dengan fitur `bundled`)*:
   - **Windows:** [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (centang beban kerja **"Desktop development with C++"**).
   - **macOS:** Xcode Command Line Tools (`xcode-select --install`).
   - **Linux (Ubuntu/Debian):** `sudo apt update && sudo apt install -y build-essential pkg-config curl`.
2. **Rust & Cargo:** Unduh melalui [rustup.rs](https://rustup.rs/) (`rustup-init.exe` di Windows, atau skrip `curl` di macOS/Linux).
3. **Target WebAssembly (`wasm32-unknown-unknown`):**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
4. **`wasm-pack`:** Unduh installer (`wasm-pack-init.exe` untuk Windows atau skrip `init.sh` untuk macOS dan Linux) dari [wasm-bindgen.github.io/wasm-pack/installer/](https://wasm-bindgen.github.io/wasm-pack/installer/), atau pasang melalui Cargo dengan perintah berikut.
   ```bash
   cargo install wasm-pack
   ```
5. **Git:** Unduh di [git-scm.com/downloads](https://git-scm.com/downloads) untuk `git clone https://github.com/kyeiki/25ti2103-alin.git` (pengumpulan tugas & penilaian dilakukan melalui **Microsoft Teams**, bukan GitHub Classroom).
6. **Peramban modern** (Chrome, Edge, Firefox, atau Safari) dan **koneksi internet saat kompilasi pertama** agar crate Rust dan `wasm-opt` dapat diunduh secara otomatis.

### Disarankan / Opsional
- **Visual Studio Code** ([code.visualstudio.com](https://code.visualstudio.com/)) + ekstensi **`rust-analyzer`** (untuk pelengkapan otomatis dan pemeriksaan kesalahan pada kode Rust).
- **DB Browser for SQLite** ([sqlitebrowser.org/dl](https://sqlitebrowser.org/dl/)) atau ekstensi **SQLite Viewer** di VS Code untuk memeriksa isi berkas `server/game.db`.
- SQLite dikompilasi bersama server melalui fitur `bundled` di `server/Cargo.toml`. Node.js tidak diperlukan.

---

## 2. Struktur Proyek

```text
25ti2103-alin/
├── migrations/
│   └── 01_init.sql           # Skema SQLite awal (buat 02_xxx.sql untuk pembaruan)
├── game_wasm/
│   ├── Cargo.toml
│   └── src/
│       ├── linalg.rs         # [AREA KERJA UTAMA] Implementasi dan uji unit Bab 3
│       └── lib.rs            # Engine GBA 240x160 (boleh dimodifikasi untuk tantangan)
├── server/
│   ├── Cargo.toml
│   └── src/
│       └── main.rs           # Backend Axum + koneksi SQLite (game.db)
├── public/
│   └── index.html            # Tampilan GBA responsif (Laptop & HP)
└── docs/
    ├── PANDUAN_INSTALASI.md           # Panduan instalasi (Windows, macOS, Linux)
    └── JOBSHEET_BAB3_VECTOR_VALLEY.docx  # Lembar kerja mahasiswa (kode, tangkapan layar, dan analisis)
```

---

## 3. Alur Kerja & Cara Menjalankan

### Langkah 0: Klon Starter Kit dari GitHub

```bash
git clone https://github.com/kyeiki/25ti2103-alin.git
cd 25ti2103-alin
```

### Langkah 1: Jalankan Uji Unit (`cargo test`)

Seluruh fungsi vektor Bab 3 sudah diimplementasikan. Jalankan perintah berikut dari folder `game_wasm` untuk memastikan semua uji unit (Bab 3, 4, dan 5) lulus.

```bash
cd game_wasm
cargo test
```

### Langkah 2: Kompilasi ke WebAssembly

Kompilasi kode Rust ke folder `public/pkg`:

```bash
wasm-pack build --target web --out-dir ../public/pkg
```

*(Ulangi perintah ini setiap kali kamu mengubah kode di dalam folder `game_wasm/`).*

### Langkah 3: Jalankan Server dengan SQLite

```bash
cd ../server
cargo run
```

Buka **`http://localhost:43104`** di peramban laptop (port dapat diubah lewat `VECTOR_VALLEY_PORT`). Untuk mencoba tombol arah virtual di ponsel, akses alamat IP lokal laptop dari jaringan Wi-Fi yang sama.

Isi nama pengguna dan kata sandi akun uji - lihat Bagian 9 untuk akun Sprint 2 dan Bagian 10 untuk akun Sprint 3. Kedua kolom wajib diisi. SQLite menyimpan hash kata sandi yang dihasilkan dengan Argon2id. Klik **Simpan ke SQLite**, nyalakan ulang server, lalu login kembali dengan kredensial yang sama untuk memulai sesi baru dan memuat posisi terakhir.

---

## 4. Daftar Tugas Wajib (Sprint 1 - Bab 3)

### Bagian A: Implementasi Vektor (`game_wasm/src/linalg.rs`)

Lengkapi enam fungsi berikut sesuai materi Bab 3 buku Howard Anton:

1. `Vec2::dot` - Menghitung hasil kali titik (*dot product*) $\mathbf{u} \cdot \mathbf{v}$.
2. `Vec2::norm` - Menghitung norma Euclidean $\|\mathbf{v}\|$.
3. `Vec2::normalize` - Menghasilkan vektor satuan $\frac{\mathbf{v}}{\|\mathbf{v}\|}$ (kembalikan `(0, 0)` jika norma vektor $< 10^{-6}$).
4. `Vec2::project_onto` - Menghitung proyeksi ortogonal $\text{proj}_{\mathbf{a}}\mathbf{u} = \frac{\mathbf{u} \cdot \mathbf{a}}{\|\mathbf{a}\|^2}\mathbf{a}$.
5. `Vec2::slide_along_wall` - Menghitung vektor kecepatan sejajar dinding dengan mengurangi komponen yang sejajar dengan vektor normal dinding ($\mathbf{v} - \text{proj}_{\mathbf{n}}\mathbf{v}$).
6. `trainer_can_see` - Menentukan apakah pemain berada dalam jangkauan dan sudut pandang Trainer. Gunakan norma vektor untuk jarak dan hasil kali titik untuk memperoleh $\cos\theta$.

Di lantai es (tile 2), pemain mempertahankan kecepatan saat tombol arah dilepas. Saat tombol arah ditekan, kecepatan diinterpolasi menuju nilai target.

### Bagian B: Pembaruan Skema SQLite (`migrations/` & `server/`)

1. Buat berkas migrasi baru `migrations/02_add_stats.sql` untuk menambahkan minimal **1 kolom baru** di tabel `player_saves` (contoh: `spotted_count INTEGER DEFAULT 0` untuk mencatat berapa kali pemain terdeteksi oleh Trainer, atau `distance_walked REAL DEFAULT 0.0`).
2. Perbarui `server/src/main.rs` dan `public/index.html` agar nilai kolom baru ikut disimpan saat tombol **Simpan ke SQLite** ditekan dan dimuat kembali saat pengguna login kembali.

---

## 5. Tantangan Modifikasi Vektor (Pilih Minimal 1)

Modifikasi `game_wasm/src/lib.rs` (dan/atau `public/index.html`) dengan menambahkan minimal **satu** fitur gameplay baru berbasis konsep vektor:

* **Opsi 1 - Wind Zone / Arus Sungai:** Tambahkan *tile* baru (`3`) pada `MAP` yang memberikan vektor gaya dorong konstan $\mathbf{w} = (w_x, w_y)$ ke kecepatan pemain setiap frame.
* **Opsi 2 - NPC Trainer Patroli:** Buat NPC Trainer bergerak bolak-balik antara dua posisi $\mathbf{p}_1$ dan $\mathbf{p}_2$, lalu perbarui `trainer_dir` secara dinamis mengikuti vektor satuan arah geraknya.
* **Opsi 3 - Custom Map & Obstacle:** Rancang ulang `MAP` menjadi puzzle lantai es (momentum dan interpolasi kecepatan) yang memuat rintangan dinding (proyeksi ortogonal) dan minimal dua NPC Trainer yang memiliki sudut pandang berbeda.
* **Opsi 4 - Visualisasi Vektor / Sprite AI (Bonus):** Ganti kotak warna dengan *spritesheet* 16×16 yang dibuat dengan AI, atau gambar garis vektor arah hadap Trainer langsung di *framebuffer*.

---

## 6. Rubrik Penilaian (Microsoft Teams)

Penilaian dilakukan melalui **Microsoft Teams (Assignments)** berdasarkan 4 komponen berikut:

| Kriteria | Bobot | Indikator Penilaian |
| --- | --- | --- |
| **Kebenaran Matematika (`linalg.rs`)** | **40%** | Seluruh uji unit lulus saat `cargo test` dijalankan dengan kode pengujian asli. Rumus sesuai dengan Bab 3 buku Howard Anton. |
| **Fungsionalitas Game (WASM)** | **20%** | Game berhasil dikompilasi ke WASM, karakter bergerak mulus dan meluncur di lantai es, serta tanda `!` muncul saat Trainer mendeteksi pemain. |
| **Pembaruan dan Persistensi SQLite** | **20%** | Berkas migrasi baru valid. Hash kata sandi dan nilai kolom baru tersimpan di `game.db`. Progres dapat dimuat setelah server dinyalakan ulang dan pengguna login kembali. |
| **Modifikasi Kreatif Berbasis Vektor** | **20%** | Minimal satu modifikasi berfungsi dan konsep vektornya dijelaskan di `README.md` serta lembar kerja mahasiswa. |

---

## 7. Ketentuan Pengumpulan (Microsoft Teams)

Pengumpulan dan penilaian tugas dilakukan melalui **Microsoft Teams (tab Assignments)** *(tidak menggunakan GitHub Classroom ataupun Pull Request ke repositori kelas)*.

Unggah hasil pekerjaanmu pada penugasan di **Microsoft Teams** dengan menyertakan:

1. **Arsip proyek kode sumber** (`.zip` berisi `game_wasm/`, `server/`, `public/`, `migrations/`, dan `README.md`). **Kecualikan folder `game_wasm/target/` dan `server/target/`** agar arsip lebih kecil. *(Opsional: kamu boleh mencantumkan tautan repositori GitHub pribadimu di catatan pengumpulan MS Teams atau Jobsheet jika menyimpan arsip kode di GitHub.)*
2. **Berkas `server/game.db`** hasil pengujianmu sendiri di dalam paket pengumpulan (berisi minimal satu akun dengan nama atau NIM-mu, serta kolom baru hasil migrasi SQLite). *(Catatan: apabila kamu juga meng-commit ke Git pribadi, file `.db` ada di `.gitignore`, sehingga perlu ditambahkan eksplisit dengan `git add -f server/game.db`.)*
3. **Penjelasan singkat (3-5 kalimat)** di bagian bawah `README.md` (dan pada Isian 5.1 di Jobsheet) mengenai **modifikasi vektor** yang kamu buat.
4. **Berkas [`docs/JOBSHEET_BAB3_VECTOR_VALLEY.docx`](docs/JOBSHEET_BAB3_VECTOR_VALLEY.docx)** yang telah diisi lengkap (potongan kode, tangkapan layar yang menunjukkan terminal, peramban, dan isi `game.db`, serta jawaban analisis).

---

## 8. Penjelasan Modifikasi Vektor (Bagian 5 - Fatur Hanafi)

Modifikasi pada `game_wasm/src/lib.rs` mengimplementasikan **dua opsi**: **Opsi 1 (Wind Zone / Arus Sungai)** melalui *tile* baru bernilai `3` pada `MAP` dan **Opsi 4 (Visualisasi Vektor)** dengan menampilkan arah hadap Trainer serta arah kecepatan pemain langsung di *framebuffer*. Opsi 1 memakai penjumlahan vektor gaya $\mathbf{v} = \mathbf{u} + \mathbf{w}$ dengan $\mathbf{u} = 1.5 \cdot \text{normalize}(\text{input})$ dan dorongan tetap $\mathbf{w} = (0.3, 0.0)$ setiap *frame* melalui `Vec2::normalize`, `Vec2::scale`, dan `Vec2::add`. Opsi 4 memakai normalisasi dan skala vektor: `trainer_dir` dinormalisasi lalu diskalakan 20 piksel, sedangkan `player_vel` diskalakan 12 piksel untuk digambar sebagai deretan titik. Pengujian di peramban setelah `wasm-pack build` menunjukkan karakter terdorong ke kanan di *tile* Wind Zone (koordinat terekam `(141.1, 130.0)`) dan visualisasi vektor terlihat jelas pada **Screenshot 5.1**.

---

## 9. Integrasi Sprint 02 (Bab 4 - Jembatan Vektor)

Branch `sprint02-integrasi` menambahkan Lantai 2 (`vector_bridge`, ukuran $24 \times 16$ *tile*) beserta mekanik kebebasan linear, *span*, dan koordinat basis di $\mathbb{R}^2$:

- **`game_wasm/src/basis.rs`**: implementasi `determinant`, `spans_plane` (`|det| > 1e-6`), dan `coordinates_in_basis` (aturan Cramer) beserta uji unitnya.
- **`game_wasm/src/lib.rs` & `public/index.html`**: perpindahan lantai lewat tangga ungu atau tombol **Ke Lantai 2 (Jembatan)**, pemungutan 4 item vektor (`A=(1,2)`, `B=(2,4)`, `C=(1,1)`, `D=(1,-1)`), panel uji basis & koefisien menuju bendera target `(4, 2)` di tepi timur, serta visualisasi garis *span* 1D dan titik kombinasi linear langsung di *framebuffer*.
- **`migrations/02b_player_vectors.sql` & `server/src/main.rs`**: tabel `schema_migrations`, tabel `player_vectors` dengan kunci `UNIQUE (user_id, item_id)`, serta kolom `bridge_open` pada `player_saves` yang tersinkronisasi saat login dan klik **Simpan ke SQLite**.

---

## 10. Integrasi Sprint 03 (Bab 5 - Rantai Markov di Pelataran Menara)

Branch `sprint03-integrasi` menambahkan Lantai 3 (**Pelataran Menara**, `tower_courtyard`, $15 \times 10$ *tile*) yang menerapkan **Rantai Markov** (Howard Anton & Chris Rorres, *Elementary Linear Algebra*, edisi ke-11, §5.5):

### Komponen Utama
- **`game_wasm/src/markov.rs`**: implementasi `advance()` (perkalian matriks transisi stokastik kolom dengan vektor distribusi), `stationary()` (distribusi stasioner 2-keadaan, termasuk kasus penyerap, lambat, identitas, dan periodik), serta `sample()` (pengambilan aksi acak deterministik memakai *seed* LCG) beserta 4 uji unit bawaan.
- **`game_wasm/src/slimes.rs` & `game_wasm/src/world.rs`**: katalog bersama untuk 2 slime awal (**Slime Tunas** dan **Slime Bara**), 2 slime liar (**Slime Embun** dan **Slime Angin**), 3 keadaan cuaca (`Cerah`, `Berawan`, `Hujan`), serta metadata level `tower_courtyard`.
- **`game_wasm/src/lib.rs` & `public/index.html`**: peta Pelataran Menara dengan **Papan JTK POLBAN** (tekan `E`), **Trainer Menara** (duel Rantai Markov), **Slime Liar** (penangkapan sah jika masih hidup dan $\text{HP} \le 50\%$ HP maksimum), pembaruan cuaca 3-keadaan berbasis Rantai Markov, pemilih **Slime aktif**, serta panel **Riwayat Giliran**.
- **`migrations/03_weather_and_battle.sql` & `server/src/main.rs`**:
  - Kolom `player_saves.current_weather`, tabel `player_catches`, dan tabel `battle_logs` dengan kunci unik `UNIQUE (user_id, battle_id, turn_no)`.
  - Endpoint `/api/weather`, `/api/catch`, `/api/battle/turn` (`ON CONFLICT (user_id, battle_id, turn_no) DO NOTHING`), serta sinkronisasi penuh saat `/api/login` dan `/api/save`.
  - Port default server: **`43104`** (dapat diubah melalui variabel lingkungan `VECTOR_VALLEY_PORT`).

### Cara Membangun dan Menjalankan Sprint 03
```powershell
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo test --locked
cargo run --locked
```
Buka **`http://localhost:43104`** di peramban. Contoh akun uji khusus praktikum:
- Nama pengguna: `uji-sprint03`
- Kata sandi contoh: `Markov-Uji-2026!` *(jangan tampilkan kata sandi pada tangkapan layar pengumpulan)*.

### Penjelasan Singkat Matriks Transisi Rantai Markov
Dalam duel Trainer Menara dengan urutan keadaan `(Serang, Bertahan)`, matriks transisi yang digunakan adalah:

$$
P = \begin{bmatrix} 0{,}8 & 0{,}3 \\ 0{,}2 & 0{,}7 \end{bmatrix}
$$

- **Arti baris dan kolom:** entri $p_{ij}$ pada baris $i$ (keadaan **tujuan**) dan kolom $j$ (keadaan **asal**) menyatakan peluang berpindah dari keadaan $j$ ke keadaan $i$ pada satu langkah (di kode Rust: `transition[destination][source]`). Karena setiap kolom merangkum seluruh kemungkinan tujuan dari satu keadaan asal, **jumlah setiap kolom selalu sama dengan 1** ($0{,}8+0{,}2=1$ dan $0{,}3+0{,}7=1$), sehingga $P$ adalah **matriks stokastik kolom**.
- **Evolusi langkah:** dari distribusi awal $\mathbf{x}(0) = [1,\ 0]^T$, satu giliran menghasilkan $\mathbf{x}(1) = P\mathbf{x}(0) = [0{,}8,\ 0{,}2]^T$ (Serang 80%, Bertahan 20%), dan giliran kedua menghasilkan $\mathbf{x}(2) = P\mathbf{x}(1) = [0{,}7,\ 0{,}3]^T$.
- **Hubungan distribusi stasioner dengan vektor eigen:** distribusi stasioner $\boldsymbol{\pi} = [0{,}6,\ 0{,}4]^T$ memenuhi persamaan titik tetap $P\boldsymbol{\pi} = \boldsymbol{\pi} = 1\cdot\boldsymbol{\pi}$ dengan $\pi_1 + \pi_2 = 1$. Dengan demikian, $\boldsymbol{\pi}$ merupakan **vektor eigen** dari matriks transisi $P$ yang berpadanan dengan **nilai eigen $\lambda = 1$** dan telah dinormalisasi agar jumlah komponennya bernilai 1.

---

## 11. Pengembangan *Escape Nusakambangan* (Branch `fatur`)

Branch `fatur` mengembangkan tema horor *survival* **Escape Nusakambangan** di atas kerangka Vector Valley sambil **mempertahankan seluruh modul wajib Jobsheet Bab 3–5** (`linalg.rs`, `basis.rs`, `markov.rs`, `slimes.rs`, `world.rs`, seluruh uji unit, skema migrasi SQLite `01`–`03`, serta port default `43104`):

- **Alur Pelarian Modular 6 Area (Mulai dari Prolog Penjara 3 Sub-Zona — Referensi `map-penjara.jpeg`):**
  - **Area 0A (`prison_block`, 30×22 tile):** Blok Sel bertingkat (Sel 01 protagonis, Pak Darma di Sel 02, Napi Saksi di Sel 03), Barak Sipir, Dapur/Kantin bertungku api hangat, serta Kantor Kepala Sipir (berisi **Kartu Akses** & **Berkas Bukti Ketidakbersalahan** untuk *True Ending*). Tersedia 2 jalur keluar menuju Area 0B: **Gerbang Utama** (butuh Kartu Akses) atau **Jalur Servis Dapur** (*stealth* alternatif).
  - **Area 0B (`prison_hall`, 30×22 tile):** **Aula Tengah Oktagonal** (4 pilar batu, 3 kisi-kisi besi lantai, 6 anglo api Aseprite berkedip dengan *dynamic point lights*), **Saluran Air Selatan** (air beranimasi & jembatan kayu melengkung), serta **Aula Sumur 4 Pilar Timur Laut** berisi *lore* dan **Tuas Generator** untuk meredupkan senter sipir (`76 px → 48 px`).
  - **Area 0C (`prison_caves`, 30×22 tile):** **Labirin Gua Bawah Tanah** berdinding batu organik berjeruji besi, bekas cakaran & catatan korban, dijaga **1 ekor Kawuk Pengintai** (*real-time chase* + *line-of-sight* dinding gua), diakhiri **Tangga Spiral Batu** menuju Area 1.
  - Dilanjutkan ke **Area 1 (`vector_valley` — Bab 3)**, **Area 2 (`vector_bridge` — Bab 4)**, dan **Area 3 (`tower_courtyard` — Bab 5)** untuk naik Perahu Pelarian (*True Ending* jika Berkas Bukti terbawa). Pemilih dropdown 6 area di HUD atas tetap tersedia untuk lompat langsung saat pengujian praktikum Bab 3–5.
- **Tampilan Full Selayar, Minimap Fog-of-War & Reset Progres:**
  - Kanvas memenuhi **100% layar (`100vw × 100dvh`)** tanpa bingkai kotak melalui *framebuffer* piksel adaptif (`resize_viewport`) + tombol **⛶ Fullscreen**, HUD mengambang transparan, dan panel samping buka/tutup (`Tab`).
  - **Minimap *Fog of War* (`M`):** menampilkan area yang sudah dijelajahi beserta penanda pemain, pintu/tangga, item, dan ancaman.
  - **Tombol Reset Progres (`POST /api/reset`):** mereset progres akun aktif di SQLite (`player_saves`, `player_vectors`, `battle_logs`, dan mengembalikan `player_catches` ke 2 slime starter) serta memori WASM kembali ke awal Sel 01 dengan dialog konfirmasi, tanpa mengubah migrasi wajib Bab 3–5.
- **Mekanik Kawuk Real-Time & Survival HP (Area 1 & Area 2):**
  - Kawanan Kawuk berpatroli dan mendeteksi pemain memakai kerucut pandang hasil kali titik (`trainer_can_see`, Bab 3.2), lalu mengejar pemain menggunakan vektor arah ternormalisasi (`Vec2::normalize`) dan memberikan *damage* saat jarak kontak `< 18 px` hingga **Survival HP** (`100`) mencapai `0` (**Game Over** dengan tombol *Bangkit di Area Ini*).
  - **Area 3 (`tower_courtyard`)** dijaga sebagai **Zona Tenang** tanpa serangan Kawuk agar pengujian Bab 5 (Papan JTK POLBAN, duel Rantai Markov dengan Trainer Menara, penangkapan Slime liar, dan transisi cuaca) berjalan mulus.
- **Medan Rawa Berlumpur & Perahu Pelarian:**
  - *Tile* rawa berlumpur (`tile 10`) di Area 2 memperlambat kecepatan gerak tahanan saat melintas.
  - Perairan pesisir dan **Perahu Pelarian** di sisi timur Area 3 dapat diinteraksikan dengan tombol `E` untuk memicu akhir cerita **Berhasil Melarikan Diri dari Pulau Nusakambangan** tanpa menutup akses pengujian Bab 5.
- **Atmosfer Horor, Cuaca Ekstrem, Aset Aseprite & Web Audio API:**
  - Pencahayaan *vignette* dinamis mengikuti posisi pemain, menyempit saat **Berawan (Kabut Tebal)**, dan disertai kilatan petir berkala saat **Hujan**.
  - Aset piksel baru dibuat melalui Aseprite (`assets/aseprite/perahu.aseprite`, `penjaga.aseprite`, `slime_embun.aseprite`, `slime_angin.aseprite`) melengkapi sprite `tahanan.aseprite` dan `kawuk.aseprite`, lalu dikonversi ke `.rgba` melalui `tools/png_to_rgba.py`.
  - Latar suara horor prosedural berbasis **Web Audio API** (dengungan gelap, hujan/angin adaptif cuaca, detak jantung yang makin cepat saat Kawuk mendekat, geraman, petir, langkah lumpur, serta tombol *mute/unmute* di *topbar*).



