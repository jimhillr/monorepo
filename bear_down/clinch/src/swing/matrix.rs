//! The one hot loop: adding a matrix product to a matrix.

/// Adds `left x right` to `sum`, all three in row order. `inner` is the
/// columns of `left`, which are the rows of `right`.
///
/// Four rows of `right` at a time keeps it in the processor's vector
/// registers without `unsafe`, and all-zero stretches of `left` are skipped:
/// late in a season most results can't happen any more.
pub fn add_product(left: &[f64], right: &[f64], sum: &mut [f64], inner: usize) {
    let columns = right.len() / inner;
    for (row, sum) in left.chunks_exact(inner).zip(sum.chunks_exact_mut(columns)) {
        for (four, rows) in row.chunks(4).zip(right.chunks(4 * columns)) {
            if four.iter().all(|&x| x == 0.0) {
                continue;
            }
            if let [a, b, c, d] = *four {
                let (first, rest) = rows.split_at(columns);
                let (second, rest) = rest.split_at(columns);
                let (third, fourth) = rest.split_at(columns);
                let rows = first.iter().zip(second).zip(third.iter().zip(fourth));
                for (sum, ((p, q), (r, s))) in sum.iter_mut().zip(rows) {
                    *sum += a * p + b * q + c * r + d * s;
                }
            } else {
                for (x, right) in four.iter().zip(rows.chunks_exact(columns)) {
                    add_scaled(sum, *x, right);
                }
            }
        }
    }
}

/// Adds `times x row` to `sum`.
pub fn add_scaled(sum: &mut [f64], times: f64, row: &[f64]) {
    for (sum, value) in sum.iter_mut().zip(row) {
        *sum += times * value;
    }
}
