pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    if scalars.iter().any(|scalar| !scalar.is_finite()) {
        return false;
    }
    if !in_set([0.0, 0.0, 0.0]) {
        return false;
    }
    let members: Vec<Vec3> = samples.iter().copied().filter(|&v| in_set(v)).collect();
    for &u in &members {
        for &v in &members {
            if !in_set([u[0] + v[0], u[1] + v[1], u[2] + v[2]]) {
                return false;
            }
        }
        for &scalar in scalars {
            if !in_set([scalar * u[0], scalar * u[1], scalar * u[2]]) {
                return false;
            }
        }
    }
    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    let inputs = [v1, v2, v3];
    if inputs.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let norm = |v: Vec3| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

    let mut basis = [[0.0; 3]; 3];
    for (index, vector) in inputs.into_iter().enumerate() {
        let mut residual = vector;
        for previous in &basis[..index] {
            let projection = dot(residual, *previous);
            for axis in 0..3 {
                residual[axis] -= projection * previous[axis];
            }
        }
        let length = norm(residual);
        if length <= EPS {
            return None;
        }
        for axis in 0..3 {
            basis[index][axis] = residual[axis] / length;
        }
    }
    Some(basis)
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

fn mat2_multiply(a: Mat2, b: Mat2) -> Mat2 {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    mat2_multiply(mat2_multiply(a, m), b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    if a.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let trace = a[0][0] + a[1][1];
    let determinant = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let discriminant = trace * trace - 4.0 * determinant;
    if discriminant < -EPS {
        return None;
    }
    if discriminant <= EPS {
        let root = trace / 2.0;
        return Some((root, root));
    }
    let spread = discriminant.sqrt() / 2.0;
    let center = trace / 2.0;
    Some((center - spread, center + spread))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    if !lambda.is_finite() || a.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let m = [
        [a[0][0] - lambda, a[0][1]],
        [a[1][0], a[1][1] - lambda],
    ];
    let determinant = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    let scale = m
        .iter()
        .flatten()
        .fold(0.0_f64, |largest, x| largest.max(x.abs()));
    if scale == 0.0 {
        return Some([1.0, 0.0]);
    }
    if determinant.abs() > EPS * scale * scale {
        return None;
    }
    let row0 = (m[0][0] * m[0][0] + m[0][1] * m[0][1]).sqrt();
    let row1 = (m[1][0] * m[1][0] + m[1][1] * m[1][1]).sqrt();
    let vector = if row0 >= row1 {
        [m[0][1], -m[0][0]]
    } else {
        [m[1][1], -m[1][0]]
    };
    if vector[0].abs() + vector[1].abs() <= EPS {
        return None;
    }
    Some(vector)
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    if !tol.is_finite() || tol < 0.0 || !lambda.is_finite() {
        return false;
    }
    if v.iter().any(|x| !x.is_finite()) || a.iter().flatten().any(|x| !x.is_finite()) {
        return false;
    }
    let norm = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if !(norm > EPS) {
        return false;
    }
    // Skalakan dulu agar komponen raksasa tidak meluap menjadi tak hingga.
    let scale = v[0].abs().max(v[1].abs());
    let unit = [v[0] / scale, v[1] / scale];
    let unit_norm = (unit[0] * unit[0] + unit[1] * unit[1]).sqrt();
    let transformed = [
        a[0][0] * unit[0] + a[0][1] * unit[1],
        a[1][0] * unit[0] + a[1][1] * unit[1],
    ];
    let residual = ((transformed[0] - lambda * unit[0]).powi(2)
        + (transformed[1] - lambda * unit[1]).powi(2))
    .sqrt();
    residual <= tol * unit_norm
}

#[cfg(test)]
mod tests;
