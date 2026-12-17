//! Detrended June-field correlations and marching-squares contour segments.
use crate::{io, predictors::JuneFields, stats, targets::Targets};
use anyhow::Result;
use serde_json::json;
use statrs::distribution::{ContinuousCDF, StudentsT};
use std::{collections::BTreeMap, fs, path::Path};
/// One straight contour segment joining two interpolated grid-edge crossings.
pub type Segment = ((f64, f64), (f64, f64));
/// Marching squares on a rectangular grid, excluding cells with missing vertices.
/// Ambiguous saddle cells are split according to the center's value.
pub fn contours(x: &[f64], y: &[f64], z: &[f64], level: f64) -> Vec<Segment> {
    let mut out = vec![];
    for j in 0..y.len() - 1 {
        for i in 0..x.len() - 1 {
            let p = [
                (x[i], y[j]),
                (x[i + 1], y[j]),
                (x[i + 1], y[j + 1]),
                (x[i], y[j + 1]),
            ];
            let v = [
                z[j * x.len() + i],
                z[j * x.len() + i + 1],
                z[(j + 1) * x.len() + i + 1],
                z[(j + 1) * x.len() + i],
            ];
            if v.iter().any(|v| !v.is_finite()) {
                continue;
            }
            let mut crossings = vec![];
            for e in 0..4 {
                let n = (e + 1) % 4;
                if (v[e] >= level) != (v[n] >= level) {
                    let w = (level - v[e]) / (v[n] - v[e]);
                    crossings.push((
                        p[e].0 + w * (p[n].0 - p[e].0),
                        p[e].1 + w * (p[n].1 - p[e].1),
                    ));
                }
            }
            if crossings.len() == 2 {
                out.push((crossings[0], crossings[1]));
            } else if crossings.len() == 4 {
                if (v.iter().sum::<f64>() / 4. >= level) == (v[0] >= level) {
                    out.push((crossings[0], crossings[1]));
                    out.push((crossings[2], crossings[3]));
                } else {
                    out.push((crossings[0], crossings[3]));
                    out.push((crossings[1], crossings[2]));
                }
            }
        }
    }
    out
}
/// Compute each map's detrended correlation field, p-values and Niño-3.4 box summary.
pub fn run(processed: &Path, results: &Path, targets: &BTreeMap<String, Targets>) -> Result<()> {
    let gz = flate2::read::GzDecoder::new(fs::File::open(processed.join("gistemp_june.json.gz"))?);
    let grid: JuneFields = serde_json::from_reader(gz)?;
    let mut out = json!({});
    for (site, abbrev) in [("new_york", "NY"), ("los_angeles", "LA")] {
        let y = &targets[site].series["surge7"];
        let ix: Vec<_> = grid
            .years
            .iter()
            .enumerate()
            .filter(|(_, s)| y.get(s).is_some_and(|v| v.is_finite()))
            .map(|(i, _)| i)
            .collect();
        let time: Vec<_> = ix.iter().map(|i| grid.years[*i] as f64).collect();
        let yy: Vec<_> = ix.iter().map(|i| y[&grid.years[*i]].ln_1p()).collect();
        let (a, b) = stats::line(&time, &yy);
        let yy: Vec<_> = yy.iter().zip(&time).map(|(y, t)| y - a - b * t).collect();
        let mean = stats::mean(&time);
        let tm: Vec<_> = time.iter().map(|t| t - mean).collect();
        let yss = yy.iter().map(|v| v * v).sum::<f64>();
        let mut rr = vec![];
        let mut pp = vec![];
        for cell in 0..grid.lat.len() * grid.lon.len() {
            let vals: Vec<_> = ix
                .iter()
                .map(|i| grid.fields[*i][cell].unwrap_or(f64::NAN))
                .collect();
            let n = vals.iter().filter(|v| v.is_finite()).count();
            if n < 30 {
                rr.push(None);
                pp.push(None);
                continue;
            }
            // NumPy nanmean reduces the packed float32 field along its time axis in float32.
            let xm = vals
                .iter()
                .filter(|v| v.is_finite())
                .fold(0_f32, |s, v| s + *v as f32)
                / n as f32;
            let centered = vals
                .iter()
                .map(|v| (*v as f32 - xm) as f64)
                .collect::<Vec<_>>();
            let slope = centered
                .iter()
                .zip(&tm)
                .filter(|(v, _)| v.is_finite())
                .map(|(v, t)| v * t)
                .sum::<f64>()
                / vals
                    .iter()
                    .zip(&tm)
                    .filter(|(v, _)| v.is_finite())
                    .map(|(_, t)| t * t)
                    .sum::<f64>();
            let xd: Vec<_> = centered
                .iter()
                .zip(&tm)
                .map(|(v, t)| v - slope * t)
                .collect();
            let num = xd
                .iter()
                .zip(&yy)
                .filter(|(v, _)| v.is_finite())
                .map(|(v, y)| v * y)
                .sum::<f64>();
            let den = (xd
                .iter()
                .filter(|v| v.is_finite())
                .map(|v| v * v)
                .sum::<f64>()
                * yss)
                .sqrt();
            let r = num / den;
            let df = n as f64 - 2.;
            let p = 2.
                * StudentsT::new(0., 1., df)
                    .unwrap()
                    .sf(r.abs() * (df / (1. - r * r).max(1e-9)).sqrt());
            rr.push(Some(r));
            pp.push(Some(p));
        }
        let mut br = vec![];
        let mut sig = 0;
        for (i, lat) in grid.lat.iter().enumerate() {
            for (j, lon) in grid.lon.iter().enumerate() {
                if (-5.0..=5.0).contains(lat) && (-170.0..=-120.0).contains(lon) {
                    let k = i * grid.lon.len() + j;
                    if let Some(r) = rr[k] {
                        br.push(r);
                        if pp[k].unwrap() < 0.05 && r > 0. {
                            sig += 1
                        }
                    }
                }
            }
        }
        out[abbrev] = json!({"n":ix.len(),"r_nino34_box_max":br.iter().copied().fold(f64::NEG_INFINITY,f64::max),"r_nino34_box_mean":stats::mean(&br),"frac_sig_in_box":sig as f64/br.len() as f64});
        io::write_json(
            &results.join(format!("map_{site}.json")),
            &json!({"lat":grid.lat,"lon":grid.lon,"r":rr,"p":pp,"n":ix.len()}),
        )?;
    }
    io::write_json(&results.join("letter_map_stats.json"), &out)
}
