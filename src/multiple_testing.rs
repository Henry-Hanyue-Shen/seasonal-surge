//! False discovery rate control.
/// Benjamini–Hochberg step-up decisions at false discovery rate q.
pub fn bh(p: &[f64], q: f64) -> Vec<bool> {
    let mut order: Vec<_> = (0..p.len()).collect();
    order.sort_by(|&i, &j| p[i].total_cmp(&p[j]));
    let k = order
        .iter()
        .enumerate()
        .filter(|(j, i)| p[**i] <= q * (*j + 1) as f64 / p.len() as f64)
        .map(|(j, _)| j + 1)
        .max()
        .unwrap_or(0);
    let mut out = vec![false; p.len()];
    for &i in &order[..k] {
        out[i] = true
    }
    out
}
