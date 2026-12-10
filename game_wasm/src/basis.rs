//! Bab 4 (Jembatan Vektor): kebebasan linear, span, dan koordinat terhadap basis di R^2.
//!
//! Pasangan vektor `a`, `b` dipandang sebagai kolom matriks `B = [a b]`.
//! - `det(B) != 0`  <=>  `a`, `b` bebas linear  <=>  `span{a, b} = R^2`.
//! - Jika `B` basis, koordinat `t` terhadap `B` adalah `c = (c1, c2)` dengan
//!   `c1 * a + c2 * b = t`, diselesaikan dengan aturan Cramer.

use crate::linalg::Vec2;

/// Ambang toleransi floating point untuk menganggap determinan bernilai nol.
pub const DET_EPSILON: f32 = 1e-6;

/// TUGAS 1 (Bab 4): determinan matriks 2x2 `[a b]` (a dan b sebagai kolom).
/// `det [a b] = a.x * b.y - a.y * b.x`
pub fn determinant(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// TUGAS 2 (Bab 4): `true` jika `a` dan `b` bebas linear sehingga merentang R^2.
/// Dua vektor di R^2 merentang bidang tepat ketika `|det [a b]| > 1e-6`.
pub fn spans_plane(a: Vec2, b: Vec2) -> bool {
    determinant(a, b).abs() > DET_EPSILON
}

// ==========================================
// UJI UNIT (Jalankan cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn test_dependent_vectors_do_not_span_plane() {
        // Vektor A = (1, 2) dan B = (2, 4): B = 2A sehingga det [A B] = 0.
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(2.0, 4.0);
        assert!(close(determinant(a, b), 0.0));
        assert!(!spans_plane(a, b));

        // Pasangan C = (1, 1), D = (1, -1) bebas linear: det [C D] = -2.
        let c = Vec2::new(1.0, 1.0);
        let d = Vec2::new(1.0, -1.0);
        assert!(close(determinant(c, d), -2.0));
        assert!(spans_plane(c, d));
    }
}
