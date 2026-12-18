pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }
        let mut data = vec![0.0; self.rows * rhs.cols];
        for row in 0..self.rows {
            for shared in 0..self.cols {
                let left = self.get(row, shared);
                if left == 0.0 {
                    continue;
                }
                for col in 0..rhs.cols {
                    data[row * rhs.cols + col] += left * rhs.get(shared, col);
                }
            }
        }
        Some(Matrix::new(self.rows, rhs.cols, data))
    }
    pub fn transpose(&self) -> Matrix {
        let mut data = vec![0.0; self.rows * self.cols];
        for row in 0..self.rows {
            for col in 0..self.cols {
                data[col * self.rows + row] = self.get(row, col);
            }
        }
        Matrix::new(self.cols, self.rows, data)
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut det = 1.0;
        for col in 0..n {
            let mut pivot = col;
            for row in col..n {
                if a.get(row, col).abs() > EPS {
                    pivot = row;
                    break;
                }
            }
            if a.get(pivot, col).abs() <= EPS {
                return Some(0.0);
            }
            if pivot != col {
                for j in 0..n {
                    let tmp = a.get(col, j);
                    a.set(col, j, a.get(pivot, j));
                    a.set(pivot, j, tmp);
                }
                det = -det;
            }
            let pivot_value = a.get(col, col);
            det *= pivot_value;
            for row in (col + 1)..n {
                let factor = a.get(row, col) / pivot_value;
                for j in col..n {
                    a.set(row, j, a.get(row, j) - factor * a.get(col, j));
                }
            }
        }
        Some(det)
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut a = self.clone();
        let mut identity = vec![0.0; n * n];
        for i in 0..n {
            identity[i * n + i] = 1.0;
        }
        let mut inv = Matrix::new(n, n, identity);
        for col in 0..n {
            let mut pivot = col;
            for row in col..n {
                if a.get(row, col).abs() > EPS {
                    pivot = row;
                    break;
                }
            }
            if a.get(pivot, col).abs() <= EPS {
                return None;
            }
            if pivot != col {
                for j in 0..n {
                    let tmp = a.get(col, j);
                    a.set(col, j, a.get(pivot, j));
                    a.set(pivot, j, tmp);
                    let tmp = inv.get(col, j);
                    inv.set(col, j, inv.get(pivot, j));
                    inv.set(pivot, j, tmp);
                }
            }
            let pivot_value = a.get(col, col);
            for j in 0..n {
                a.set(col, j, a.get(col, j) / pivot_value);
                inv.set(col, j, inv.get(col, j) / pivot_value);
            }
            for row in 0..n {
                if row == col {
                    continue;
                }
                let factor = a.get(row, col);
                if factor == 0.0 {
                    continue;
                }
                for j in 0..n {
                    a.set(row, j, a.get(row, j) - factor * a.get(col, j));
                    inv.set(row, j, inv.get(row, j) - factor * inv.get(col, j));
                }
            }
        }
        Some(inv)
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let mut a = self.clone();
        let mut rank = 0;
        let mut row = 0;
        for col in 0..self.cols {
            if row >= self.rows {
                break;
            }
            let mut pivot = row;
            for candidate in row..self.rows {
                if a.get(candidate, col).abs() > EPS {
                    pivot = candidate;
                    break;
                }
            }
            if a.get(pivot, col).abs() <= EPS {
                continue;
            }
            if pivot != row {
                for j in 0..self.cols {
                    let tmp = a.get(row, j);
                    a.set(row, j, a.get(pivot, j));
                    a.set(pivot, j, tmp);
                }
            }
            let pivot_value = a.get(row, col);
            for candidate in (row + 1)..self.rows {
                let factor = a.get(candidate, col) / pivot_value;
                for j in col..self.cols {
                    a.set(candidate, j, a.get(candidate, j) - factor * a.get(row, j));
                }
            }
            rank += 1;
            row += 1;
        }
        (rank, self.cols - rank)
    }
}

fn row_reduce(augmented: &mut [f64], rows: usize, width: usize) -> Vec<usize> {
    let vars = width - 1;
    let mut pivot_cols = Vec::new();
    let mut row = 0;
    for col in 0..vars {
        if row >= rows {
            break;
        }
        let mut pivot = row;
        for candidate in row..rows {
            if augmented[candidate * width + col].abs() > EPS {
                pivot = candidate;
                break;
            }
        }
        if augmented[pivot * width + col].abs() <= EPS {
            continue;
        }
        if pivot != row {
            for j in 0..width {
                augmented.swap(row * width + j, pivot * width + j);
            }
        }
        let pivot_value = augmented[row * width + col];
        for candidate in (row + 1)..rows {
            let factor = augmented[candidate * width + col] / pivot_value;
            for j in col..width {
                augmented[candidate * width + j] -= factor * augmented[row * width + j];
            }
        }
        pivot_cols.push(col);
        row += 1;
    }
    pivot_cols
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    if a.rows != b.len() {
        return NonHomogenSolution::Inconsistent;
    }
    let rows = a.rows;
    let vars = a.cols;
    let width = vars + 1;
    let mut augmented = vec![0.0; rows * width];
    for row in 0..rows {
        for col in 0..vars {
            augmented[row * width + col] = a.get(row, col);
        }
        augmented[row * width + vars] = b[row];
    }
    let pivot_cols = row_reduce(&mut augmented, rows, width);
    for row in 0..rows {
        let zero_coefficients = (0..vars).all(|col| augmented[row * width + col].abs() <= EPS);
        if zero_coefficients && augmented[row * width + vars].abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }
    if pivot_cols.len() < vars {
        return NonHomogenSolution::Infinite;
    }
    let mut solution = vec![0.0; vars];
    for index in (0..pivot_cols.len()).rev() {
        let col = pivot_cols[index];
        let mut value = augmented[index * width + vars];
        for j in (col + 1)..vars {
            value -= augmented[index * width + j] * solution[j];
        }
        solution[col] = value / augmented[index * width + col];
    }
    NonHomogenSolution::Unique(solution)
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let rows = a.rows;
    let vars = a.cols;
    let mut coefficient = a.clone();
    let mut pivot_cols = Vec::new();
    let mut row = 0;
    for col in 0..vars {
        if row >= rows {
            break;
        }
        let mut pivot = row;
        for candidate in row..rows {
            if coefficient.get(candidate, col).abs() > EPS {
                pivot = candidate;
                break;
            }
        }
        if coefficient.get(pivot, col).abs() <= EPS {
            continue;
        }
        if pivot != row {
            for j in 0..vars {
                let tmp = coefficient.get(row, j);
                coefficient.set(row, j, coefficient.get(pivot, j));
                coefficient.set(pivot, j, tmp);
            }
        }
        let pivot_value = coefficient.get(row, col);
        for candidate in (row + 1)..rows {
            let factor = coefficient.get(candidate, col) / pivot_value;
            for j in col..vars {
                coefficient.set(candidate, j, coefficient.get(candidate, j) - factor * coefficient.get(row, j));
            }
        }
        pivot_cols.push(col);
        row += 1;
    }
    let free_col = match (0..vars).find(|col| !pivot_cols.contains(col)) {
        Some(col) => col,
        None => return HomogenSolution::TrivialOnly,
    };
    let mut witness = vec![0.0; vars];
    witness[free_col] = 1.0;
    for index in (0..pivot_cols.len()).rev() {
        let col = pivot_cols[index];
        let mut sum = 0.0;
        for j in (col + 1)..vars {
            sum += coefficient.get(index, j) * witness[j];
        }
        witness[col] = -sum / coefficient.get(index, col);
    }
    HomogenSolution::NonTrivial(witness)
}

pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests;
