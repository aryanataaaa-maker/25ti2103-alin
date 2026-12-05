-- Tugas Wajib B: statistik deteksi Trainer pada tabel player_saves.
-- Dijalankan secara idempoten oleh server/src/main.rs (migrate_stats):
-- kolom hanya ditambahkan jika belum ada (cek pragma_table_info).
ALTER TABLE player_saves ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;
