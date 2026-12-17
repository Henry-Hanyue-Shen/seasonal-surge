//! Sensitivity analyses, chronological selection, NB outlooks and RPS hindcasts.
use crate::{
    analysis as a, bootstrap, glm,
    hindcast::{self as h, Frame},
    io, negbin, predictors as p, rps, stats,
    targets::{self, Series, Targets},
};
use anyhow::Result;
use rand::SeedableRng;
use rand_pcg::Pcg64;
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};
/// Threshold, influence, episode-removal and nested month-choice checks from v3b.
pub fn v3b(t: &Targets, giss: &p::Monthly) -> Result<Value> {
    let y = &t.series["surge7"];
    let xj = p::month(giss, 6);
    let d = h::complete(&h::frame(y, &[("x", &xj)]), &["t", "x"]);
    let mut o = json!({"loo_fixed_june":h::loo(&d,&["t","x"])?,"nested_apr_oct":h::nested(y,giss,&(4..=10).collect::<Vec<_>>())?,"nested_apr_jun":h::nested(y,giss,&[4,5,6])?});
    let train: Vec<_> = targets::indices(
        &t.daily,
        targets::date(1981, 1, 1),
        targets::date(2010, 12, 31),
    )
    .iter()
    .map(|i| t.dm[*i] - t.bg365[*i])
    .collect();
    let th = if t.thr == 0.3 {
        vec![0.25, 0.3, 0.35, 0.4]
    } else {
        vec![
            stats::quantile(&train, 0.97),
            stats::quantile(&train, 0.98),
            stats::quantile(&train, 0.99),
        ]
    };
    let mut rows = vec![];
    for thr in th {
        let y = targets::counts(t, thr);
        let f = h::frame(&y, &[("x", &xj)]);
        let mut row = h::rr(&f, &["t", "x"], "x")?;
        row["thr_m"] = json!(thr);
        row["mean"] = json!(stats::mean(&y.values().copied().collect::<Vec<_>>()));
        row["loo_skill"] = h::loo(&f, &["t", "x"])?["skill"].clone();
        rows.push(row);
    }
    o["thresholds"] = json!(rows);
    let en: Vec<_> = d
        .iter()
        .filter(|(_, r)| r["x"] >= 1.)
        .map(|(s, _)| *s)
        .collect();
    let ln: Vec<_> = d
        .iter()
        .filter(|(_, r)| r["x"] <= -1.)
        .map(|(s, _)| *s)
        .collect();
    o["strong_el_nino"] = json!(en
        .iter()
        .map(|s| (s.to_string(), d[s]["y"]))
        .collect::<BTreeMap<_, _>>());
    o["n_strong_la_nina"] = json!(ln.len());
    for (key, drop) in [("drop_strong_el_nino", &en), ("drop_strong_la_nina", &ln)] {
        let dd = d
            .iter()
            .filter(|(s, _)| !drop.contains(s))
            .map(|(s, r)| (*s, r.clone()))
            .collect();
        o[key] = h::rr(&dd, &["t", "x"], "x")?;
    }
    let mut drop1 = vec![];
    for s in d.keys() {
        let mut dd = d.clone();
        dd.remove(s);
        drop1.push(h::fit(&dd, &["t", "x"])?.beta[2].exp());
    }
    o["drop_one_rr_range"] = json!([
        drop1.iter().copied().fold(f64::INFINITY, f64::min),
        drop1.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    ]);
    let mut episodes = vec![];
    for s in en {
        let dd = d
            .iter()
            .filter(|(v, _)| (**v - s).abs() > 1)
            .map(|(s, r)| (*s, r.clone()))
            .collect();
        let rr = h::rr(&dd, &["t", "x"], "x")?;
        episodes.push(json!({"episode":s,"rr":rr["rr"],"p":rr["p"]}));
    }
    o["drop_episode"] = json!(episodes);
    Ok(o)
}
/// Level regression, causal counts, mediation, and circular hindcast intervals from v4.
#[allow(clippy::too_many_arguments)]
pub fn v4(
    site: &str,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
    hs: &Frame,
    w: Option<&Frame>,
    screen: &[Value],
    rng: &mut Pcg64,
) -> Result<Value> {
    let xj = p::month(giss, 6);
    let s = &raw["nino34_giss"];
    let mut anomaly = p::Monthly::new();
    for m in 0..12 {
        let mean = stats::mean(&(1981..=2010).map(|y| s[&(y * 12 + m)]).collect::<Vec<_>>());
        for (k, v) in s.iter().filter(|(k, _)| k.rem_euclid(12) == m) {
            anomaly.insert(*k, v - mean);
        }
    }
    let sd = stats::sd(
        &anomaly
            .range(1981 * 12..2011 * 12)
            .map(|(_, v)| *v)
            .collect::<Vec<_>>(),
    );
    let d = h::frame(&t.series["level"], &[("x", &xj)]);
    let f = h::ols(&d, &["t", "x"])?;
    let f0 = h::ols(&h::complete(&d, &["t", "x"]), &["t"])?;
    let (b, p, _) = f.coefficient(2);
    let mut out = json!({"site":site,"giss_sd_degC":sd,"giss_jun_2026_degC":anomaly[&(2026*12+5)],"level":{"slope_cm_per_sd":100.*b,"p":p,"partial_r2":(f0.deviance-f.deviance)/f0.deviance,"joint_r2":f.r2,"n":f.n},"screen_june":screen.iter().take(8).collect::<Vec<_>>(),"screen_june_n":screen.len()});
    let ca = targets::causal(t);
    let yc: Series = (1980..=2025)
        .map(|y| {
            (
                y,
                ca.get(&y)
                    .filter(|r| r.get("frac_valid").is_some_and(|v| *v >= 0.8))
                    .map(|r| r["days"])
                    .unwrap_or(f64::NAN),
            )
        })
        .collect();
    let dc = h::frame(&yc, &[("x", &xj)]);
    let mut c = h::rr(&dc, &["t", "x"], "x")?;
    c["mean"] = json!(stats::mean(&yc.values().copied().collect::<Vec<_>>()));
    c["loo_skill"] = h::evaluate(&dc, &["x"])?["loo_skill"].clone();
    let share: Vec<_> = ca
        .iter()
        .filter(|(s, r)| **s <= 2025 && r["frac_valid"] >= 0.8 && r["days"] > 0.)
        .map(|(_, r)| r["by_dec13"] / r["days"])
        .collect();
    c["share_by_dec13_median"] = json!(stats::quantile(&share, 0.5));
    c["nb"] = a::nb_section(&yc, &xj, xj[&2026], rng)?;
    out["causal"] = c;
    let hist: Vec<_> = ca
        .iter()
        .filter(|(s, r)| **s <= 2025 && r.get("frac_valid_dec13").is_some_and(|v| *v >= 0.8))
        .map(|(s, r)| (*s, r["by_dec13"]))
        .collect();
    let max = hist.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    let recent = t
        .daily
        .last()
        .filter(|r| r.date >= targets::date(2026, 12, 13))
        .and_then(|_| ca.get(&2026))
        .filter(|r| r.get("frac_valid_dec13").is_some_and(|v| *v >= 0.8))
        .map(|r| r["by_dec13"]);
    out["early_2026"] = json!({"days":recent,"n_hist":hist.len(),"n_greater":recent.map(|v|hist.iter().filter(|(_,h)|*h>v).count()),"n_equal":recent.map(|v|hist.iter().filter(|(_,h)|*h==v).count()),"hist_mean":stats::mean(&hist.iter().map(|(_,v)|*v).collect::<Vec<_>>()),"hist_max":max.1,"max_year":max.0,"expected_by_dec13_median":out["causal"]["nb"]["outlook_2026"]["median"].as_f64().unwrap()*out["causal"]["share_by_dec13_median"].as_f64().unwrap()});
    if let Some(w) = w {
        let ne = w.iter().map(|(s, r)| (*s, r["ne_days"])).collect();
        let lo = w.iter().map(|(s, r)| (*s, r["low_days"])).collect();
        let mut d = h::complete(
            &h::frame(
                &t.series["surge7"],
                &[
                    ("x", &xj),
                    ("lev", &t.series["level"]),
                    ("ne", &ne),
                    ("lo", &lo),
                ],
            ),
            &["t", "x", "lev", "ne", "lo"],
        );
        for key in ["lev", "ne", "lo"] {
            let v: Vec<_> = d.values().map(|r| r[key]).collect();
            let (m, s) = (stats::mean(&v), stats::sd(&v));
            for r in d.values_mut() {
                *r.get_mut(key).unwrap() = (r[key] - m) / s;
            }
        }
        out["mediation"] = json!({"n":d.len(),"base":h::rr(&d,&["t","x"],"x")?,"plus_atm":h::rr(&d,&["t","x","ne","lo"],"x")?,"plus_atm_level":h::rr(&d,&["t","x","ne","lo","lev"],"x")?,"ne_alone_rr":h::rr(&d,&["t","ne"],"ne")?});
    }
    let mut hc = json!({});
    for model in [
        "clim",
        "local_amj_level",
        "oni_amj",
        "ersst_jun",
        "giss_jun",
        "giss_selected",
    ] {
        if !hs.values().next().unwrap().contains_key(model) {
            continue;
        }
        let sc = h::score(hs, model, "trend", rng);
        let sc0 = h::score(hs, model, "clim", rng);
        hc[model] = json!({"n":sc["n"],"mae":sc["mae"],"gain_vs_trend":sc["gain"],"ci_vs_trend":sc["ci"],"gain_vs_clim":sc0["gain"],"ci_vs_clim":sc0["ci"]});
    }
    out["hindcast_circular"] = hc;
    Ok(out)
}
/// Joint coastal-level fits, their issue-date forecasts, and median benchmarks.
#[allow(clippy::too_many_arguments)]
pub fn v4b(
    site: &str,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
    hs: &Frame,
    jas: &[Value],
    june: &[Value],
    dest: &Path,
    rng: &mut Pcg64,
) -> Result<(Value, Value)> {
    let med = h::score(hs, "clim_median", "trend", rng);
    let gm = h::score(hs, "giss_jun", "clim_median", rng);
    let mut out = json!({"site":site,"screen_jas_oni":jas.iter().filter(|r|r["predictor"]=="oni").collect::<Vec<_>>(),"median_clim":{"mae":med["mae"],"gain_giss_vs_median":gm["gain"],"ci":gm["ci"],"wins_giss":gm["wins"],"gain_median_vs_trend":med["gain"],"n":med["n"]}});
    let mut cc = json!({"median_vs_trend":{"mae":med["mae"],"gain":med["gain"],"ci":med["ci"],"wins":med["wins"]},"june_screen":{"n":june.len(),"fdr_pass":june.iter().filter(|r|r["fdr10"]==true).count(),"confirmed":june.iter().filter(|r|r["confirmed"]==true).map(|r|r["predictor"].clone()).collect::<Vec<_>>(),"passed":june.iter().filter(|r|r["fdr10"]==true).map(|r|r["predictor"].clone()).collect::<Vec<_>>()}});
    if site == "new_york" {
        let xj = p::month(giss, 6);
        let mut res = json!({});
        for gauge in ["msl_sewells_point", "msl_atlantic_city"] {
            let m = p::month(&p::anomaly(&raw[gauge]), 6);
            let d = h::frame(&t.series["surge7"], &[("x", &xj), ("m", &m)]);
            let dd = h::complete(&d, &["t", "x", "m"]);
            let f = h::fit(&dd, &["t", "x", "m"])?;
            let (b, p, ci) = f.coefficient(3);
            let r = stats::correlation(
                &dd.values().map(|r| r["x"]).collect::<Vec<_>>(),
                &dd.values().map(|r| r["m"]).collect::<Vec<_>>(),
            )
            .0;
            let mut rec = json!({"corr_with_giss_jun":r,"alone":h::rr(&d,&["t","m"],"m")?,"joint_giss":h::rr(&d,&["t","x","m"],"x")?,"joint_msl_rr":b.exp(),"joint_msl_ci":[ci[0].exp(),ci[1].exp()],"joint_msl_p":p,"loo_giss":h::loo(&dd,&["t","x"])?,"loo_msl":h::loo(&dd,&["t","m"])?,"loo_both":h::loo(&dd,&["t","x","m"])?});
            let mut hh = hs.clone();
            for (s, r) in &mut hh {
                let tr: Frame = d.range(..=s - 2).map(|(s, r)| (*s, r.clone())).collect();
                let one = &d[s];
                r.insert("both".into(), h::predict(&tr, one, &["t", "x", "m"])?);
                r.insert("msl".into(), h::predict(&tr, one, &["t", "m"])?);
            }
            a::write_frame(
                &dest.join(format!("letter_v4b_hindcast_{gauge}.csv")),
                "season",
                &hh,
            )?;
            let score = h::score(&hh, "both", "trend", rng);
            let sg = h::score(&hh, "giss_m6", "trend", rng);
            let sm = h::score(&hh, "msl", "trend", rng);
            rec["hindcast"] = json!({"n":score["n"],"mae_trend":score["mae_ref"],"mae_giss":sg["mae"],"mae_msl":sm["mae"],"mae_both":score["mae"],"gain_both_vs_trend_ci":score["ci"],"wins_both":score["wins"]});
            cc[gauge] = json!({"n":score["n"],"skill_vs_trend":score["skill"],"mae":score["mae"],"gain":score["gain"]});
            res[gauge] = rec;
        }
        out["coastal_msl_june"] = res;
    }
    Ok((out, cc))
}
fn second_candidates(raw: &BTreeMap<String, p::Monthly>) -> BTreeMap<String, Series> {
    raw.iter()
        .filter(|(k, _)| {
            !matches!(k.as_str(), "oni" | "slp_iceland_power" | "slp_azores_power")
                && !k.contains("nino")
        })
        .map(|(k, v)| (k.clone(), p::month(&p::anomaly(v), 6)))
        .collect()
}
type Picks = BTreeMap<i32, String>;
/// Chronological selection, daily coverage, threshold training and nested-choice diagnostics.
#[allow(clippy::too_many_arguments)]
pub fn v7(
    processed: &Path,
    site: &str,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
    hs: &Frame,
    june: &[Value],
    dest: &Path,
    rng: &mut Pcg64,
) -> Result<(Value, Value, Option<Picks>)> {
    let y = &t.series["surge7"];
    let xj = p::month(giss, 6);
    let base = h::frame(y, &[("x", &xj)]);
    let mut out = json!({"thr":t.thr});
    let mut checks = json!({});
    let mut picks_out = None;
    if site == "new_york" {
        let candidates = second_candidates(raw);
        out["n_candidates"] = json!(candidates.len());
        let mut aa = json!({});
        for coastal in [false, true] {
            let label = if coastal { "coastal" } else { "all" };
            eprintln!("Chronological selection: {label}");
            let mut hc = hs.clone();
            let mut picks = Picks::new();
            for (s, r) in &mut hc {
                let tr: Frame = base.range(..=s - 2).map(|(s, r)| (*s, r.clone())).collect();
                let tr = h::complete(&tr, &["t", "x"]);
                let (best, _) = h::choose(&tr, &candidates, *s, coastal)?;
                let mut one = base[s].clone();
                let pred = if let Some(name) = &best {
                    let mut tr = tr.clone();
                    for (yr, row) in &mut tr {
                        row.insert("c".into(), candidates[name][yr]);
                    }
                    one.insert("c".into(), candidates[name][s]);
                    h::predict(&tr, &one, &["t", "x", "c"])?
                } else {
                    h::predict(&tr, &one, &["t", "x"])?
                };
                r.insert("chrono".into(), pred);
                picks.insert(*s, best.unwrap_or("none".into()));
            }
            let mut counts = BTreeMap::<String, usize>::new();
            for p in picks.values() {
                *counts.entry(p.clone()).or_default() += 1;
            }
            aa[label] = json!({"vs_trend":h::score(&hc,"chrono","trend",rng),"vs_nino_only":h::score(&hc,"chrono","giss_jun",rng),"vs_median":h::score(&hc,"chrono","clim_median",rng),"picks":picks,"pick_counts":counts});
            a::write_frame(
                &dest.join(format!("letter_v7_chrono_{label}.csv")),
                "season",
                &hc,
            )?;
            if !coastal {
                picks_out = Some(picks);
            }
        }
        aa["nino_vs_median"] = h::score(hs, "giss_jun", "clim_median", rng);
        aa["median_vs_trend"] = h::score(hs, "clim_median", "trend", rng);
        checks["chrono_vs_nino"] = aa["all"]["vs_nino_only"].clone();
        out["A"] = aa;
    }
    if site == "los_angeles" {
        let mut b = json!({"last_hourly":null,"2026":null,"monthly_check":{"status":"missing exact live input"}});
        for yy in [1997, 2026] {
            let prior: Vec<_> = targets::indices(
                &t.daily,
                targets::date(yy - 1, 10, 1),
                targets::date(yy, 9, 30),
            )
            .iter()
            .map(|i| t.dm[*i])
            .filter(|v| v.is_finite())
            .collect();
            let ix = targets::indices(
                &t.daily,
                targets::date(yy, 10, 1),
                targets::date(yy, 12, 13),
            );
            let bg = stats::mean(&prior);
            let vals: Vec<_> = ix
                .iter()
                .map(|i| t.dm[*i] - bg)
                .filter(|v| v.is_finite())
                .collect();
            let mut mm = BTreeMap::<String, Vec<f64>>::new();
            for i in &ix {
                let key = io::month_date(io::month_key(t.daily[*i].date)).to_string();
                mm.entry(key).or_default().push(t.dm[*i] - bg);
            }
            if t.daily
                .last()
                .is_some_and(|r| r.date < targets::date(yy, 12, 13))
            {
                let october: Vec<_> = ix
                    .iter()
                    .filter(|i| t.daily[**i].date <= targets::date(yy, 10, 31))
                    .map(|i| t.dm[*i] - bg)
                    .collect();
                b[yy.to_string()] = json!({"status":"incomplete observations through December 13", "prior_mean_m":bg,"prior_valid_days":prior.len(),"monthly_anomaly_m":{format!("{yy}-10-01"):stats::mean(&october)}});
                continue;
            }
            if yy == 2026 {
                b["last_hourly"] = json!(format!("{} 23:00:00", t.daily.last().unwrap().date));
            }
            b[yy.to_string()] = json!({"prior_mean_m":bg,"prior_valid_days":prior.len(),"window_days":ix.len(),"valid_days":vals.len(),"days_above_thr":vals.iter().filter(|v|**v>t.thr).count(),"anomaly_mean_m":stats::mean(&vals),"anomaly_min_m":vals.iter().copied().fold(f64::INFINITY,f64::min),"monthly_anomaly_m":mm.iter().map(|(k,v)|(k,stats::mean(v))).collect::<BTreeMap<_,_>>()});
        }
        let monthly_path = processed.join("los_angeles_monthly_sea_level.csv");
        if monthly_path.exists() {
            let mm = io::read_table(&monthly_path)?;
            let mut ntr = BTreeMap::<String, Vec<f64>>::new();
            for (row, value) in t.daily.iter().zip(&t.dm) {
                ntr.entry(io::month_date(io::month_key(row.date)).to_string())
                    .or_default()
                    .push(*value);
            }
            let monthly: BTreeMap<_, _> = ntr
                .iter()
                .map(|(k, v)| (k.clone(), stats::mean(v)))
                .collect();
            let noaa: BTreeMap<_, _> = mm.iter().map(|(k, v)| (k.clone(), v["MSL"])).collect();
            let difference = |series: &BTreeMap<String, f64>| -> Option<f64> {
                let average = |years: std::ops::RangeInclusive<i32>| -> Option<f64> {
                    let mut vals = vec![];
                    for yy in years {
                        for m in [10, 11] {
                            vals.push(*series.get(&format!("{yy}-{m:02}-01"))?);
                        }
                    }
                    Some(stats::mean(&vals))
                };
                Some(average(2026..=2026)? - average(2015..=2024)?)
            };
            b["monthly_check"] = json!({"noaa_msl_octnov2026_minus_2015_2024_m":difference(&noaa),"our_ntr_octnov2026_minus_2015_2024_m":difference(&monthly),"noaa_months":noaa.range("2026-06-01".to_string()..).collect::<BTreeMap<_,_>>()});
        }
        out["B"] = b;
        let mut dd = json!({});
        for (label, end) in [("1981_2010", 2010), ("1981_1994", 1994)] {
            let resid: Vec<_> = targets::indices(
                &t.daily,
                targets::date(1981, 1, 1),
                targets::date(end, 12, 31),
            )
            .iter()
            .map(|i| t.dm[*i] - t.bg365[*i])
            .collect();
            let thr = stats::quantile(&resid, 0.98);
            let yy = targets::counts(t, thr);
            let mut input: BTreeMap<_, _> = (4..=6)
                .map(|m| (format!("giss_m{m}"), p::month(giss, m)))
                .collect();
            input.insert("giss_jun".into(), xj.clone());
            let hh = h::issue(&yy, &input)?;
            let sc = h::score(&hh, "giss_jun", "trend", rng);
            dd[label] = json!({"thr_m":thr,"mean_days":stats::mean(&yy.values().copied().collect::<Vec<_>>()),"rr":h::rr(&h::frame(&yy,&[("x",&xj)]),&["t","x"],"x")?,"mae_trend":sc["mae_ref"],"mae_giss":sc["mae"],"gain":sc["gain"],"ci":sc["ci"],"n":sc["n"]});
        }
        out["D"] = dd;
        let mut fixed = json!({});
        for m in 4..=10 {
            fixed[m.to_string()] =
                h::loo(&h::frame(y, &[("x", &p::month(giss, m))]), &["t", "x"])?["skill"].clone();
        }
        let nested = h::nested(y, giss, &(4..=10).collect::<Vec<_>>())?;
        let xx = p::month(giss, 10);
        let d = h::complete(&h::frame(y, &[("x", &xx)]), &["t", "x"]);
        let mut total0 = 0.;
        let mut non = vec![];
        for fold in nested["folds"].as_array().unwrap() {
            let s = fold["season"].as_i64().unwrap() as i32;
            let mut tr = d.clone();
            tr.remove(&s);
            let row = &d[&s];
            let mu0 = h::predict(&tr, row, &["t"])?;
            total0 += glm::deviance(&[row["y"]], &[mu0]);
            if fold["chosen"] != 10 {
                let mu10 = h::predict(&tr, row, &["t", "x"])?;
                let mun = fold["prediction"].as_f64().unwrap();
                non.push(json!({"held_out":s,"y":row["y"],"chosen":fold["chosen"],"mu_nested":mun,"mu_oct":mu10,"dev_nested":glm::deviance(&[row["y"]],&[mun]),"dev_oct":glm::deviance(&[row["y"]],&[mu10])}));
            }
        }
        checks["nested"] = json!({"fixed_month_loo_skill":fixed,"nested_skill":nested["skill"],"oct_fixed_same_df":fixed["10"],"n":d.len(),"non_october_folds":non,"dev_trend_total":total0});
    }
    let mut cov = Series::new();
    let mut window_counts = vec![];
    let mut low_winters = vec![];
    for (s, _) in y.iter().filter(|(_, v)| v.is_finite()) {
        let ix = targets::indices(
            &t.daily,
            targets::date(*s, 10, 1),
            targets::date(*s + 1, 4, 30),
        );
        let valid = ix
            .iter()
            .filter(|i| t.dm[**i].is_finite() && t.bg365[**i].is_finite())
            .count();
        cov.insert(*s, valid as f64 / ix.len() as f64);
        let mut low = false;
        for i in ix {
            let n = t.dm[i.saturating_sub(182)..(i + 183).min(t.dm.len())]
                .iter()
                .filter(|v| v.is_finite())
                .count();
            window_counts.push(n);
            low |= n < 300;
        }
        if low {
            low_winters.push(*s)
        }
    }
    let d = h::complete(
        &h::frame(y, &[("x", &xj), ("cov", &cov)]),
        &["t", "x", "cov"],
    );
    let strict = d
        .iter()
        .filter(|(_, r)| r["cov"] >= 0.95)
        .map(|(s, r)| (*s, r.clone()))
        .collect();
    let (xx, yy) = h::arrays(&d, &["t", "x"]);
    let offset: Vec<_> = d.values().map(|r| r["cov"].ln()).collect();
    let f = glm::poisson(&xx, &yy, true, Some(&offset))?;
    let mut worst: Vec<_> = cov.iter().map(|(s, v)| (*s, *v)).collect();
    worst.sort_by(|a, b| a.1.total_cmp(&b.1));
    let cv: Vec<_> = cov.values().copied().collect();
    out["C"] = json!({"n":d.len(),"coverage_min":stats::quantile(&cv,0.),"coverage_median":stats::quantile(&cv,0.5),"n_below_95":cv.iter().filter(|v|**v<0.95).count(),"n_below_90":cv.iter().filter(|v|**v<0.9).count(),"worst":worst.iter().filter(|(_,v)|*v<=worst[3].1).map(|(s,v)|(s.to_string(),(v*1000.).round()/1000.)).collect::<BTreeMap<_,_>>(),"rr_main":h::rr(&d,&["t","x"],"x")?,"rr_cov95":h::rr(&strict,&["t","x"],"x")?,"rr_offset":{"rr":f.rr(2)["rr"],"ci":f.rr(2)["ci"]}});
    checks["coverage"] = json!({"min_valid_in_window":window_counts.iter().min(),"share_days_window_ge_330":window_counts.iter().filter(|n|**n>=330).count() as f64/window_counts.len() as f64,"share_days_window_ge_300":window_counts.iter().filter(|n|**n>=300).count() as f64/window_counts.len() as f64,"n_days":window_counts.len(),"winters_with_window_lt_300":low_winters});
    let fl = h::ols(&h::frame(&t.series["level"], &[("x", &xj)]), &["t", "x"])?;
    let (b, _, ci) = fl.coefficient(2);
    out["E_level_slope_cm"] = json!({"slope":100.*b,"ci":[100.*ci[0],100.*ci[1]],"n":fl.n});
    let rounded: Vec<_> = june
        .iter()
        .filter(|r| {
            let k = r["predictor"].as_str().unwrap();
            k.contains("nino") || k.contains("oni")
        })
        .map(|r| {
            let mut v = r.clone();
            for val in v.as_object_mut().unwrap().values_mut() {
                if let Some(f) = val.as_f64() {
                    if val.is_f64() {
                        *val = json!((f * 1e4).round() / 1e4)
                    }
                }
            }
            v
        })
        .collect();
    out["E_june_screen_enso"] = json!(rounded);
    Ok((out, checks, picks_out))
}
/// One/two-factor NB outlooks and the six regional DeGaetano predictor fits.
pub fn v5_v6(
    processed: &Path,
    dest: &Path,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
) -> Result<()> {
    let x = p::month(giss, 6);
    let m = p::month(&p::anomaly(&raw["msl_sewells_point"]), 6);
    let mut yy = t.series["surge7"].clone();
    yy.insert(2026, f64::NAN);
    let all = h::frame(&yy, &[("x", &x), ("m", &m)]);
    let hist = h::complete(&all, &["t", "x", "m"]);
    let tr: Frame = hist.range(..=2024).map(|(s, r)| (*s, r.clone())).collect();
    let row = &all[&2026];
    let (a0, b) = stats::line(
        &hist.values().map(|r| r["t"]).collect::<Vec<_>>(),
        &hist.values().map(|r| r["m"]).collect::<Vec<_>>(),
    );
    let res26 = row["m"] - a0 - b * row["t"];
    let mut out = json!({"june2026":{"giss_sd":row["x"],"msl_sd":row["m"],"msl_detrended_sd_units":res26,"msl_detrended_rank_from_top":hist.values().filter(|r|r["m"]-a0-b*r["t"]>res26).count()+1,"n_hist":hist.len(),"msl_max_seen":hist.values().map(|r|r["m"]).fold(f64::NEG_INFINITY,f64::max),"msl_min_seen":hist.values().map(|r|r["m"]).fold(f64::INFINITY,f64::min)},"train_years":[tr.keys().next(),tr.keys().last()]});
    let mut rng = Pcg64::seed_from_u64(20261215);
    for (name, cols) in [
        ("one_factor", vec!["t", "x"]),
        ("two_factor", vec!["t", "x", "m"]),
    ] {
        let mut o = a::nb_summary(&tr, &cols, row, &mut rng)?;
        let mut cover = 0;
        let mut loo_fits = negbin::PredictionFits::default();
        for (s, r) in &hist {
            let mut dd = hist.clone();
            dd.remove(s);
            let (xx, yy) = h::arrays(&dd, &cols);
            let f = negbin::fit(&xx, &yy)?;
            loo_fits.record(&f);
            let (dr, _, _) = f.draws(&mut rng, &h::design(r, &cols), 4000, None);
            cover += usize::from(
                stats::quantile(&dr, 0.1) <= r["y"] && r["y"] <= stats::quantile(&dr, 0.9),
            );
        }
        o["prediction_fits"]["loo_coverage"] = json!(loo_fits);
        o["loo_80pc_coverage_all_winters"] = json!(cover as f64 / hist.len() as f64);
        out[name] = o;
    }
    io::write_json(&dest.join("letter_v5.json"), &out)?;
    let dg = p::load(&processed.join("degaetano_monthly.csv"))?;
    let mut out = json!({});
    for boxname in ["gulf", "se_coast"] {
        for (win, months) in [
            ("jun", vec![6]),
            ("jja", vec![6, 7, 8]),
            ("jfm", vec![1, 2, 3]),
        ] {
            let s = &dg[boxname];
            let mut vals = Series::new();
            for y in 1980..=2025 {
                let v: Vec<_> = months
                    .iter()
                    .map(|m| s.get(&(y * 12 + m - 1)).copied().unwrap_or(f64::NAN))
                    .collect();
                vals.insert(
                    y,
                    if v.iter().all(|v| v.is_finite()) {
                        stats::mean(&v)
                    } else {
                        f64::NAN
                    },
                );
            }
            let train: Vec<_> = vals.range(1981..=2010).map(|(_, v)| *v).collect();
            let (mean, sd) = (stats::mean(&train), stats::sd(&train));
            for v in vals.values_mut() {
                *v = (*v - mean) / sd;
            }
            let d = h::complete(
                &h::frame(&t.series["surge7"], &[("x", &vals), ("nino", &x)]),
                &["t", "x", "nino"],
            );
            let mut rec = h::rr(&d, &["t", "x"], "x")?;
            let f = h::fit(&d, &["t", "x", "nino"])?;
            rec["loo_skill"] = h::loo(&d, &["t", "x"])?["skill"].clone();
            rec["r_with_june_nino"] = json!(
                stats::correlation(
                    &d.values().map(|r| r["x"]).collect::<Vec<_>>(),
                    &d.values().map(|r| r["nino"]).collect::<Vec<_>>()
                )
                .0
            );
            rec["joint_rr_x"] = json!(f.beta[2].exp());
            rec["joint_p_x"] = json!(f.coefficient(2).1);
            rec["joint_rr_nino"] = json!(f.beta[3].exp());
            rec["joint_p_nino"] = json!(f.coefficient(3).1);
            rec["joint_loo_skill"] = h::loo(&d, &["t", "x", "nino"])?["skill"].clone();
            rec["nino_alone_loo_skill_same_winters"] = h::loo(&d, &["t", "nino"])?["skill"].clone();
            out[format!("{boxname}_{win}")] = rec;
        }
    }
    io::write_json(&dest.join("letter_v6_degaetano.json"), &out)?;
    Ok(())
}
/// Select the second predictor at the July 2026 issue and form its NB outlook.
pub fn outlook_choice(
    dest: &Path,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
) -> Result<()> {
    let x = p::month(giss, 6);
    let base = h::frame(&t.series["surge7"], &[("x", &x)]);
    let base: Frame = base.range(..=2024).map(|(s, r)| (*s, r.clone())).collect();
    let candidates = second_candidates(raw);
    let mut rng = Pcg64::seed_from_u64(20261215);
    let mut out = json!({});
    for coastal in [false, true] {
        let (best, rank) = h::choose(&base, &candidates, 2026, coastal)?;
        let mut o =
            json!({"chosen":best,"top5_loo_dev_gain":rank.iter().take(5).collect::<Vec<_>>()});
        if let Some(best) = best {
            let mut d = base.clone();
            for (s, r) in &mut d {
                r.insert("m".into(), candidates[&best][s]);
            }
            let row = BTreeMap::from([
                ("t".into(), 26.),
                ("x".into(), x[&2026]),
                ("m".into(), candidates[&best][&2026]),
            ]);
            o["outlook"] = a::nb_summary(&d, &["t", "x", "m"], &row, &mut rng)?;
            o["june2026_value_sd"] = json!(row["m"]);
        }
        out[if coastal { "coastal" } else { "all" }] = o;
    }
    io::write_json(&dest.join("letter_v7b_outlook.json"), &out)
}
/// NB2 predictive RPS at each July issue, with the Poisson boundary rule and circular intervals.
pub fn rps_scores(
    site: &str,
    t: &Targets,
    raw: &BTreeMap<String, p::Monthly>,
    giss: &p::Monthly,
    hs: &Frame,
    picks: Option<&Picks>,
    dest: &Path,
) -> Result<Value> {
    const PREDICTIVE_DRAWS: usize = 20_000;
    let x = p::month(giss, 6);
    let base = h::frame(&t.series["surge7"], &[("x", &x)]);
    let c = second_candidates(raw);
    let mut rng = Pcg64::seed_from_u64(20261214);
    let mut boot = Pcg64::seed_from_u64(20261214);
    let mut hscore = Frame::new();
    let mut replicates = vec![Frame::new(); 24];
    let mut usage = negbin::PredictionFits::default();
    let mut boundary_flags = BTreeMap::new();
    let mut diagnostics = vec![];
    let mut boundaries = vec![];
    for s in hs.keys() {
        let tr: Frame = base
            .range(..=s - 2)
            .filter(|(_, r)| r["y"].is_finite())
            .map(|(s, r)| (*s, r.clone()))
            .collect();
        let one = base[s].clone();
        let max = tr
            .values()
            .map(|r| r["y"])
            .fold(f64::NEG_INFINITY, f64::max);
        let cap = Some(50. * (max + 1.));
        let (xx, yy) = h::arrays(&h::complete(&tr, &["t"]), &["t"]);
        let f = negbin::fit_bfgs(&xx, &yy)?;
        let bounds = negbin::tercile_bounds((f.beta[0] + f.beta[1] * one["t"]).exp(), f.alpha)?;
        let mut fitted = vec![("trend", f.clone(), h::design(&one, &["t"]))];
        let (dr0, _, _) = f.draws(&mut rng, &h::design(&one, &["t"]), PREDICTIVE_DRAWS, cap);

        let mut row = BTreeMap::from([
            ("obs".into(), one["y"]),
            ("terc_a".into(), bounds[0] as f64),
            ("terc_b".into(), bounds[1] as f64),
            ("trend_unit".into(), rps::unit(&dr0, one["y"])),
            ("trend_terc".into(), rps::tercile(&dr0, bounds, one["y"])),
            ("trend_mean".into(), stats::mean(&dr0)),
        ]);
        let mut models = vec![("nino", None)];
        if let Some(picks) = picks {
            models.push((
                "chrono",
                picks
                    .get(s)
                    .filter(|p| p.as_str() != "none")
                    .map(String::as_str),
            ));
            models.push(("sewells", Some("msl_sewells_point")));
        }
        for (model, choice) in models {
            let mut train = tr.clone();
            let mut one = one.clone();
            let mut cols = vec!["t", "x"];
            if let Some(choice) = choice {
                for (s, r) in &mut train {
                    r.insert("c".into(), c[choice][s]);
                }
                one.insert("c".into(), c[choice][s]);
                cols.push("c");
            }
            let train = h::complete(&train, &cols);
            let (xx, yy) = h::arrays(&train, &cols);
            let f = negbin::fit_bfgs(&xx, &yy)?;
            if f.is_boundary() {
                boundaries.push(json!({"site":site,"season":s,"model":model,"design":xx,"counts":yy,"beta":f.beta,"alpha":f.alpha,"min_eig_negH":f.min_eig_neg_hessian,"stable_min_eig_negH":f.min_eig_stable,"plug_in":f.uses_plugin(),"boundary":f.is_boundary()}));
            }
            fitted.push((model, f.clone(), h::design(&one, &cols)));
            let (dr, _, _) = f.draws(&mut rng, &h::design(&one, &cols), PREDICTIVE_DRAWS, cap);

            row.insert(format!("{model}_unit"), rps::unit(&dr, one["y"]));
            row.insert(format!("{model}_terc"), rps::tercile(&dr, bounds, one["y"]));
            row.insert(format!("{model}_mean"), stats::mean(&dr));
        }
        for (model, fit, _) in &fitted {
            usage.record(fit);
            boundary_flags.insert((*s, (*model).to_string()), fit.is_boundary());
            diagnostics.push(json!({"fit":format!("{site}/{s}/{model}"),"site":site,"season":s,"model":model,"n_train":fit.n,"alpha":fit.alpha,"converged":fit.converged,"method":"bfgs","min_eig_negH":fit.min_eig_neg_hessian,"stable_min_eig_negH":fit.min_eig_stable,"plug_in":fit.uses_plugin(),"boundary":fit.is_boundary(),"iterations":fit.iterations}));
        }
        for (rep, frame) in replicates.iter_mut().enumerate() {
            let mut diagnostic_rng = Pcg64::seed_from_u64(9061214 + rep as u64 * 10000 + *s as u64);
            let mut rec = BTreeMap::from([("obs".into(), one["y"])]);
            let d0 = fitted[0]
                .1
                .draws(&mut diagnostic_rng, &fitted[0].2, PREDICTIVE_DRAWS, cap)
                .0;
            for (name, fit, row) in &fitted {
                let draw = if *name == "trend" {
                    d0.clone()
                } else {
                    fit.draws(&mut diagnostic_rng, row, PREDICTIVE_DRAWS, cap).0
                };
                rec.insert(format!("{name}_unit"), rps::unit(&draw, one["y"]));
                rec.insert(
                    format!("{name}_terc"),
                    rps::tercile(&draw, bounds, one["y"]),
                );
                rec.insert(format!("{name}_mean"), stats::mean(&draw));
            }
            frame.insert(*s, rec);
        }
        hscore.insert(*s, row);
    }
    a::write_records(&dest.join("letter_v8_fit_diagnostics.csv"), &diagnostics)?;
    io::write_json(
        &dest.join("letter_v8_boundary_fits.json"),
        &json!(boundaries),
    )?;
    let mut mc = Frame::new();
    for (s, row) in &hscore {
        let mut rec = BTreeMap::new();
        for key in row
            .keys()
            .filter(|k| !matches!(k.as_str(), "obs" | "terc_a" | "terc_b"))
        {
            let vals: Vec<_> = replicates.iter().map(|f| f[s][key]).collect();
            rec.insert(key.clone(), 4.5 * 2_f64.sqrt() * stats::sd(&vals));
        }
        mc.insert(*s, rec);
    }
    a::write_frame(
        &dest.join(format!("letter_v8_mc_{site}.csv")),
        "season",
        &mc,
    )?;
    a::write_frame(
        &dest.join(format!("letter_v8_rps_{site}.csv")),
        "season",
        &hscore,
    )?;
    let models = if picks.is_some() {
        vec!["trend", "nino", "chrono", "sewells"]
    } else {
        vec!["trend", "nino"]
    };
    let path = dest.join(format!("letter_v8_rps_{site}.csv"));
    let mut reader = csv::Reader::from_path(&path)?;
    let mut headers = reader.headers()?.clone();
    if picks.is_some() {
        headers.push_field("pick");
    }
    for model in &models {
        headers.push_field(&format!("{model}_boundary"));
    }
    let records: Vec<_> = reader.records().collect::<std::result::Result<_, _>>()?;
    drop(reader);
    let mut writer = csv::Writer::from_path(&path)?;
    writer.write_record(&headers)?;
    for mut rec in records {
        let s: i32 = rec[0].parse()?;
        if let Some(picks) = picks {
            rec.push_field(&picks[&s]);
        }
        for model in &models {
            rec.push_field(if boundary_flags[&(s, model.to_string())] {
                "true"
            } else {
                "false"
            });
        }
        writer.write_record(&rec)?;
    }
    writer.flush()?;
    let mut out = json!({"n":hscore.len(),"fits":usage.fits,"boundary_fits":usage.boundary_fits,"plug_in_fallbacks":usage.plug_in_fallbacks,"predictive_draws":PREDICTIVE_DRAWS});
    let summary = rps_summary(&hscore, &models, &mut boot);
    for kind in ["unit", "terc"] {
        out[kind] = summary[kind].clone();
    }
    let replicate_summaries: Vec<_> = replicates
        .iter()
        .enumerate()
        .map(|(rep, frame)| {
            let mut rng = Pcg64::seed_from_u64(8061214 + rep as u64);
            rps_summary(frame, &models, &mut rng)
        })
        .collect();
    io::write_json(
        &dest.join("letter_v8_mc_replicates.json"),
        &json!({
            "replicates":24,"predictive_draws":PREDICTIVE_DRAWS,"summaries":replicate_summaries
        }),
    )?;
    io::write_json(
        &dest.join("letter_v8_mc_summary.json"),
        &mc_spread(&replicate_summaries, 4.5 * 2_f64.sqrt()),
    )?;
    io::write_json(
        &dest.join("letter_v8_mc_sd.json"),
        &mc_spread(&replicate_summaries, 1.),
    )?;
    Ok(out)
}

// Recompute summary scores and bootstrap endpoints for both production and calibration runs.
fn rps_summary(scores: &Frame, models: &[&str], boot: &mut Pcg64) -> Value {
    let mut out = json!({});
    for kind in ["unit", "terc"] {
        let mut o = json!({});
        for model in models {
            let m: Vec<_> = scores
                .values()
                .map(|r| r[&format!("{model}_{kind}")])
                .collect();
            let mut rec = json!({"mean_rps":stats::mean(&m)});
            if *model != "trend" {
                let refs = if matches!(*model, "chrono" | "sewells") {
                    vec!["trend", "nino"]
                } else {
                    vec!["trend"]
                };
                for reference in refs {
                    let b: Vec<_> = scores
                        .values()
                        .map(|r| r[&format!("{reference}_{kind}")])
                        .collect();
                    let diff: Vec<_> = b.iter().zip(&m).map(|(a, b)| a - b).collect();
                    rec[format!("vs_{reference}")] = json!({"rpss":1.-stats::mean(&m)/stats::mean(&b),"mean_diff":stats::mean(&diff),"ci":bootstrap::interval(boot,&diff),"wins":diff.iter().filter(|v|**v>0.).count()});
                }
            }
            o[*model] = rec;
        }
        out[kind] = o;
    }
    out
}
// Scale the sample SD of every numeric summary leaf, for reporting and two-run envelopes.
fn mc_spread(values: &[Value], factor: f64) -> Value {
    match &values[0] {
        Value::Object(first) => Value::Object(
            first
                .keys()
                .map(|key| {
                    let children: Vec<_> = values.iter().map(|v| v[key].clone()).collect();
                    (key.clone(), mc_spread(&children, factor))
                })
                .collect(),
        ),
        Value::Array(first) => Value::Array(
            (0..first.len())
                .map(|j| {
                    let children: Vec<_> = values.iter().map(|v| v[j].clone()).collect();
                    mc_spread(&children, factor)
                })
                .collect(),
        ),
        _ => {
            let numbers: Vec<_> = values.iter().map(|v| v.as_f64().unwrap()).collect();
            json!(factor * stats::sd(&numbers))
        }
    }
}
