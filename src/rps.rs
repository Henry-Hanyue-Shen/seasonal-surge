//! Ranked probability scores for empirical count forecasts.
/// Unit-category RPS, equal to discrete CRPS: E|X−y| − ½E|X−X′|.
/// The sorted-sample identity avoids iterating over a possibly very long count tail.
pub fn unit(draws: &[f64], y: f64) -> f64 {
    let n = draws.len() as f64;
    let mut x = draws.to_vec();
    x.sort_by(f64::total_cmp);
    let first = x.iter().map(|x| (x - y).abs()).sum::<f64>() / n;
    let pair = x
        .iter()
        .enumerate()
        .map(|(i, x)| (2. * i as f64 + 1. - n) * x)
        .sum::<f64>()
        / (n * n);
    first - pair
}
/// Three-category RPS using fixed plug-in trend-distribution bounds a and b.
/// Sum (P(X≤k) − 1{y≤k})² over k=a,b, estimating forecast probabilities from draws.
pub fn tercile(draws: &[f64], bounds: [usize; 2], y: f64) -> f64 {
    bounds
        .iter()
        .map(|k| {
            let q = *k as f64;
            let f = draws.iter().filter(|x| **x <= q).count() as f64 / draws.len() as f64;
            (f - f64::from(y <= q)).powi(2)
        })
        .sum()
}
