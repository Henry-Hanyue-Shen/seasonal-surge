//! Orchestration of the manuscript analysis; all fits consume the processed snapshot.
use crate::{
    bootstrap,
    hindcast::{self as h, Frame},
    io, negbin, predictors as p, stats,
    targets::{self, Series, Targets},
};
use anyhow::{Context, Result};
use rand::SeedableRng;
use rand_pcg::Pcg64;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
/// Export winter-indexed numeric rows to CSV with a stable column order.
pub fn write_frame(path: &Path, index: &str, f: &Frame) -> Result<()> {
    let cols: Vec<_> = f
        .values()
        .flat_map(|r| r.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let tab = f.iter().map(|(s, r)| (s.to_string(), r.clone())).collect();
    io::write_table(path, index, &cols, &tab)
}
/// Export screen records with their numeric and boolean fields intact.
pub fn write_records(path: &Path, rows: &[Value]) -> Result<()> {
    let cols: Vec<_> = rows
        .iter()
        .flat_map(|r| r.as_object().unwrap().keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut w = csv::Writer::from_path(path)?;
    w.write_record(&cols)?;
    for r in rows {
        w.write_record(cols.iter().map(|c| match &r[c] {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            v => v.to_string(),
        }))?;
    }
    w.flush()?;
    Ok(())
}
/// Screen June or July–September predictors, including BH decisions and held-out confirmation.
pub fn screen(
    y: &Series,
    raw: &BTreeMap<String, p::Monthly>,
    june: bool,
    standardized_oni: bool,
) -> Result<Vec<Value>> {
    let mut candidates = p::candidates(raw);
    if !standardized_oni {
        candidates.insert("oni".into(), p::end_dated(&raw["oni"]));
    }
    if !june {
        candidates.insert("nao_power".into(), p::nao_power(raw));
    }
    let mut rows = vec![];
    for (name, x) in candidates {
        let x = if june { p::month(&x, 6) } else { p::jas(&x) };
        let d = h::frame(y, &[("x", &x)]);
        if let Ok(mut r) = h::evaluate(&d, &["x"]) {
            r["predictor"] = json!(name);
            rows.push(r);
        }
    }
    if !june {
        let prev: Series = y
            .keys()
            .map(|s| (*s, *y.get(&(s - 1)).unwrap_or(&f64::NAN)))
            .collect();
        let vals: Vec<_> = prev.values().copied().collect();
        let (mean, sd) = (stats::mean(&vals), stats::sd(&vals));
        let prev = prev.iter().map(|(s, v)| (*s, (v - mean) / sd)).collect();
        if let Ok(mut r) = h::evaluate(&h::frame(y, &[("x", &prev)]), &["x"]) {
            r["predictor"] = json!("previous_winter_count");
            rows.push(r);
        }
    }
    let pv: Vec<_> = rows
        .iter()
        .map(|r| r["p_train"].as_f64().unwrap())
        .collect();
    let bh = crate::multiple_testing::bh(&pv, 0.1);
    for (r, pass) in rows.iter_mut().zip(bh) {
        r["fdr10"] = json!(pass);
        r["confirmed"] = json!(
            pass && r["test_skill"].as_f64().unwrap() > 0. && r["loo_skill"].as_f64().unwrap() > 0.
        );
    }
    rows.sort_by(|a, b| {
        a["p_train"]
            .as_f64()
            .unwrap()
            .total_cmp(&b["p_train"].as_f64().unwrap())
    });
    Ok(rows)
}
/// Negative-binomial outlook including asymptotic parameter uncertainty and LOO coverage.
pub fn nb_section(y: &Series, x: &Series, x26: f64, rng: &mut Pcg64) -> Result<Value> {
    let d = h::complete(&h::frame(y, &[("x", x)]), &["t", "x"]);
    let (xx, yy) = h::arrays(&d, &["t", "x"]);
    let f = negbin::fit(&xx, &yy)?;
    let coef = f.coefficient(2);
    let mut out = json!({"alpha":f.alpha,"rr":coef["rr"],"p":coef["p"],"n":d.len(),"parameters":f.beta,"covariance":f.cov.as_ref().map(|c| (0..c.nrows()).map(|i| (0..c.ncols()).map(|j|c[(i,j)]).collect::<Vec<_>>()).collect::<Vec<_>>())});
    let mut coverage = 0;
    let mut bins = [0; 5];
    let mut loo_fits = negbin::PredictionFits::default();
    let mut outlook_fits = negbin::PredictionFits::default();
    for (s, r) in &d {
        let mut tr = d.clone();
        tr.remove(s);
        let (x, y) = h::arrays(&tr, &["t", "x"]);
        let fit = negbin::fit(&x, &y)?;
        loo_fits.record(&fit);
        let (draws, _, _) = fit.draws(rng, &h::design(r, &["t", "x"]), 4000, None);
        let lo = stats::quantile(&draws, 0.1);
        let hi = stats::quantile(&draws, 0.9);
        coverage += usize::from(lo <= r["y"] && r["y"] <= hi);
        let pit = (draws.iter().filter(|x| **x < r["y"]).count() as f64
            + 0.5 * draws.iter().filter(|x| **x == r["y"]).count() as f64)
            / draws.len() as f64;
        bins[((pit * 5.).floor() as usize).min(4)] += 1;
    }
    out["loo_80pc_coverage"] = json!(coverage as f64 / d.len() as f64);
    out["pit_deciles"] = json!(bins);
    if x26.is_finite() {
        let dt: Frame = d.range(..=2024).map(|(s, r)| (*s, r.clone())).collect();
        let (x, y) = h::arrays(&dt, &["t", "x"]);
        let ft = negbin::fit(&x, &y)?;
        outlook_fits.record(&ft);
        let (dr, _, _) = ft.draws(rng, &[1., 26., x26], 20000, None);
        let (x0, y0) = h::arrays(&dt, &["t"]);
        let f0 = negbin::fit(&x0, &y0)?;
        let mu0 = (f0.beta[0] + 26. * f0.beta[1]).exp();
        let maxy = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        out["outlook_2026"] = json!({"x":x26,"x_max_seen":dt.values().map(|r|r["x"]).fold(f64::NEG_INFINITY,f64::max),"median":stats::quantile(&dr,0.5),"mean":stats::mean(&dr),"pi80":[stats::quantile(&dr,0.1),stats::quantile(&dr,0.9)],"pi95":[stats::quantile(&dr,0.025),stats::quantile(&dr,0.975)],"trend_only_mean":mu0,"p_above_trend_mean":dr.iter().filter(|v|**v>mu0).count() as f64/dr.len() as f64,"p_above_max_seen":dr.iter().filter(|v|**v>maxy).count() as f64/dr.len() as f64,"max_seen":maxy});
    }
    out["prediction_fits"] = json!({"loo_coverage":loo_fits,"outlook":outlook_fits});
    Ok(out)
}
/// Negative-binomial 40,000-draw outlook for a general model, on specified training winters.
pub fn nb_summary(
    d: &Frame,
    cols: &[&str],
    row: &BTreeMap<String, f64>,
    rng: &mut Pcg64,
) -> Result<Value> {
    let d = h::complete(d, cols);
    let (x, y) = h::arrays(&d, cols);
    let f = negbin::fit(&x, &y)?;
    let mut outlook_fits = negbin::PredictionFits::default();
    outlook_fits.record(&f);
    let (dr, mu, plug) = f.draws(rng, &h::design(row, cols), 40000, None);
    let (x0, y0) = h::arrays(&d, &["t"]);
    let f0 = negbin::fit(&x0, &y0)?;
    let m0 = (f0.beta[0] + f0.beta[1] * row["t"]).exp();
    let max = y.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let coeff: BTreeMap<_, _> = cols
        .iter()
        .enumerate()
        .map(|(j, k)| (*k, f.coefficient(j + 1)))
        .collect();
    Ok(
        json!({"coef":coeff,"alpha":f.alpha,"n":y.len(),"pred_mean":stats::mean(&dr),"pred_median":stats::quantile(&dr,0.5),"pi80":[stats::quantile(&dr,0.1),stats::quantile(&dr,0.9)],"pi95":[stats::quantile(&dr,0.025),stats::quantile(&dr,0.975)],"mu_median":stats::quantile(&mu,0.5),"trend_only_mean":m0,"p_above_trend_mean":dr.iter().filter(|v|**v>m0).count() as f64/dr.len() as f64,"p_above_max_seen":dr.iter().filter(|v|**v>max).count() as f64/dr.len() as f64,"max_seen":max,"loo_80pc_coverage_all_winters":null,"plug_in":plug,"prediction_fits":{"outlook":outlook_fits}}),
    )
}
fn nb_audit(results: &Path, rps: &Value) -> Result<()> {
    fn collect(v: &Value, path: &str, entries: &mut Vec<Value>) {
        if let Some(usage) = v.get("prediction_fits") {
            entries.push(json!({"output":path,"analyses":usage}));
        }
        if let Some(object) = v.as_object() {
            for (key, value) in object {
                if key != "prediction_fits" {
                    collect(value, &format!("{path}/{key}"), entries);
                }
            }
        }
    }
    let mut by_site = json!({});
    let mut details = vec![];
    for site in ["new_york", "los_angeles"] {
        let mut entries = vec![];
        for file in [
            "letter_v3.json",
            "letter_v4.json",
            "letter_v5.json",
            "letter_v7b_outlook.json",
        ] {
            let path = results.join(site).join(file);
            if path.exists() {
                collect(
                    &io::read_json(&path)?,
                    &format!("{site}/{file}#"),
                    &mut entries,
                );
            }
        }
        let mut usage = json!({"rps":{
            "fits":rps[site]["fits"],"boundary_fits":rps[site]["boundary_fits"],
            "plug_in_fallbacks":rps[site]["plug_in_fallbacks"]}});
        for category in ["loo_coverage", "outlook"] {
            let mut total = negbin::PredictionFits::default();
            for entry in &entries {
                if let Some(value) = entry["analyses"].get(category) {
                    let item: negbin::PredictionFits = serde_json::from_value(value.clone())?;
                    total.fits += item.fits;
                    total.boundary_fits += item.boundary_fits;
                    total.plug_in_fallbacks += item.plug_in_fallbacks;
                }
            }
            usage[category] = json!(total);
        }
        by_site[site] = usage;
        details.extend(entries);
    }
    io::write_json(
        &results.join("nb_boundary_summary.json"),
        &json!({
            "alpha_min":negbin::ALPHA_MIN,"by_site":by_site,"details":details,
            "counting":"One fit per predictive model/fold, excluding Monte Carlo calibration repeats and fits used only for point estimates."
        }),
    )
}
fn early(t: &Targets) -> Value {
    let mut out = json!({});
    let trailing = stats::rolling(&t.dm, 31, 20, false);
    for (label, thr) in [("surge_causal", t.thr), ("storm_30d", t.thr30)] {
        let mut series = Series::new();
        for y in 1980..=2026 {
            let ix = targets::indices(&t.daily, targets::date(y, 10, 1), targets::date(y, 12, 13));
            if ix.is_empty() {
                continue;
            }
            if y == 2026 && t.daily.last().unwrap().date < targets::date(2026, 12, 13) {
                continue;
            }
            let (valid, count) = if label == "surge_causal" {
                let prior: Vec<_> = targets::indices(
                    &t.daily,
                    targets::date(y - 1, 10, 1),
                    targets::date(y, 9, 30),
                )
                .iter()
                .map(|i| t.dm[*i])
                .filter(|v| v.is_finite())
                .collect();
                if prior.len() < 180 {
                    continue;
                }
                let bg = stats::mean(&prior);
                (
                    ix.iter().filter(|i| t.dm[**i].is_finite()).count(),
                    ix.iter().filter(|i| t.dm[**i] - bg > thr).count(),
                )
            } else {
                (
                    ix.iter()
                        .filter(|i| {
                            **i > 0 && t.dm[**i].is_finite() && trailing[**i - 1].is_finite()
                        })
                        .count(),
                    ix.iter()
                        .filter(|i| **i > 0 && t.dm[**i] - trailing[**i - 1] > thr)
                        .count(),
                )
            };
            if valid as f64 / ix.len() as f64 >= 0.8 {
                series.insert(y, count as f64);
            }
        }
        let hist: Vec<_> = series.range(..=2025).map(|(s, v)| (*s, *v)).collect();
        let mut ranked = hist.clone();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        let top: BTreeMap<_, _> = ranked.iter().take(5).copied().collect();
        let v = series.get(&2026).copied();
        out[label] = json!({"y2026":v,"hist_mean":stats::mean(&hist.iter().map(|(_,v)|*v).collect::<Vec<_>>()),"hist_max":ranked[0].1,"n_hist":hist.len(),"rank_2026":v.map(|v|hist.iter().filter(|(_,x)|*x>=v).count()+1),"hist_greater_2026":v.map(|v|hist.iter().filter(|(_,x)|*x>v).count()),"hist_equal_2026":v.map(|v|hist.iter().filter(|(_,x)|*x==v).count()),"top5":top,"series":series,"status_2026":if v.is_some(){"complete"}else{"missing 2026 observations in data/raw/live"}});
    }
    out
}
fn bridge(processed: &Path, xj: &Series) -> Result<(Value, Frame)> {
    let power = io::read_table(&processed.join("power_daily_nybight.csv"))?;
    let tr: Vec<_> = power
        .range("1981-01-01".to_string()..="2010-12-31".to_string())
        .map(|(_, r)| r)
        .collect();
    let ne90 = stats::quantile(
        &tr.iter()
            .map(|r| -(r["U10M"] + r["V10M"]) / 2_f64.sqrt())
            .collect::<Vec<_>>(),
        0.9,
    );
    let slp10 = stats::quantile(&tr.iter().map(|r| r["SLP"]).collect::<Vec<_>>(), 0.1);
    let mut w = Frame::new();
    for y in 1981..=2025 {
        let rows: Vec<_> = power
            .range(format!("{y}-10-01")..=format!("{}-04-30", y + 1))
            .map(|(_, r)| r)
            .collect();
        if rows.len() < 200 {
            continue;
        }
        let ne: Vec<_> = rows
            .iter()
            .map(|r| -(r["U10M"] + r["V10M"]) / 2_f64.sqrt())
            .collect();
        w.insert(
            y,
            BTreeMap::from([
                (
                    "ne_days".into(),
                    ne.iter().filter(|v| **v > ne90).count() as f64,
                ),
                (
                    "low_days".into(),
                    rows.iter().filter(|r| r["SLP"] < slp10).count() as f64,
                ),
                ("ne_mean".into(), stats::mean(&ne)),
            ]),
        );
    }
    let mut out = json!({"ne90_ms":ne90,"slp10_kpa":slp10,"n":w.len()});
    for k in ["ne_days", "low_days", "ne_mean"] {
        let y = w.iter().map(|(s, r)| (*s, r[k])).collect();
        let d = h::frame(&y, &[("x", xj)]);
        if k == "ne_mean" {
            let f = h::ols(&d, &["t", "x"])?;
            let (b, p, _) = f.coefficient(2);
            out["ne_mean_slope_ms_per_sd"] = json!({"b":b,"p":p})
        } else {
            out[k] = h::rr(&d, &["t", "x"], "x")?;
        }
    }
    Ok((out, w))
}
/// Recompute the manuscript chain and write JSON/CSV outputs for both sites.
pub fn run(processed: &Path, results: &Path) -> Result<()> {
    fs::create_dir_all(results)?;
    let raw = p::load(&processed.join("monthly.csv"))?;
    let giss = p::anomaly(&raw["nino34_giss"]);
    let oni = p::anomaly(&p::end_dated(&raw["oni"]));
    let ersst_path = processed.join("ersst_june.csv");
    let ersst = p::load(&ersst_path)?["ersst_jun"].clone();
    fs::copy(&ersst_path, results.join("ersst_june.csv"))?;
    let mut rng = Pcg64::seed_from_u64(20261214);
    let mut rng4 = Pcg64::seed_from_u64(20261214);
    let mut targets_all = BTreeMap::new();
    let mut v4c = json!({});
    let mut v7 = json!({});
    let mut v7c = json!({});
    let mut rps = json!({});
    for (site, fixed) in [("new_york", Some(0.3)), ("los_angeles", None)] {
        eprintln!("Analyzing {site}: targets, screens and hindcasts");
        let dest = results.join(site);
        fs::create_dir_all(&dest)?;
        let t = targets::build(
            io::read_daily(&processed.join(format!("daily_{site}.csv")))?,
            fixed,
        );
        let y = &t.series["surge7"];
        let xj = p::month(&giss, 6);
        let xoni = p::jas(&oni);
        let er = p::month(&ersst, 6);
        let mut seasons = Frame::new();
        for year in 1980..=2025 {
            let mut row = BTreeMap::new();
            for key in ["surge7", "surge6", "storm7", "event7", "level", "amj_level"] {
                row.insert(key.into(), t.series[key][&year]);
            }
            row.insert("giss_jun".into(), xj[&year]);
            row.insert("oni_jas".into(), xoni[&year]);
            row.insert("ersst_jun".into(), er[&year]);
            seasons.insert(year, row);
        }
        write_frame(&dest.join("letter_v3_seasons.csv"), "start_year", &seasons)?;
        let mut out = json!({"site":site,"thr":t.thr,"thr30":t.thr30,"rate":t.rate,"n_winters":{},"mean_days":{},"missing_surge7":y.iter().filter(|(_,v)|!v.is_finite()).map(|(s,_)|*s).collect::<Vec<_>>()});
        for key in ["surge7", "surge6", "storm7", "event7"] {
            let v: Vec<_> = t.series[key].values().copied().collect();
            out["n_winters"][key] = json!(v.iter().filter(|v| v.is_finite()).count());
            out["mean_days"][key] = json!(stats::mean(&v));
        }
        let mut dec = json!({});
        for target in ["surge7", "surge6", "storm7", "event7"] {
            let pred = [("giss_jun", &xj), ("oni_jas", &xoni), ("ersst_jun", &er)];
            for (name, x) in pred {
                dec[format!("{target}|{name}")] =
                    h::rr(&h::frame(&t.series[target], &[("x", x)]), &["t", "x"], "x")?;
            }
        }
        let level = &t.series["level"];
        let dl = h::frame(level, &[("x", &xj)]);
        let fl = h::ols(&dl, &["t", "x"])?;
        let (slope, pv, _) = fl.coefficient(2);
        dec["level|giss_jun"] = json!({"slope_m_per_sd":slope,"p":pv,"r2":fl.r2,"n":fl.n});
        let sd = stats::sd(&level.values().copied().collect::<Vec<_>>());
        let lev = level.iter().map(|(s, v)| (*s, v / sd)).collect();
        let dc = h::frame(y, &[("x", &xj), ("lev", &lev)]);
        dec["surge7|giss_jun + level"] = h::rr(&dc, &["t", "x", "lev"], "x")?;
        dec["surge7|level only (per SD of level)"] =
            h::rr(&h::frame(y, &[("x", &lev)]), &["t", "x"], "x")?;
        out["decomposition"] = dec;
        let screen0 = screen(y, &raw, false, false)?;
        write_records(&dest.join("letter_v3_screen.csv"), &screen0)?;
        out["screen_n"] = json!({"candidates":screen0.len(),"n_train":screen0[0]["n_train"],"n_test":screen0[0]["n_test"]});
        out["screen"] = json!(screen0);
        let screenjas = screen(y, &raw, false, true)?;
        write_records(&dest.join("letter_v4b_screen_jas.csv"), &screenjas)?;
        let screenj = screen(y, &raw, true, true)?;
        write_records(&dest.join("letter_v4_screen_june.csv"), &screenj)?;
        let mut curve = vec![];
        for (name, ser) in [("giss", &giss), ("oni_end", &oni)] {
            for m in 1..=12 {
                let mut ev = h::evaluate(&h::frame(y, &[("x", &p::month(ser, m))]), &["x"])?;
                ev["index"] = json!(name);
                ev["month"] = json!(m);
                curve.push(ev);
            }
        }
        out["lead_curve"] = json!(curve);
        out["giss_2026"] = json!({"jun_sd":xj[&2026],"max_jun_seen_sd":xj.range(..=2025).map(|(_,v)|*v).fold(f64::NEG_INFINITY,f64::max),"oni_end_jun_sd":p::month(&oni,6)[&2026]});
        let mut w = None;
        if site == "new_york" {
            let (b, ww) = bridge(processed, &xj)?;
            out["bridge"] = b;
            write_frame(&dest.join("letter_v3_bridge.csv"), "start_year", &ww)?;
            w = Some(ww);
        }
        let mut inputs: BTreeMap<String, Series> = (4..=6)
            .map(|m| (format!("giss_m{m}"), p::month(&giss, m)))
            .collect();
        inputs.insert("giss_jun".into(), xj.clone());
        inputs.insert("oni_amj".into(), p::month(&oni, 6));
        inputs.insert("local_amj_level".into(), t.series["amj_level"].clone());
        inputs.insert("ersst_jun".into(), er.clone());
        let mut hs = Frame::new();
        for key in ["surge7", "storm7"] {
            let h = h::issue(&t.series[key], &inputs)?;
            write_frame(
                &dest.join(format!("letter_v3_hindcast_{key}.csv")),
                "season",
                &h,
            )?;
            let mut summ = json!({});
            for model in h
                .values()
                .next()
                .context("no hindcasts")?
                .keys()
                .filter(|k| {
                    !matches!(
                        k.as_str(),
                        "obs" | "n_train" | "selected_month" | "clim_median"
                    )
                })
            {
                let sc = h::score(&h, model, "trend", &mut rng);
                let diff: Vec<_> = h
                    .values()
                    .filter(|r| r[model].is_finite())
                    .map(|r| (r["obs"] - r["trend"]).abs() - (r["obs"] - r[model]).abs())
                    .collect();
                summ[model] = json!({"n":sc["n"],"mae":sc["mae"],"mae_trend":sc["mae_ref"],"skill_vs_trend":sc["skill"],"mae_gain":sc["gain"],"mae_gain_ci":bootstrap::interval_with(&mut rng,&diff,3,4000,false),"wins":sc["wins"]});
            }
            let mut counts = BTreeMap::<String, usize>::new();
            for r in h.values() {
                *counts
                    .entry((r["selected_month"] as i32).to_string())
                    .or_default() += 1;
            }
            summ["selected_months"] = json!(counts);
            out[format!("hindcast_{key}")] = summ;
            if key == "surge7" {
                hs = h
            }
        }
        eprintln!("Analyzing {site}: NB outlook and robustness");
        out["nb_surge7_giss_jun"] = nb_section(y, &xj, xj[&2026], &mut rng)?;
        out["early_season"] = early(&t);
        io::write_json(&dest.join("letter_v3.json"), &out)?;
        let mut b = crate::robustness::v3b(&t, &giss)?;
        b["site"] = json!(site);
        io::write_json(&dest.join("letter_v3b.json"), &b)?;
        let v4 =
            crate::robustness::v4(site, &t, &raw, &giss, &hs, w.as_ref(), &screenj, &mut rng4)?;
        io::write_json(&dest.join("letter_v4.json"), &v4)?;
        let adj = h::complete(&dl, &["t", "x"]);
        let adj: Frame = adj
            .iter()
            .map(|(s, r)| {
                (
                    *s,
                    BTreeMap::from([
                        ("x".into(), r["x"]),
                        (
                            "level_adj_cm".into(),
                            100. * (r["y"] - fl.beta[0] - fl.beta[1] * r["t"]),
                        ),
                    ]),
                )
            })
            .collect();
        write_frame(&dest.join("letter_v4_level_adj.csv"), "start_year", &adj)?;
        let (bb, cc) = crate::robustness::v4b(
            site, &t, &raw, &giss, &hs, &screenjas, &screenj, &dest, &mut rng4,
        )?;
        io::write_json(&dest.join("letter_v4b.json"), &bb)?;
        v4c[site] = cc;
        let (rev, checks, picks) = crate::robustness::v7(
            processed, site, &t, &raw, &giss, &hs, &screenj, &dest, &mut rng4,
        )?;
        v7[site] = rev;
        v7c[site] = checks;
        if site == "new_york" {
            crate::robustness::v5_v6(processed, &dest, &t, &raw, &giss)?;
            crate::robustness::outlook_choice(&dest, &t, &raw, &giss)?;
        }
        rps[site] =
            crate::robustness::rps_scores(site, &t, &raw, &giss, &hs, picks.as_ref(), &dest)?;
        targets_all.insert(site.to_string(), t);
    }
    io::write_json(&results.join("letter_v4c.json"), &v4c)?;
    io::write_json(&results.join("letter_v7_review.json"), &v7)?;
    io::write_json(&results.join("letter_v7c_checks.json"), &v7c)?;
    io::write_json(&results.join("letter_v8_rps.json"), &rps)?;
    nb_audit(results, &rps)?;
    let mut rps_mc = json!({});
    let mut rps_sd = json!({});
    for site in ["new_york", "los_angeles"] {
        rps_mc[site] = io::read_json(&results.join(site).join("letter_v8_mc_summary.json"))?;
        rps_sd[site] = io::read_json(&results.join(site).join("letter_v8_mc_sd.json"))?;
    }
    io::write_json(&results.join("letter_v8_mc.json"), &rps_mc)?;
    io::write_json(&results.join("letter_v8_mc_sd.json"), &rps_sd)?;
    let mut combined = csv::Writer::from_path(results.join("letter_v8_fallbacks.csv"))?;
    for (i, site) in ["new_york", "los_angeles"].iter().enumerate() {
        let mut source =
            csv::Reader::from_path(results.join(site).join("letter_v8_fit_diagnostics.csv"))?;
        if i == 0 {
            combined.write_record(source.headers()?)?;
        }
        for row in source.records() {
            combined.write_record(&row?)?;
        }
    }
    combined.flush()?;
    crate::gauges::run(processed, results, &raw)?;
    crate::maps::run(processed, results, &targets_all)?;
    let ny = io::read_json(&results.join("new_york/letter_v3.json"))?;
    let la = io::read_json(&results.join("los_angeles/letter_v3.json"))?;
    let ny4 = io::read_json(&results.join("new_york/letter_v4.json"))?;
    let ny5 = io::read_json(&results.join("new_york/letter_v5.json"))?;
    let ny_score = &v7["new_york"]["A"]["all"]["vs_trend"];
    let la_score = &la["hindcast_surge7"]["giss_jun"];
    let strict_la = targets::counts(&targets_all["los_angeles"], 0.3);
    let november_hours: usize = targets_all["new_york"]
        .daily
        .iter()
        .filter(|r| r.date >= targets::date(1997, 11, 1) && r.date <= targets::date(1997, 11, 30))
        .map(|r| r.hours)
        .sum();
    let pct = |v: &Value| 100. * v.as_f64().unwrap();
    let mut derived = json!({"ny_chrono_mae_reduction_percent":100.*ny_score["gain"].as_f64().unwrap()/ny_score["mae_ref"].as_f64().unwrap(),
    "la_nino_mae_reduction_percent":100.*la_score["mae_gain"].as_f64().unwrap()/la_score["mae_trend"].as_f64().unwrap(),
    "la_winters_exceeding_030m":strict_la.values().filter(|v|v.is_finite()&&**v>0.).count(),
    "ny_nov1997_valid_hours":november_hours,
    "ny_share_window_ge330_percent":pct(&v7c["new_york"]["coverage"]["share_days_window_ge_330"]),
    "ny_loo_coverage_percent":pct(&ny["nb_surge7_giss_jun"]["loo_80pc_coverage"]),
    "la_loo_coverage_percent":pct(&la["nb_surge7_giss_jun"]["loo_80pc_coverage"]),
    "ny_share_by_dec13_percent":pct(&ny4["causal"]["share_by_dec13_median"]),
    "ny_historic_sewells_june_above_2026":ny5["june2026"]["msl_detrended_rank_from_top"].as_u64().unwrap()-1,
    "giss_jun2026_detrended_sd":p::month(&p::anomaly_detrended(&raw["nino34_giss"]),6)[&2026],
    "ny_twofactor_p_above_trend_percent":pct(&ny5["two_factor"]["p_above_trend_mean"]),
    "ny_twofactor_coverage_percent":pct(&ny5["two_factor"]["loo_80pc_coverage_all_winters"]),
    "la_early_level_change_cm":v7["los_angeles"]["B"]["monthly_check"]["noaa_msl_octnov2026_minus_2015_2024_m"].as_f64().map(|v|100.*v),
    "ny_rps_fits":rps["new_york"]["n"].as_u64().unwrap()*4,
    "ny_nino_unit_rpss_percent":pct(&rps["new_york"]["unit"]["nino"]["vs_trend"]["rpss"]),
    "ny_chrono_unit_rpss_percent":pct(&rps["new_york"]["unit"]["chrono"]["vs_trend"]["rpss"]),
    "la_nino_unit_rpss_percent":pct(&rps["los_angeles"]["unit"]["nino"]["vs_trend"]["rpss"])});
    derived["ny_nino_mae_reduction_percent"] = json!(
        100. * ny["hindcast_surge7"]["giss_jun"]["mae_gain"]
            .as_f64()
            .unwrap()
            / ny["hindcast_surge7"]["giss_jun"]["mae_trend"]
                .as_f64()
                .unwrap()
    );
    derived["monthly_screen_candidates"] =
        json!(ny["screen_n"]["candidates"].as_u64().unwrap() - 1);
    derived["nonenso_june_candidates"] = json!(ny4["screen_june_n"].as_u64().unwrap() - 2);
    derived["ny_outlook_onefactor_ratio"] = json!(
        ny["nb_surge7_giss_jun"]["outlook_2026"]["median"]
            .as_f64()
            .unwrap()
            / ny["nb_surge7_giss_jun"]["outlook_2026"]["trend_only_mean"]
                .as_f64()
                .unwrap()
    );
    derived["ny_outlook_twofactor_ratio"] = json!(
        ny5["two_factor"]["pred_mean"].as_f64().unwrap()
            / ny5["two_factor"]["trend_only_mean"].as_f64().unwrap()
    );
    let later: Vec<_> = ny["lead_curve"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["index"] == "giss" && r["month"].as_u64().unwrap() >= 7)
        .map(|r| r["loo_skill"].as_f64().unwrap())
        .collect();
    derived["ny_later_month_skill_min"] =
        json!(later.iter().copied().fold(f64::INFINITY, f64::min));
    derived["ny_later_month_skill_max"] =
        json!(later.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    derived["chronological_selected_years"] = json!(v7["new_york"]["A"]["all"]["picks"]
        .as_object()
        .unwrap()
        .keys()
        .map(|k| (k.clone(), k.parse::<i32>().unwrap()))
        .collect::<BTreeMap<_, _>>());
    io::write_json(&results.join("paper_derived.json"), &derived)?;
    Ok(())
}
