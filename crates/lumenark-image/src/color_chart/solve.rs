//! Small systems of linear equations.

/// Solve `left * x = right` (Gauss, with the largest pivot). `None` if there is no single
/// solution.
pub(super) fn solve<const N: usize>(
    mut left: [[f64; N]; N],
    mut right: [f64; N],
) -> Option<[f64; N]> {
    for column in 0..N {
        let size = |row: &usize| left[*row][column].abs();
        let pivot = (column..N).max_by(|a, b| size(a).total_cmp(&size(b)))?;
        if left[pivot][column].abs() < 1e-14 {
            return None;
        }
        left.swap(column, pivot);
        right.swap(column, pivot);
        for row in column + 1..N {
            let factor = left[row][column] / left[column][column];
            for k in column..N {
                left[row][k] -= factor * left[column][k];
            }
            right[row] -= factor * right[column];
        }
    }
    let mut result = [0.0; N];
    for row in (0..N).rev() {
        let known: f64 = (row + 1..N).map(|k| left[row][k] * result[k]).sum();
        result[row] = (right[row] - known) / left[row][row];
    }
    result
        .iter()
        .all(|value| value.is_finite())
        .then_some(result)
}
