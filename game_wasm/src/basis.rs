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

/// TUGAS 3 (Bab 4): koordinat `target` terhadap basis terurut `B = (a, b)`.
///
/// Mengembalikan `None` jika `a`, `b` tidak merentang R^2 (bukan basis).
/// Selain itu memakai aturan Cramer:
/// `c1 = det [t b] / det [a b]`, `c2 = det [a t] / det [a b]`,
/// sehingga `c1 * a + c2 * b = target`.
pub fn coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2> {
    if !spans_plane(a, b) {
        return None;
    }
    let det = determinant(a, b);
    let c1 = determinant(target, b) / det;
    let c2 = determinant(a, target) / det;
    Some(Vec2::new(c1, c2))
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
        assert_eq!(coordinates_in_basis(a, b, Vec2::new(4.0, 2.0)), None);

        // Pasangan C = (1, 1), D = (1, -1) bebas linear: det [C D] = -2.
        let c = Vec2::new(1.0, 1.0);
        let d = Vec2::new(1.0, -1.0);
        assert!(close(determinant(c, d), -2.0));
        assert!(spans_plane(c, d));
    }

    #[test]
    fn test_coordinates_in_basis_follow_basis_order() {
        let c = Vec2::new(1.0, 1.0);
        let d = Vec2::new(1.0, -1.0);
        let target = Vec2::new(4.0, 2.0);

        // Basis terurut (C, D): 3C + 1D = (4, 2).
        let coords = coordinates_in_basis(c, d, target).expect("C, D adalah basis");
        assert!(close(coords.x, 3.0) && close(coords.y, 1.0));
        let rebuilt = c.scale(coords.x).add(d.scale(coords.y));
        assert!(close(rebuilt.x, target.x) && close(rebuilt.y, target.y));

        // Urutan basis ditukar (D, C): koordinat ikut tertukar menjadi (1, 3).
        let swapped = coordinates_in_basis(d, c, target).expect("D, C adalah basis");
        assert!(close(swapped.x, 1.0) && close(swapped.y, 3.0));
    }
}
