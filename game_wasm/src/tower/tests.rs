use super::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-5
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn assert_orthonormal(basis: [Vec3; 3]) {
    for (i, &u) in basis.iter().enumerate() {
        assert!(close(dot(u, u), 1.0), "{u:?}");
        for &v in &basis[i + 1..] {
            assert!(close(dot(u, v), 0.0), "{u:?}, {v:?}");
        }
    }
}

#[test]
fn subspace_checks_member_samples_in_a_plane() {
    let in_set = |[x, y, z]: Vec3| close(2.0 * x - y + z, 0.0);
    let samples = [[2.0, 5.0, 1.0], [-1.0, 0.0, 2.0], [3.0, 0.0, 0.0]];
    assert!(is_subspace_under_samples(
        in_set,
        &samples,
        &[-3.0, 0.25, 0.0]
    ));
}

#[test]
fn subspace_requires_the_zero_vector() {
    let ray_without_origin = |[x, y, z]: Vec3| x > 0.0 && close(y, -x) && close(z, 0.0);
    let samples = [[2.0, -2.0, 0.0]];
    assert!(!is_subspace_under_samples(
        ray_without_origin,
        &samples,
        &[2.0]
    ));
}

#[test]
fn subspace_checks_cross_sums_between_different_members() {
    let two_planes = |[x, _, z]: Vec3| close(x, 0.0) || close(z, 0.0);
    let samples = [[3.0, 1.0, 0.0], [0.0, 2.0, 1.0]];
    assert!(!is_subspace_under_samples(
        two_planes,
        &samples,
        &[-2.0, 0.0]
    ));
}

#[test]
fn subspace_checks_closure_under_each_scalar() {
    let nonnegative_half_space = |[_, y, _]: Vec3| y >= 0.0;
    let samples = [[1.0, 2.0, 3.0]];
    assert!(is_subspace_under_samples(
        nonnegative_half_space,
        &samples,
        &[0.0, 2.0]
    ));
    assert!(!is_subspace_under_samples(
        nonnegative_half_space,
        &samples,
        &[0.0, 2.0, -0.5]
    ));
}

#[test]
fn subspace_rejects_nonfinite_scalars() {
    for scalar in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!is_subspace_under_samples(|_| true, &[], &[scalar]));
    }
}

#[test]
fn gram_schmidt_builds_an_orthonormal_basis_with_clean_numbers() {
    let basis = gram_schmidt_3d([0.0, 0.0, -3.0], [4.0, 0.0, 2.0], [1.0, 5.0, 2.0]).unwrap();
    assert_orthonormal(basis);
    for (v, axis) in basis.into_iter().zip([2, 0, 1]) {
        assert!(close(v[axis].abs(), 1.0), "{v:?}");
    }
}

#[test]
fn gram_schmidt_preserves_the_span_and_the_order() {
    let (v1, v2, v3) = ([1.0, 2.0, 1.0], [3.0, 1.0, 0.0], [2.0, 1.0, -4.0]);
    let [e1, e2, e3] = gram_schmidt_3d(v1, v2, v3).unwrap();
    assert_orthonormal([e1, e2, e3]);
    // e1 sejajar v1, sedangkan e1 dan e2 menjangkau bidang yang dibentuk v1 dan v2.
    assert!(cross(v1, e1).iter().all(|&x| close(x, 0.0)));
    let normal = cross(v1, v2);
    assert!(close(dot(normal, e1), 0.0));
    assert!(close(dot(normal, e2), 0.0));
}

#[test]
fn gram_schmidt_rejects_dependent_and_nonfinite_inputs() {
    let x = [1.0, 0.0, 0.0];
    let y = [0.0, 1.0, 0.0];
    let z = [0.0, 0.0, 1.0];
    assert!(gram_schmidt_3d([0.0; 3], y, z).is_none());
    assert!(gram_schmidt_3d([1.0, 2.0, 0.0], [-2.0, -4.0, 0.0], z).is_none());
    assert!(gram_schmidt_3d(x, y, [-2.0, 1.0, 0.0]).is_none());
    assert!(gram_schmidt_3d(x, y, [-2.0, 1.0, EPS]).is_none());
    assert!(gram_schmidt_3d(x, y, [-2.0, 1.0, 2.0 * EPS]).is_some());
    assert!(gram_schmidt_3d([f64::NAN, 0.0, 0.0], y, z).is_none());
    assert!(gram_schmidt_3d(x, y, [0.0, 0.0, f64::INFINITY]).is_none());
}

#[test]
fn linear_transform_uses_columns_and_respects_addition() {
    let (c0, c1) = ([3.0, -2.0], [4.0, 1.0]);
    let (u, v) = ([-1.0, 2.0], [2.0, 3.0]);
    let au = apply_linear_transform(c0, c1, u);
    let av = apply_linear_transform(c0, c1, v);
    assert!(close(au[0], 5.0) && close(au[1], 4.0), "{au:?}");
    let sum = apply_linear_transform(c0, c1, [u[0] + v[0], u[1] + v[1]]);
    assert!(close(sum[0], au[0] + av[0]) && close(sum[1], au[1] + av[1]));
}

#[test]
fn matrix_operator_multiplies_on_both_sides_in_order() {
    let a = [[2.0, 0.0], [-1.0, 1.0]];
    let m = [[1.0, -3.0], [4.0, 2.0]];
    let b = [[1.0, 2.0], [0.0, -1.0]];
    let out = apply_matrix_operator(a, m, b);
    let expected = [[2.0, 10.0], [3.0, 1.0]];
    for (got, want) in out
        .into_iter()
        .flatten()
        .zip(expected.into_iter().flatten())
    {
        assert!(close(got, want), "{out:?}");
    }
}

#[test]
fn eigenvalues_are_sorted_ascending() {
    let a = [[0.0, 2.0], [3.0, 1.0]];
    let (small, large) = eigenvalues_2x2(a).unwrap();
    assert!(close(small, -2.0) && close(large, 3.0));
    let (small, large) = eigenvalues_2x2([[-3.0, 2.0], [0.0, 0.0]]).unwrap();
    assert!(close(small, -3.0) && close(large, 0.0));
}

#[test]
fn eigenvalues_handle_repeated_complex_and_nonfinite_cases() {
    let (small, large) = eigenvalues_2x2([[-4.0, 0.0], [3.0, -4.0]]).unwrap();
    assert!(close(small, -4.0) && close(large, -4.0));
    assert!(eigenvalues_2x2([[0.0, 2.0], [-3.0, 0.0]]).is_none());
    assert!(eigenvalues_2x2([[f64::NAN, 0.0], [0.0, 1.0]]).is_none());
}

fn assert_eigenvector(a: Mat2, lambda: f64, v: [f64; 2]) {
    // Periksa A v = lambda v secara independen dari fungsi verifikasi.
    let scale = v[0].abs().max(v[1].abs());
    assert!(scale.is_finite() && scale > 0.0, "{v:?}");
    let [x, y] = [v[0] / scale, v[1] / scale];
    assert!(close(a[0][0] * x + a[0][1] * y, lambda * x), "{v:?}");
    assert!(close(a[1][0] * x + a[1][1] * y, lambda * y), "{v:?}");
}

#[test]
fn eigenspace_basis_returns_a_nonzero_vector_for_each_eigenvalue() {
    let a = [[0.0, 2.0], [3.0, 1.0]];
    for lambda in [-2.0, 3.0] {
        assert_eigenvector(a, lambda, eigenspace_basis_2x2(a, lambda).unwrap());
    }
}

#[test]
fn eigenspace_basis_rejects_values_outside_the_spectrum() {
    let a = [[0.0, 2.0], [3.0, 1.0]];
    assert!(eigenspace_basis_2x2(a, 4.0).is_none());
    assert!(eigenspace_basis_2x2(a, f64::NAN).is_none());
}

#[test]
fn eigenspace_basis_handles_repeated_eigenvalues() {
    // Matriks pertama punya ruang eigen berdimensi satu. Yang kedua punya ruang eigen R^2.
    for a in [[[-4.0, 0.0], [3.0, -4.0]], [[-4.0, 0.0], [0.0, -4.0]]] {
        assert_eigenvector(a, -4.0, eigenspace_basis_2x2(a, -4.0).unwrap());
    }
}

#[test]
fn verify_eigenvector_accepts_signed_multiples_above_the_threshold() {
    let a = [[1.0, 2.0], [0.0, 5.0]];
    for k in [EPS, 1.0, -0.25, 1e6, 4e307] {
        assert!(verify_eigenvector(a, 5.0, [k, 2.0 * k], EPS), "k = {k}");
    }
}

#[test]
fn verify_eigenvector_checks_relative_residual_and_eigenvalue_pairing() {
    let a = [[1.0, 2.0], [0.0, 5.0]];
    for k in [1e-5, 1.0, 1e6] {
        assert!(!verify_eigenvector(a, 5.0, [k, k], EPS), "k = {k}");
        assert!(!verify_eigenvector(a, 1.0, [k, 2.0 * k], EPS), "k = {k}");
    }
    let near_vector = [1_000_000.1, 2_000_000.0];
    assert!(verify_eigenvector(a, 5.0, near_vector, EPS));
    assert!(!verify_eigenvector(a, 5.0, near_vector, EPS / 10.0));
}

#[test]
fn verify_eigenvector_rejects_vectors_at_or_below_the_threshold() {
    let a = [[1.0, 2.0], [0.0, 5.0]];
    for x in [0.0, EPS / 2.0, EPS] {
        assert!(!verify_eigenvector(a, 1.0, [x, 0.0], EPS));
    }
    assert!(verify_eigenvector(a, 1.0, [2.0 * EPS, 0.0], EPS));
}

#[test]
fn verify_eigenvector_rejects_invalid_inputs() {
    let a = [[1.0, 2.0], [0.0, 5.0]];
    assert!(!verify_eigenvector(a, 5.0, [f64::NAN, 2.0], EPS));
    assert!(!verify_eigenvector(a, f64::NAN, [1.0, 2.0], EPS));
    for tol in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(!verify_eigenvector(a, 5.0, [1.0, 2.0], tol));
    }
    assert!(!verify_eigenvector(
        [[f64::INFINITY, 0.0], [0.0, 1.0]],
        1.0,
        [1.0, 2.0],
        EPS
    ));
}
