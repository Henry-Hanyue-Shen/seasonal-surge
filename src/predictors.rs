//! Rebuild monthly predictors and preserve the original anomaly conventions.
use crate::{
    io::{self, month_date, Table},
    stats,
    targets::Series,
};
use anyhow::{Context, Result};
use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
/// One monthly predictor indexed by year*12 + month−1.
pub type Monthly = BTreeMap<i32, f64>;
/// Read every monthly column into an independent date-indexed series.
pub fn load(path: &Path) -> Result<BTreeMap<String, Monthly>> {
    let t = io::read_table(path)?;
    let mut out: BTreeMap<String, Monthly> = BTreeMap::new();
    for (d, row) in t {
        let date = NaiveDate::parse_from_str(&d, "%Y-%m-%d")?;
        for (k, v) in row {
            out.entry(k).or_default().insert(io::month_key(date), v);
        }
    }
    Ok(out)
}
/// Read CPC's last ANOM column and standardize by the pooled 1981–2010 mean and sample SD.
/// This is (value − mean(all 360 baseline months)) / SD(all 360 baseline months).
pub fn ersst_pooled(path: &Path) -> Result<Monthly> {
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut monthly = Monthly::new();
    for (line, row) in text.lines().enumerate().skip(1) {
        if row.trim().is_empty() {
            continue;
        }
        let fields: Vec<_> = row.split_whitespace().collect();
        anyhow::ensure!(
            fields.len() == 10,
            "CPC row {} must have ten fields",
            line + 1
        );
        let year: i32 = fields[0].parse()?;
        let month: i32 = fields[1].parse()?;
        let value: f64 = fields[9].parse()?;
        anyhow::ensure!(
            (1..=12).contains(&month) && value.is_finite(),
            "invalid CPC row {}",
            line + 1
        );
        monthly.insert(year * 12 + month - 1, value);
    }
    let baseline: Vec<_> = monthly
        .range(1981 * 12..2011 * 12)
        .map(|(_, v)| *v)
        .collect();
    anyhow::ensure!(
        baseline.len() == 360,
        "CPC baseline requires all 360 months of 1981–2010"
    );
    let (mean, sd) = (stats::mean(&baseline), stats::sd(&baseline));
    anyhow::ensure!(sd > 0., "CPC baseline has zero variance");
    Ok(monthly
        .into_iter()
        .map(|(k, v)| (k, (v - mean) / sd))
        .collect())
}
/// Remove 1981–2010 monthly climatology and divide by pooled sample SD; no detrending.
pub fn anomaly(s: &Monthly) -> Monthly {
    let mut clim = [f64::NAN; 12];
    for (m, c) in clim.iter_mut().enumerate() {
        *c = stats::mean(
            &(1981..=2010)
                .map(|y| *s.get(&(y * 12 + m as i32)).unwrap_or(&f64::NAN))
                .collect::<Vec<_>>(),
        );
    }
    let a: Monthly = s
        .iter()
        .map(|(k, v)| (*k, v - clim[k.rem_euclid(12) as usize]))
        .collect();
    let sd = stats::sd(
        &a.range(1981 * 12..2011 * 12)
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
    );
    a.iter().map(|(k, v)| (*k, v / sd)).collect()
}
/// Select a calendar month for winter start years 1980–2026.
pub fn month(s: &Monthly, m: i32) -> Series {
    (1980..=2026)
        .map(|y| (y, *s.get(&(y * 12 + m - 1)).unwrap_or(&f64::NAN)))
        .collect()
}
/// July–September mean, requiring at least two of the three monthly values.
pub fn jas(s: &Monthly) -> Series {
    (1980..=2026)
        .map(|y| {
            let v: Vec<_> = (7..=9)
                .filter_map(|m| s.get(&(y * 12 + m - 1)).copied())
                .filter(|v| v.is_finite())
                .collect();
            (
                y,
                if v.len() >= 2 {
                    stats::mean(&v)
                } else {
                    f64::NAN
                },
            )
        })
        .collect()
}
/// Move ONI's center-month label to the last month of its three-month window.
pub fn end_dated(s: &Monthly) -> Monthly {
    s.iter().map(|(k, v)| (k + 1, *v)).collect()
}
/// Candidate columns for the June screen; the station-pressure NAO is omitted as in v4.
pub fn candidates(raw: &BTreeMap<String, Monthly>) -> BTreeMap<String, Monthly> {
    let mut c: BTreeMap<_, _> = raw
        .iter()
        .filter(|(k, _)| !matches!(k.as_str(), "oni" | "slp_iceland_power" | "slp_azores_power"))
        .map(|(k, v)| (k.clone(), anomaly(v)))
        .collect();
    c.insert("oni".into(), anomaly(&end_dated(&raw["oni"])));
    c
}
/// Station-pressure NAO: monthly z(Azores) − z(Iceland), then pooled standardization.
pub fn nao_power(raw: &BTreeMap<String, Monthly>) -> Monthly {
    let mut z = vec![];
    for k in ["slp_azores_power", "slp_iceland_power"] {
        let s = &raw[k];
        let mut a = Monthly::new();
        for m in 0..12 {
            let tr: Vec<_> = (1981..=2010)
                .map(|y| *s.get(&(y * 12 + m)).unwrap_or(&f64::NAN))
                .collect();
            let (mean, sd) = (stats::mean(&tr), stats::sd(&tr));
            for (t, v) in s.iter().filter(|(t, _)| t.rem_euclid(12) == m) {
                a.insert(*t, (v - mean) / sd);
            }
        }
        z.push(a);
    }
    let d = z[0]
        .iter()
        .map(|(k, v)| (*k, v - z[1].get(k).unwrap_or(&f64::NAN)))
        .collect();
    anomaly(&d)
}
/// Relative June fields for 1980–2025, storing missing cells explicitly as null.
#[derive(Serialize, Deserialize)]
pub struct JuneFields {
    pub lat: Vec<f64>,
    pub lon: Vec<f64>,
    pub years: Vec<i32>,
    pub fields: Vec<Vec<Option<f64>>>,
}
fn add(tab: &mut Table, key: i32, col: &str, v: f64) {
    if (1980 * 12..2027 * 12).contains(&key) {
        tab.entry(month_date(key).to_string())
            .or_default()
            .insert(col.into(), v);
    }
}
// The eight-decimal constant is intentional: config_ntr.WIND_FROM_NE uses it.
#[allow(clippy::approx_constant)]
fn power_daily(ex: &Path, processed: &Path, tab: &mut Table) -> Result<()> {
    let mut daily = Table::new();
    for start in ["19810101", "19960101", "20110101"] {
        let j = io::read_json(&ex.join(format!("power_daily_nybight_{start}.json")))?;
        for (col, v) in j["properties"]["parameter"]
            .as_object()
            .context("POWER parameter")?
        {
            for (date, v) in v.as_object().unwrap() {
                let d = NaiveDate::parse_from_str(date, "%Y%m%d")?;
                let v = v.as_f64().unwrap_or(f64::NAN);
                daily
                    .entry(d.to_string())
                    .or_default()
                    .insert(col.clone(), if v > -900. { v } else { f64::NAN });
            }
        }
    }
    io::write_table(
        &processed.join("power_daily_nybight.csv"),
        "date",
        &["U10M".into(), "V10M".into(), "SLP".into()],
        &daily,
    )?;
    let mut mon: BTreeMap<i32, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for (date, r) in daily {
        let d = NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;
        let v = mon.entry(io::month_key(d)).or_default();
        v.0.push(-0.70710678 * (r["U10M"] + r["V10M"]));
        v.1.push(r["SLP"]);
    }
    for (m, (wind, slp)) in mon {
        add(tab, m, "wind_ne_power", stats::mean(&wind));
        add(tab, m, "slp_nybight_power", stats::mean(&slp));
        add(tab, m, "storminess_power", stats::sd(&slp));
    }
    Ok(())
}
fn gistemp(ex: &Path, processed: &Path, tab: &mut Table) -> Result<()> {
    let nc = ex.join("gistemp1200.nc");
    let compressed = ex.join("gistemp1200_GHCNv4_ERSSTv5.nc.gz");
    let temp = processed.join(".gistemp-build.nc");
    let path = if nc.exists() {
        nc
    } else {
        let mut gz = flate2::read::GzDecoder::new(fs::File::open(compressed)?);
        std::io::copy(&mut gz, &mut fs::File::create(&temp)?)?;
        temp.clone()
    };
    let ds = netcdf::open(&path)?;
    let lat = ds
        .variable("lat")
        .context("lat")?
        .get_values::<f64, _>(..)?;
    let lon = ds
        .variable("lon")
        .context("lon")?
        .get_values::<f64, _>(..)?;
    let time = ds
        .variable("time")
        .context("time")?
        .get_values::<i32, _>(..)?;
    let var = ds.variable("tempanomaly").context("tempanomaly")?;
    let boxes = [
        ("global", -60., 60., -180., 180.),
        ("nino34_giss", -5., 5., -170., -120.),
        ("natl_giss", 0., 60., -80., 0.),
        ("subpolar_giss", 50., 60., -50., -20.),
        ("nwatl_shelf_giss", 35., 45., -75., -60.),
        ("trop_natl_giss", 10., 20., -80., -20.),
        ("gulf", 25., 29., -95., -83.),
        ("se_coast", 30., 35., -81., -73.),
    ];
    let masks: Vec<Vec<(usize, f64)>> = boxes
        .iter()
        .map(|(_, s, n, w, e)| {
            let mut mask = vec![];
            for (i, la) in lat.iter().enumerate() {
                for (j, lo) in lon.iter().enumerate() {
                    if la >= s && la <= n && lo >= w && lo <= e {
                        mask.push((i * lon.len() + j, numpy_latitude_weight(*la as f32) as f64));
                    }
                }
            }
            mask
        })
        .collect();
    let mut june = JuneFields {
        lat: lat.clone(),
        lon: lon.clone(),
        years: vec![],
        fields: vec![],
    };
    let mut dg = Table::new();
    for (it, td) in time.iter().enumerate() {
        let d = NaiveDate::from_ymd_opt(1800, 1, 1).unwrap() + Duration::days(*td as i64);
        if d.year() < 1979 {
            continue;
        }
        let raw = var.get_values::<i16, _>((it, .., ..))?;
        let vals: Vec<_> = raw
            .iter()
            .map(|x| {
                if *x == 32767 {
                    f64::NAN
                } else {
                    (*x as f32 * 0.01_f32) as f64
                }
            })
            .collect();
        let means: Vec<f64> = masks
            .iter()
            .map(|mask| {
                let mut numerator = 0_f32;
                // xarray's float32 dot numerator sums each longitude row before the latitude reduction.
                let mut row = Vec::new();
                let mut last_lat = usize::MAX;
                let mut weight = 0_f32;
                let finish = |row: &[f32], w: f32| -> f32 {
                    let mut lanes = [0_f32; 4];
                    let mut n = 0;
                    while n + 16 <= row.len() {
                        for k in 0..4 {
                            lanes[k] +=
                                (row[n + k] + row[n + k + 4]) + (row[n + k + 8] + row[n + k + 12]);
                        }
                        n += 16;
                    }
                    for (k, x) in row[n..].iter().enumerate() {
                        lanes[k % 4] += x;
                    }
                    ((lanes[0] + lanes[1]) + (lanes[2] + lanes[3])) * w
                };
                for (i, w) in mask {
                    let latitude = i / lon.len();
                    if latitude != last_lat && !row.is_empty() {
                        numerator += finish(&row, weight);
                        row.clear();
                    }
                    last_lat = latitude;
                    weight = *w as f32;
                    row.push(if vals[*i].is_finite() {
                        vals[*i] as f32
                    } else {
                        0.
                    });
                }
                numerator += finish(&row, weight);
                // Boolean masks take NumPy's cast-buffer path, with a scalar float32 sum per 8192 cells.
                let mut denominator = 0_f32;
                for chunk in mask.chunks(8192) {
                    let mut part = 0_f32;
                    for (i, w) in chunk {
                        if vals[*i].is_finite() {
                            part += *w as f32;
                        }
                    }
                    denominator += part;
                }
                (numerator / denominator) as f64
            })
            .collect();
        for i in 1..6 {
            add(
                tab,
                io::month_key(d),
                boxes[i].0,
                (means[i] as f32 - means[0] as f32) as f64,
            );
        }
        for i in 6..8 {
            dg.entry(
                NaiveDate::from_ymd_opt(d.year(), d.month(), 1)
                    .unwrap()
                    .to_string(),
            )
            .or_default()
            .insert(boxes[i].0.into(), means[i]);
        }
        if d.month() == 6 && (1980..=2025).contains(&d.year()) {
            june.years.push(d.year());
            june.fields.push(
                vals.iter()
                    .map(|v| {
                        if v.is_finite() {
                            Some((*v as f32 - means[0] as f32) as f64)
                        } else {
                            None
                        }
                    })
                    .collect(),
            );
        }
    }
    io::write_table(
        &processed.join("degaetano_monthly.csv"),
        "date",
        &["gulf".into(), "se_coast".into()],
        &dg,
    )?;
    let w = fs::File::create(processed.join("gistemp_june.json.gz"))?;
    let mut gz = flate2::write::GzEncoder::new(w, flate2::Compression::default());
    serde_json::to_writer(&mut gz, &june)?;
    gz.finish()?;
    drop(ds);
    if temp.exists() {
        fs::remove_file(temp)?;
    }
    Ok(())
}
/// Parse all public predictor archives and build the monthly table, POWER daily series and June maps.
pub fn build(source: &Path, processed: &Path) -> Result<Value> {
    let ex = source.join("data_raw/explore");
    let mut tab = Table::new();
    for k in 1980 * 12..2027 * 12 {
        tab.insert(month_date(k).to_string(), BTreeMap::new());
    }
    for (point, col) in [
        ("iceland", "slp_iceland_power"),
        ("azores", "slp_azores_power"),
        ("aleutian", "npi_power"),
        ("polar", "polar_slp_power"),
    ] {
        let p = ex.join(format!("power_monthly_{point}_2026.json"));
        let j = io::read_json(&p)?;
        for (key, v) in j["properties"]["parameter"]["SLP"]
            .as_object()
            .context("SLP")?
        {
            let y: i32 = key[..4].parse()?;
            let m: i32 = key[4..].parse()?;
            let v = v.as_f64().unwrap_or(f64::NAN);
            if (1..=12).contains(&m) {
                add(
                    &mut tab,
                    y * 12 + m - 1,
                    col,
                    if v > -900. { v } else { f64::NAN },
                )
            }
        }
    }
    power_daily(&ex, processed, &mut tab)?;
    eprintln!("Building GISTEMP box means and June fields");
    gistemp(&ex, processed, &mut tab)?;
    for (file, col) in [
        ("nao.txt", "nao_cpc"),
        ("ao.txt", "ao_cpc"),
        ("pna.txt", "pna_cpc"),
    ] {
        for line in fs::read_to_string(ex.join(file))?.lines() {
            let v: Vec<_> = line.split_whitespace().collect();
            if v.len() == 3 {
                if let (Ok(y), Ok(m), Ok(x)) = (
                    v[0].parse::<i32>(),
                    v[1].parse::<i32>(),
                    v[2].parse::<f64>(),
                ) {
                    add(
                        &mut tab,
                        y * 12 + m - 1,
                        col,
                        if x.abs() < 90. { x } else { f64::NAN },
                    );
                }
            }
        }
    }
    for (file, col, limit) in [("qbo.txt", "qbo_cpc", 900.), ("pdo.txt", "pdo_ncei", 90.)] {
        let mut seen = BTreeSet::new();
        for line in fs::read_to_string(ex.join(file))?.lines() {
            let v: Vec<_> = line.split_whitespace().collect();
            if v.len() != 13 {
                continue;
            }
            if let Ok(y) = v[0].parse::<i32>() {
                if !(1800..2100).contains(&y) || !seen.insert(y) {
                    continue;
                }
                for (m, value) in v.iter().enumerate().take(13).skip(1) {
                    let x = value.parse::<f64>().unwrap_or(f64::NAN);
                    add(
                        &mut tab,
                        y * 12 + m as i32 - 1,
                        col,
                        if x.abs() < limit { x } else { f64::NAN },
                    )
                }
            }
        }
    }
    let seasons = [
        "DJF", "JFM", "FMA", "MAM", "AMJ", "MJJ", "JJA", "JAS", "ASO", "SON", "OND", "NDJ",
    ];
    for line in fs::read_to_string(ex.join("oni.txt"))?.lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        if v.len() == 4 {
            if let Some(m) = seasons.iter().position(|s| *s == v[0]) {
                add(
                    &mut tab,
                    v[1].parse::<i32>()? * 12 + m as i32,
                    "oni",
                    v[3].parse()?,
                );
            }
        }
    }
    for m in 1..=12 {
        let mut rdr = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_path(ex.join(format!("seaice_N_{m:02}.csv")))?;
        for r in rdr.records() {
            let r = r?;
            let y = r[0].parse::<i32>()?;
            let x = r[4].parse::<f64>()?;
            add(
                &mut tab,
                y * 12 + m - 1,
                "seaice_arctic",
                if x > 0. { x } else { f64::NAN },
            );
        }
    }
    for (name, st) in [
        ("bermuda", "2695540"),
        ("portland", "8418150"),
        ("boston", "8443970"),
        ("montauk", "8510560"),
        ("kings_point", "8516945"),
        ("sandy_hook", "8531680"),
        ("atlantic_city", "8534720"),
        ("sewells_point", "8638610"),
        ("charleston", "8665530"),
        ("key_west", "8724580"),
    ] {
        for y in (1970..=2020).step_by(10) {
            let j = io::read_json(&ex.join(format!("msl_{st}_{y}.json")))?;
            if let Some(rows) = j["data"].as_array() {
                for r in rows {
                    let y = r["year"]
                        .as_str()
                        .unwrap_or("")
                        .parse::<i32>()
                        .or_else(|_| {
                            Ok::<_, anyhow::Error>(r["year"].as_i64().unwrap_or(0) as i32)
                        })?;
                    let m = r["month"]
                        .as_str()
                        .unwrap_or("")
                        .parse::<i32>()
                        .unwrap_or(r["month"].as_i64().unwrap_or(0) as i32);
                    let v = r["MSL"]
                        .as_str()
                        .unwrap_or("")
                        .parse::<f64>()
                        .unwrap_or(f64::NAN);
                    add(&mut tab, y * 12 + m - 1, &format!("msl_{name}"), v * 1000.);
                }
            }
        }
    }
    let text = fs::read_to_string(ex.join("usgs_hudson.rdb"))?;
    let lines: Vec<_> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .collect();
    let hdr: Vec<_> = lines[0].split('\t').collect();
    let iy = hdr
        .iter()
        .position(|s| *s == "year_nu")
        .context("USGS year")?;
    let im = hdr
        .iter()
        .position(|s| *s == "month_nu")
        .context("USGS month")?;
    let iv = hdr
        .iter()
        .position(|s| *s == "mean_va")
        .context("USGS value")?;
    for line in lines.iter().skip(2) {
        let r: Vec<_> = line.split('\t').collect();
        add(
            &mut tab,
            r[iy].parse::<i32>()? * 12 + r[im].parse::<i32>()? - 1,
            "hudson_flow",
            r[iv].parse().unwrap_or(f64::NAN),
        );
    }
    let cols: Vec<_> = tab
        .values()
        .flat_map(|r| r.keys().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    io::write_table(&processed.join("monthly.csv"), "date", &cols, &tab)?;
    let mut report = json!({"columns":cols.len(),"months":tab.len()});
    let p = source.join("data_processed/explore_monthly.csv");
    if p.exists() {
        let refdata = io::read_table(&p)?;
        for col in &cols {
            let mut n = 0;
            let mut max: f64 = 0.;
            let mut missing = 0;
            for (d, r) in &refdata {
                let a = *r.get(col).unwrap_or(&f64::NAN);
                let b = tab
                    .get(d)
                    .and_then(|r| r.get(col))
                    .copied()
                    .unwrap_or(f64::NAN);
                if a.is_finite() && b.is_finite() {
                    max = max.max((a - b).abs());
                    n += 1
                } else if a.is_finite() != b.is_finite() {
                    missing += 1
                }
            }
            report[col] = json!({"n":n,"max_absolute_error":max,"missing_mismatches":missing});
        }
    }
    Ok(report)
}

/// Remove the reference-period linear trend in addition to monthly climatology,
/// then standardize by the detrended 1981–2010 sample SD (appendix comparison only).
pub fn anomaly_detrended(s: &Monthly) -> Monthly {
    let a = anomaly(s);
    let train: Vec<_> = a.range(1981 * 12..2011 * 12).collect();
    let t: Vec<_> = train.iter().map(|(k, _)| **k as f64 / 12.).collect();
    let y: Vec<_> = train.iter().map(|(_, v)| **v).collect();
    let (intercept, slope) = stats::line(&t, &y);
    let detrended: Monthly = a
        .iter()
        .map(|(k, v)| (*k, v - intercept - slope * *k as f64 / 12.))
        .collect();
    let sd = stats::sd(
        &detrended
            .range(1981 * 12..2011 * 12)
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
    );
    detrended.iter().map(|(k, v)| (*k, v / sd)).collect()
}

/// Compute the float32 cosine latitude weight using NumPy's SIMD Cody–Waite polynomial.
/// Explicit fused operations make the packed-grid reduction independent of host vector width.
pub fn numpy_latitude_weight(latitude: f32) -> f32 {
    let x = latitude.to_radians();
    let q = f32::from_bits(0x3f22f983).mul_add(x, 12582912.) - 12582912.;
    let r = f32::from_bits(0xbfc90fd8).mul_add(q, x);
    let r = f32::from_bits(0xb4a8885a).mul_add(q, r);
    let r = f32::from_bits(0xa7c234c4).mul_add(q, r);
    let r2 = r * r;
    let c = f32::from_bits(0x37cc730b).mul_add(r2, f32::from_bits(0xbab6036e));
    let c = c.mul_add(r2, f32::from_bits(0x3d2aaa9e));
    let c = c.mul_add(r2, -0.5);
    let c = c.mul_add(r2, 1.);
    let s = f32::from_bits(0x363e9dde).mul_add(r2, f32::from_bits(0xb95035dd));
    let s = s.mul_add(r2, f32::from_bits(0x3c0888cd));
    let s = s.mul_add(r2, f32::from_bits(0xbe2aaaab));
    let s = s.mul_add(r2, 0.);
    let s = r.mul_add(s, r);
    let quadrant = q as i32 + 1;
    let v = if quadrant & 1 == 0 { s } else { c };
    if quadrant & 2 == 2 {
        -v
    } else {
        v
    }
}
