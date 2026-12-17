//! Missing-aware statistics with the conventions used in the reference scripts.
use statrs::distribution::{ContinuousCDF, StudentsT};
/// Mean of finite observations, or NaN when there are none.
pub fn mean(x: &[f64]) -> f64 {
    let v: Vec<_> = x.iter().copied().filter(|x| x.is_finite()).collect();
    v.iter().sum::<f64>() / v.len() as f64
}
/// Sample standard deviation (denominator n − 1), ignoring missing observations.
pub fn sd(x: &[f64]) -> f64 {
    let m = mean(x);
    let v: Vec<_> = x.iter().copied().filter(|x| x.is_finite()).collect();
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len() as f64 - 1.)).sqrt()
}
/// Linearly interpolated quantile, identical to pandas' default quantile method.
pub fn quantile(x: &[f64], p: f64) -> f64 {
    let mut v: Vec<_> = x.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let a = p * (v.len() - 1) as f64;
    let i = a.floor() as usize;
    v[i] + (a - i as f64) * (v[a.ceil() as usize] - v[i])
}
/// Least-squares intercept and slope for finite paired observations.
pub fn line(x: &[f64], y: &[f64]) -> (f64, f64) {
    let v: Vec<_> = x
        .iter()
        .zip(y)
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .collect();
    let mx = v.iter().map(|(x, _)| **x).sum::<f64>() / v.len() as f64;
    let my = v.iter().map(|(_, y)| **y).sum::<f64>() / v.len() as f64;
    let b = v.iter().map(|(x, y)| (**x - mx) * (**y - my)).sum::<f64>()
        / v.iter().map(|(x, _)| (**x - mx).powi(2)).sum::<f64>();
    (my - b * mx, b)
}
/// Pearson correlation and the two-sided Student t p-value on complete pairs.
pub fn correlation(x: &[f64], y: &[f64]) -> (f64, f64) {
    let v: Vec<_> = x
        .iter()
        .zip(y)
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .collect();
    let a: Vec<_> = v.iter().map(|(a, _)| **a).collect();
    let b: Vec<_> = v.iter().map(|(_, b)| **b).collect();
    let ma = mean(&a);
    let mb = mean(&b);
    let r = a
        .iter()
        .zip(&b)
        .map(|(x, y)| (x - ma) * (y - mb))
        .sum::<f64>()
        / (a.iter().map(|x| (x - ma).powi(2)).sum::<f64>()
            * b.iter().map(|y| (y - mb).powi(2)).sum::<f64>())
        .sqrt();
    let df = v.len() as f64 - 2.;
    let p = if df > 0. {
        2. * StudentsT::new(0., 1., df)
            .unwrap()
            .sf(r.abs() * (df / (1. - r * r).max(1e-12)).sqrt())
    } else {
        f64::NAN
    };
    (r, p)
}
/// pandas rolling mean: centered even windows include one more point on the left.
/// Missing values do not contribute; fewer than min_periods finite points yields NaN.
pub fn rolling(x: &[f64], window: usize, min_periods: usize, center: bool) -> Vec<f64> {
    (0..x.len())
        .map(|i| {
            let end = if center {
                (i + 1 + (window - 1) / 2).min(x.len())
            } else {
                i + 1
            };
            let start = if center {
                (i + 1 + (window - 1) / 2).saturating_sub(window)
            } else {
                (i + 1).saturating_sub(window)
            };
            let v: Vec<_> = x[start..end]
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .collect();
            if v.len() < min_periods {
                f64::NAN
            } else {
                mean(&v)
            }
        })
        .collect()
}
