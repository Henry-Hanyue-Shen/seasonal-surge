//! Reproducible circular moving-block uncertainty intervals.
use rand::Rng;
use rand_pcg::Pcg64;
/// Draw n indices in random consecutive blocks, wrapping each block at the end.
pub fn circular_indices(rng: &mut Pcg64, n: usize, block: usize) -> Vec<usize> {
    assert!(n > 0 && block > 0);
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let s = rng.gen_range(0..n);
        for j in 0..block {
            if out.len() < n {
                out.push((s + j) % n)
            }
        }
    }
    out
}
/// Percentile 95% interval of mean paired differences from 4,000 block-3 resamples.
pub fn interval(rng: &mut Pcg64, d: &[f64]) -> [f64; 2] {
    interval_with(rng, d, 3, 4000, true)
}
/// General block-bootstrap mean interval; circular=false reproduces the old truncated blocks.
pub fn interval_with(
    rng: &mut Pcg64,
    d: &[f64],
    block: usize,
    n: usize,
    circular: bool,
) -> [f64; 2] {
    let mut st = Vec::with_capacity(n);
    for _ in 0..n {
        let idx = if circular {
            circular_indices(rng, d.len(), block)
        } else {
            let mut a = vec![];
            while a.len() < d.len() {
                let s = rng.gen_range(0..d.len());
                a.extend(s..(s + block).min(d.len()));
            }
            a.truncate(d.len());
            a
        };
        st.push(idx.iter().map(|i| d[*i]).sum::<f64>() / d.len() as f64);
    }
    [
        crate::stats::quantile(&st, 0.025),
        crate::stats::quantile(&st, 0.975),
    ]
}
