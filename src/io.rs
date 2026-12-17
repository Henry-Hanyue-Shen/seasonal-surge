//! Raw CO-OPS parsing and compact, portable CSV snapshots.
use anyhow::{Context, Result};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
/// A named numeric table indexed by dates or winter years.
pub type Table = BTreeMap<String, BTreeMap<String, f64>>;
/// Read a numeric CSV; blank numeric fields become NaN.
pub fn read_table(path: &Path) -> Result<Table> {
    let mut r = csv::Reader::from_path(path).with_context(|| path.display().to_string())?;
    let h = r.headers()?.clone();
    let mut out = Table::new();
    for row in r.records() {
        let row = row?;
        out.insert(
            row[0].to_string(),
            h.iter()
                .skip(1)
                .zip(row.iter().skip(1))
                .map(|(k, v)| (k.to_string(), v.parse().unwrap_or(f64::NAN)))
                .collect(),
        );
    }
    Ok(out)
}
/// Write an explicitly ordered numeric CSV, preserving missing values as blanks.
pub fn write_table(path: &Path, index: &str, cols: &[String], tab: &Table) -> Result<()> {
    let mut w = csv::Writer::from_path(path)?;
    let mut hdr = vec![index.to_string()];
    hdr.extend_from_slice(cols);
    w.write_record(hdr)?;
    for (k, r) in tab {
        let mut row = vec![k.clone()];
        row.extend(cols.iter().map(|c| {
            r.get(c)
                .filter(|v| v.is_finite())
                .map(f64::to_string)
                .unwrap_or_default()
        }));
        w.write_record(row)?;
    }
    w.flush()?;
    Ok(())
}
/// Write indented JSON to a file, creating its parent directory.
pub fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?
    }
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
/// Read an archived JSON document.
pub fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_reader(
        fs::File::open(path).with_context(|| path.display().to_string())?,
    )?)
}
/// One calendar day's unmasked non-tidal residual mean and valid hourly count.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Daily {
    pub date: NaiveDate,
    pub mean: f64,
    pub hours: usize,
}
/// Load a compact gauge CSV, retaining empty calendar days.
pub fn read_daily(path: &Path) -> Result<Vec<Daily>> {
    let t = read_table(path)?;
    t.iter()
        .map(|(d, r)| {
            Ok(Daily {
                date: NaiveDate::parse_from_str(d, "%Y-%m-%d")?,
                mean: r["mean_ntr_m"],
                hours: r["valid_hours"] as usize,
            })
        })
        .collect()
}
/// Parse a CO-OPS height/prediction response; duplicate timestamps keep their first value.
pub fn coops(path: &Path) -> Result<BTreeMap<NaiveDateTime, f64>> {
    let v = read_json(path)?;
    let mut out = BTreeMap::new();
    if let Some(a) = v["data"].as_array().or_else(|| v["predictions"].as_array()) {
        for r in a {
            if let (Some(t), Some(v)) = (r["t"].as_str(), r["v"].as_str()) {
                out.entry(NaiveDateTime::parse_from_str(t, "%Y-%m-%d %H:%M")?)
                    .or_insert(v.parse().unwrap_or(f64::NAN));
            }
        }
    }
    Ok(out)
}
fn file_for(
    source: &Path,
    st: &str,
    y: i32,
    product: &str,
    neighbor: bool,
) -> Option<std::path::PathBuf> {
    let name = format!("{st}_{product}_{y}.json");
    let dirs = if neighbor {
        vec!["data_raw/gauges", "gauge_cache"]
    } else if st == "9410660" {
        vec!["westcoast/data_raw"]
    } else if y == 2026 {
        vec!["gauge_cache", "data_raw"]
    } else {
        vec!["data_raw"]
    };
    dirs.iter()
        .map(|d| source.join(d).join(&name))
        .find(|p| p.exists())
}
/// Reconstruct a gauge's daily means from yearly observed and predicted hourly levels.
/// Neighbors preserve the earlier 1979 start and use their dedicated raw archive.
pub fn gauge_daily(source: &Path, live: &Path, st: &str, neighbor: bool) -> Result<Vec<Daily>> {
    let mut obs = BTreeMap::new();
    let mut pred = BTreeMap::new();
    for y in if neighbor { 1979..=2026 } else { 1980..=2026 } {
        for (product, store) in [("hourly_height", &mut obs), ("predictions", &mut pred)] {
            if let Some(p) = file_for(source, st, y, product, neighbor) {
                for (t, v) in coops(&p)? {
                    store.entry(t).or_insert(v);
                }
            }
        }
    }
    // Main-site analysis replaces the entire 2026 vintage, as letter_v3.hourly does.
    if !neighbor
        && live
            .join(format!("{st}_hourly_height_20260101_20261130.json"))
            .exists()
    {
        obs.retain(|t, _| t.year() < 2026);
        pred.retain(|t, _| t.year() < 2026);
    }
    let recent = live.join(format!("{st}_water_level_20261201_20261213.json"));
    if recent.exists() {
        use chrono::Timelike;
        for (t, v) in coops(&recent)? {
            if t.minute() == 0 {
                obs.insert(t, v);
            }
        }
    }
    let recent = live.join(format!("{st}_hourly_height_20260101_20261130.json"));
    if recent.exists() {
        obs.extend(coops(&recent)?)
    }
    let recent = live.join(format!("{st}_predictions_20260101_20261213.json"));
    if recent.exists() {
        pred.extend(coops(&recent)?)
    }
    let first = obs.keys().next().context("no gauge observations")?.date();
    let last = obs
        .keys()
        .last()
        .unwrap()
        .date()
        .min(NaiveDate::from_ymd_opt(2026, 12, 13).unwrap());
    let mut sums: BTreeMap<NaiveDate, (f64, usize)> = BTreeMap::new();
    for (t, v) in obs {
        let r = v - pred.get(&t).unwrap_or(&f64::NAN);
        if r.is_finite() {
            let entry = sums.entry(t.date()).or_default();
            entry.0 += r;
            entry.1 += 1;
        }
    }
    Ok((0..=(last - first).num_days())
        .map(|i| {
            let date = first + Duration::days(i);
            let (s, n) = sums.get(&date).copied().unwrap_or_default();
            Daily {
                date,
                mean: if n > 0 { s / n as f64 } else { f64::NAN },
                hours: n,
            }
        })
        .collect())
}
/// Build daily gauges and all predictor products, with raw-to-processed comparison statistics.
pub fn build(source: &Path, live: &Path, processed: &Path) -> Result<Value> {
    fs::create_dir_all(processed)?;
    let mut report = json!({});
    for (name, st, neighbor) in [
        ("new_york", "8518750", false),
        ("los_angeles", "9410660", false),
        ("the_battery", "8518750", true),
        ("sandy_hook", "8531680", true),
        ("kings_point", "8516945", true),
        ("montauk", "8510560", true),
        ("atlantic_city", "8534720", true),
        ("boston", "8443970", true),
        ("sewells_point", "8638610", true),
    ] {
        eprintln!("Building daily {name}");
        let d = gauge_daily(source, live, st, neighbor)?;
        let table = d
            .iter()
            .map(|r| {
                (
                    r.date.to_string(),
                    BTreeMap::from([
                        ("mean_ntr_m".into(), r.mean),
                        ("valid_hours".into(), r.hours as f64),
                    ]),
                )
            })
            .collect();
        write_table(
            &processed.join(format!("daily_{name}.csv")),
            "date",
            &["mean_ntr_m".into(), "valid_hours".into()],
            &table,
        )?;
        report[name] = json!({"days":d.len(),"hours":d.iter().map(|v|v.hours).sum::<usize>(),"last_day":d.last().unwrap().date.to_string()});
        if !neighbor {
            let path = source.join(if name == "new_york" {
                "data_processed/ntr_hourly.csv"
            } else {
                "westcoast/la/data_processed/ntr_hourly.csv"
            });
            if path.exists() {
                let mut r = csv::Reader::from_path(path)?;
                let ix = r.headers()?.iter().position(|s| s == "ntr_m").unwrap();
                let mut sums: BTreeMap<String, (f64, usize)> = BTreeMap::new();
                for row in r.records() {
                    let row = row?;
                    if let Ok(v) = row[ix].parse::<f64>() {
                        if v.is_finite() {
                            let en = sums.entry(row[0][..10].into()).or_default();
                            en.0 += v;
                            en.1 += 1
                        }
                    }
                }
                let mut max: f64 = 0.;
                let mut bad = 0;
                let mut n = 0;
                for row in &d {
                    if let Some((s, c)) = sums.get(&row.date.to_string()) {
                        max = max.max((s / *c as f64 - row.mean).abs());
                        if *c != row.hours {
                            bad += 1
                        }
                        n += 1;
                    }
                }
                report[name]["processed_check"] = json!({"days_compared":n,"maximum_daily_mean_error":max,"hour_count_mismatches":bad});
            }
        }
    }
    report["predictors"] = crate::predictors::build(source, processed)?;
    let monthly_check = live.join("9410660_monthly_mean_20151001_20261213.json");
    if monthly_check.exists() {
        let raw = read_json(&monthly_check)?;
        let mut tab = Table::new();
        if let Some(rows) = raw["data"].as_array() {
            for row in rows {
                let text = |key: &str| {
                    row[key]
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| row[key].to_string())
                };
                if let Ok(value) = text("MSL").parse::<f64>() {
                    let year: i32 = text("year").parse()?;
                    let month: u32 = text("month").parse()?;
                    let date =
                        NaiveDate::from_ymd_opt(year, month, 1).context("NOAA monthly date")?;
                    tab.insert(date.to_string(), BTreeMap::from([("MSL".into(), value)]));
                }
            }
        }
        write_table(
            &processed.join("los_angeles_monthly_sea_level.csv"),
            "date",
            &["MSL".into()],
            &tab,
        )?;
    }
    let full_ersst = live.join("ersst5.nino.mth.91-20.ascii");
    let pooled = crate::predictors::ersst_pooled(&full_ersst)?;
    let june: Table = (1980..=2026)
        .filter_map(|year| {
            pooled.get(&(year * 12 + 5)).map(|v| {
                (
                    format!("{year}-06-01"),
                    BTreeMap::from([("ersst_jun".into(), *v)]),
                )
            })
        })
        .collect();
    anyhow::ensure!(
        june.range("1980-06-01".to_string()..="2025-06-01".to_string())
            .count()
            == 46,
        "CPC input must contain June 1980–2025"
    );
    write_table(
        &processed.join("ersst_june.csv"),
        "date",
        &["ersst_jun".into()],
        &june,
    )?;
    report["ersst"] = json!({"raw_source":full_ersst,"analysis_snapshot":"ersst_june.csv",
        "june_values":june.len(),"baseline_months":360,
        "standardization":"CPC last ANOM column, pooled 1981–2010 mean and sample SD"});
    write_json(&processed.join("ersst_provenance.json"), &report["ersst"])?;
    // Remove superseded generated snapshots so an older recovered series cannot be mistaken for an input.
    for name in [
        "ersst_june_recovered.csv",
        "recovered_provenance.json",
        "ersst_monthly.csv",
        "ersst_monthly_downloaded.csv",
        "ersst_june_comparison.csv",
    ] {
        let old = processed.join(name);
        if old.exists() {
            fs::remove_file(old)?;
        }
    }
    if live.join("ACCESS_LOG.tsv").exists() {
        fs::copy(
            live.join("ACCESS_LOG.tsv"),
            processed.join("LIVE_ACCESS_LOG.tsv"),
        )?;
    }
    let land = source
        .parent()
        .unwrap_or(source)
        .join("deck_figs/land.json");
    if land.exists() {
        fs::copy(land, processed.join("land.json"))?;
    } else if source.join("land.json").exists() {
        fs::copy(source.join("land.json"), processed.join("land.json"))?;
    }
    write_json(&processed.join("build_report.json"), &report)?;
    Ok(report)
}
/// Calendar month integer YYYY*12 + month−1.
pub fn month_key(d: NaiveDate) -> i32 {
    d.year() * 12 + d.month0() as i32
}
/// First day of an integer calendar month.
pub fn month_date(k: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(k.div_euclid(12), k.rem_euclid(12) as u32 + 1, 1).unwrap()
}
