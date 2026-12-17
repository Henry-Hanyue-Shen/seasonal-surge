//! Gap-aware surge days, storm days, independent events and winter mean levels.
use crate::{
    io::{month_key, Daily},
    stats,
};
use chrono::NaiveDate;
use std::collections::BTreeMap;
/// Season-indexed numeric values; NaN denotes an unavailable winter.
pub type Series = BTreeMap<i32, f64>;
/// Daily components and all seasonal target variants.
#[derive(Clone)]
pub struct Targets {
    pub daily: Vec<Daily>,
    pub dm: Vec<f64>,
    pub bg365: Vec<f64>,
    pub bg31: Vec<f64>,
    pub thr: f64,
    pub thr30: f64,
    pub rate: f64,
    pub series: BTreeMap<String, Series>,
}
/// Return the indices belonging to an inclusive calendar-date interval.
pub fn indices(d: &[Daily], start: NaiveDate, end: NaiveDate) -> Vec<usize> {
    d.iter()
        .enumerate()
        .filter(|(_, r)| r.date >= start && r.date <= end)
        .map(|(i, _)| i)
        .collect()
}
/// Construct a calendar date (all call sites use valid fixed month/day combinations).
pub fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}
/// Sum valid monthly counts for each October–April winter, requiring `need` months.
pub fn seasons(monthly: &BTreeMap<i32, f64>, need: usize) -> Series {
    (1980..=2025)
        .map(|y| {
            let v: Vec<_> = (y * 12 + 9..=(y + 1) * 12 + 3)
                .filter_map(|k| monthly.get(&k).copied())
                .filter(|v| v.is_finite())
                .collect();
            (
                y,
                if v.len() >= need {
                    v.iter().sum()
                } else {
                    f64::NAN
                },
            )
        })
        .collect()
}
/// Monthly exceedance counts with at least 80% valid calendar days.
pub fn month_counts(d: &[Daily], ex: &[bool], valid: &[bool]) -> BTreeMap<i32, f64> {
    let mut t: BTreeMap<i32, (usize, usize, usize)> = BTreeMap::new();
    for (i, r) in d.iter().enumerate() {
        let a = t.entry(month_key(r.date)).or_default();
        a.0 += 1;
        a.1 += usize::from(valid[i]);
        a.2 += usize::from(ex[i] && valid[i]);
    }
    t.into_iter()
        .map(|(k, (n, v, c))| {
            (
                k,
                if v as f64 / n as f64 >= 0.8 {
                    c as f64
                } else {
                    f64::NAN
                },
            )
        })
        .collect()
}
/// Rebuild complete-winter counts for an alternative 365-day anomaly threshold.
pub fn counts(t: &Targets, thr: f64) -> Series {
    let valid: Vec<_> =
        t.dm.iter()
            .zip(&t.bg365)
            .map(|(a, b)| a.is_finite() && b.is_finite())
            .collect();
    let ex: Vec<_> =
        t.dm.iter()
            .zip(&t.bg365)
            .map(|(a, b)| a - b > thr)
            .collect();
    seasons(&month_counts(&t.daily, &ex, &valid), 7)
}
/// Build targets using ≥20 hours/day, centered means (365/180 and 31/20),
/// and event starts preceded by at least three nonexceedance days.
pub fn build(daily: Vec<Daily>, fixed: Option<f64>) -> Targets {
    let dm: Vec<_> = daily
        .iter()
        .map(|r| if r.hours >= 20 { r.mean } else { f64::NAN })
        .collect();
    let bg365 = stats::rolling(&dm, 365, 180, true);
    let bg31 = stats::rolling(&dm, 31, 20, true);
    let tr = indices(&daily, date(1981, 1, 1), date(2010, 12, 31));
    let a: Vec<_> = tr
        .iter()
        .map(|&i| dm[i] - bg365[i])
        .filter(|v| v.is_finite())
        .collect();
    let b: Vec<_> = tr
        .iter()
        .map(|&i| dm[i] - bg31[i])
        .filter(|v| v.is_finite())
        .collect();
    let thr = fixed.unwrap_or_else(|| stats::quantile(&a, 0.98));
    let rate = a.iter().filter(|v| **v > thr).count() as f64 / a.len() as f64;
    let thr30 = stats::quantile(&b, 1. - rate);
    let mut series = BTreeMap::new();
    for (name, bg, threshold) in [("surge", &bg365, thr), ("storm", &bg31, thr30)] {
        let valid: Vec<_> = dm
            .iter()
            .zip(bg)
            .map(|(a, b)| a.is_finite() && b.is_finite())
            .collect();
        let ex: Vec<_> = dm.iter().zip(bg).map(|(a, b)| a - b > threshold).collect();
        let m = month_counts(&daily, &ex, &valid);
        for n in [7, 6] {
            series.insert(format!("{name}{n}"), seasons(&m, n));
        }
        if name == "surge" {
            let e: Vec<_> = ex.iter().zip(&valid).map(|(a, b)| *a && *b).collect();
            let events: Vec<_> = (0..dm.len())
                .map(|i| e[i] && !e[i.saturating_sub(3)..i].iter().any(|v| *v))
                .collect();
            let m = month_counts(&daily, &events, &valid);
            for n in [7, 6] {
                series.insert(format!("event{n}"), seasons(&m, n));
            }
        }
    }
    let mut lvl = Series::new();
    for y in 1980..=2025 {
        let v: Vec<_> = indices(&daily, date(y, 10, 1), date(y + 1, 4, 30))
            .iter()
            .map(|i| dm[*i])
            .filter(|v| v.is_finite())
            .collect();
        lvl.insert(
            y,
            if v.len() as f64 >= 0.8 * 212. {
                stats::mean(&v)
            } else {
                f64::NAN
            },
        );
    }
    let x: Vec<_> = (1981..=2009).map(|y| y as f64).collect();
    let y: Vec<_> = (1981..=2009).map(|y| lvl[&y]).collect();
    let (a, b) = stats::line(&x, &y);
    for (y, v) in &mut lvl {
        *v -= a + b * *y as f64;
    }
    series.insert("level".into(), lvl);
    let mut amj = Series::new();
    for y in 1980..=2026 {
        let v: Vec<_> = indices(&daily, date(y, 4, 1), date(y, 6, 30))
            .iter()
            .map(|i| dm[*i])
            .filter(|v| v.is_finite())
            .collect();
        amj.insert(
            y,
            if v.len() >= 70 {
                stats::mean(&v) - a - b * y as f64
            } else {
                f64::NAN
            },
        );
    }
    series.insert("amj_level".into(), amj);
    Targets {
        daily,
        dm,
        bg365,
        bg31,
        thr,
        thr30,
        rate,
        series,
    }
}
/// Causal counts using the preceding October–September mean as the winter background.
pub fn causal(t: &Targets) -> BTreeMap<i32, BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for y in 1980..=2026 {
        let prior: Vec<_> = indices(&t.daily, date(y - 1, 10, 1), date(y, 9, 30))
            .iter()
            .map(|i| t.dm[*i])
            .filter(|v| v.is_finite())
            .collect();
        if prior.len() < 180 {
            continue;
        }
        let bg = stats::mean(&prior);
        let mut r = BTreeMap::new();
        for (suffix, end) in [("", date(y + 1, 4, 30)), ("_dec13", date(y, 12, 13))] {
            let ix = indices(&t.daily, date(y, 10, 1), end);
            if ix.is_empty() {
                continue;
            }
            let valid = ix.iter().filter(|i| t.dm[**i].is_finite()).count();
            let count = ix.iter().filter(|i| t.dm[**i] - bg > t.thr).count();
            r.insert(
                if suffix.is_empty() {
                    "days".into()
                } else {
                    "by_dec13".into()
                },
                count as f64,
            );
            r.insert(
                format!("frac_valid{suffix}"),
                valid as f64 / ix.len() as f64,
            );
        }
        out.insert(y, r);
    }
    out
}
