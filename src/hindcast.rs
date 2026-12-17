//! Cross-validation and chronological, issue-date forecasts.
use crate::{bootstrap, glm, stats, targets::Series};
use anyhow::{bail, Result};
use rand_pcg::Pcg64;
use serde_json::{json, Value};
use std::collections::BTreeMap;
/// Model rows indexed by winter start year.
pub type Frame = BTreeMap<i32, BTreeMap<String, f64>>;
/// Create a frame with response y, trend s−2000 and aligned predictor columns.
pub fn frame(y: &Series, predictors: &[(&str, &Series)]) -> Frame {
    y.iter()
        .map(|(year, y)| {
            let mut row = BTreeMap::from([("y".into(), *y), ("t".into(), *year as f64 - 2000.)]);
            for (k, s) in predictors {
                row.insert((*k).into(), *s.get(year).unwrap_or(&f64::NAN));
            }
            (*year, row)
        })
        .collect()
}
/// Select complete observations for the specified columns and response.
pub fn complete(d: &Frame, cols: &[&str]) -> Frame {
    d.iter()
        .filter(|(_, r)| {
            r.get("y").is_some_and(|v| v.is_finite())
                && cols
                    .iter()
                    .all(|c| r.get(*c).is_some_and(|v| v.is_finite()))
        })
        .map(|(y, r)| (*y, r.clone()))
        .collect()
}
/// Design row with explicit intercept in front of the requested columns.
pub fn design(r: &BTreeMap<String, f64>, cols: &[&str]) -> Vec<f64> {
    std::iter::once(1.)
        .chain(cols.iter().map(|k| r[*k]))
        .collect()
}
/// Build the design and response vectors of a complete frame.
pub fn arrays(d: &Frame, cols: &[&str]) -> (Vec<Vec<f64>>, Vec<f64>) {
    (
        d.values().map(|r| design(r, cols)).collect(),
        d.values().map(|r| r["y"]).collect(),
    )
}
/// Fit quasi-Poisson after dropping rows missing a required predictor or target.
pub fn fit(d: &Frame, cols: &[&str]) -> Result<glm::Fit> {
    let d = complete(d, cols);
    let (x, y) = arrays(&d, cols);
    glm::poisson(&x, &y, true, None)
}
/// Fit OLS after dropping incomplete rows.
pub fn ols(d: &Frame, cols: &[&str]) -> Result<glm::Fit> {
    let d = complete(d, cols);
    let (x, y) = arrays(&d, cols);
    glm::ols(&x, &y)
}
/// Quasi-Poisson rate ratio and interval for a named predictor.
pub fn rr(d: &Frame, cols: &[&str], key: &str) -> Result<Value> {
    let j = cols
        .iter()
        .position(|c| *c == key)
        .ok_or_else(|| anyhow::anyhow!("missing coefficient"))?
        + 1;
    Ok(fit(d, cols)?.rr(j))
}
/// Predict a held-out row using the specified quasi-Poisson columns.
pub fn predict(d: &Frame, r: &BTreeMap<String, f64>, cols: &[&str]) -> Result<f64> {
    Ok(fit(d, cols)?.predict(&design(r, cols)))
}
/// Leave-one-winter-out means with all models fitted on the same complete winters.
pub fn loo_predictions(d: &Frame, cols: &[&str]) -> Result<Frame> {
    let d = complete(d, cols);
    let mut out = Frame::new();
    for (s, r) in &d {
        let mut tr = d.clone();
        tr.remove(s);
        let m = predict(&tr, r, cols)?;
        let b = predict(&tr, r, &["t"])?;
        out.insert(
            *s,
            BTreeMap::from([
                ("obs".into(), r["y"]),
                ("model".into(), m),
                ("trend".into(), b),
            ]),
        );
    }
    Ok(out)
}
/// Leave-one-winter-out deviance, for chronological selection on training data alone.
pub fn loo_dev(d: &Frame, cols: &[&str]) -> Result<f64> {
    let d = complete(d, cols);
    let mut sum = 0.;
    for (s, r) in &d {
        let mut tr = d.clone();
        tr.remove(s);
        sum += glm::deviance(&[r["y"]], &[predict(&tr, r, cols)?]);
    }
    Ok(sum)
}
/// Cross-validated deviance skill and absolute error against a trend-only fit.
pub fn loo(d: &Frame, cols: &[&str]) -> Result<Value> {
    let h = loo_predictions(d, cols)?;
    let y: Vec<_> = h.values().map(|r| r["obs"]).collect();
    let m: Vec<_> = h.values().map(|r| r["model"]).collect();
    let b: Vec<_> = h.values().map(|r| r["trend"]).collect();
    Ok(
        json!({"skill":1.-glm::deviance(&y,&m)/glm::deviance(&y,&b),"mae":stats::mean(&y.iter().zip(&m).map(|(a,b)|(a-b).abs()).collect::<Vec<_>>()),"mae_trend":stats::mean(&y.iter().zip(&b).map(|(a,b)|(a-b).abs()).collect::<Vec<_>>()),"n":y.len()}),
    )
}
/// Training (1981–2009), held-out (2010–2025), and all-winter LOO screen statistics.
pub fn evaluate(d: &Frame, cols: &[&str]) -> Result<Value> {
    let mut fullcols = vec!["t"];
    fullcols.extend_from_slice(cols);
    let d = complete(d, &fullcols);
    let tr: Frame = d.range(1981..=2009).map(|(s, r)| (*s, r.clone())).collect();
    let te: Frame = d.range(2010..=2025).map(|(s, r)| (*s, r.clone())).collect();
    if tr.len() < 15 || te.len() < 6 {
        bail!("insufficient screen coverage")
    };
    let f = fit(&tr, &fullcols)?;
    let b = fit(&tr, &["t"])?;
    let y: Vec<_> = te.values().map(|r| r["y"]).collect();
    let m: Vec<_> = te
        .values()
        .map(|r| f.predict(&design(r, &fullcols)))
        .collect();
    let m0: Vec<_> = te.values().map(|r| b.predict(&design(r, &["t"]))).collect();
    let all = fit(&d, &fullcols)?.rr(2);
    let train = f.rr(2);
    let lv = loo(&d, &fullcols)?;
    Ok(
        json!({"n_train":tr.len(),"n_test":te.len(),"n_all":d.len(),"rr_train":train["rr"],"rr_ci":train["ci"],"p_train":train["p"],"test_skill":1.-glm::deviance(&y,&m)/glm::deviance(&y,&m0),"loo_skill":lv["skill"],"rr_all":all["rr"],"rr_all_ci":all["ci"],"p_all":all["p"]}),
    )
}
/// Nested LOO chooses the smallest in-training deviance among candidate calendar months.
pub fn nested(y: &Series, monthly: &crate::predictors::Monthly, months: &[i32]) -> Result<Value> {
    let xs: Vec<_> = months
        .iter()
        .map(|m| crate::predictors::month(monthly, *m))
        .collect();
    let names: Vec<_> = months.iter().map(|m| format!("m{m}")).collect();
    let pred: Vec<_> = names
        .iter()
        .zip(&xs)
        .map(|(n, x)| (n.as_str(), x))
        .collect();
    let raw = frame(y, &pred);
    let mut cols = vec!["t"];
    cols.extend(names.iter().map(String::as_str));
    let d = complete(&raw, &cols);
    let mut chosen = BTreeMap::<String, usize>::new();
    let mut folds = vec![];
    let mut yy = vec![];
    let mut mm = vec![];
    let mut bb = vec![];
    for (s, r) in &d {
        let mut tr = d.clone();
        tr.remove(s);
        let mut best = (f64::INFINITY, 0);
        for (i, n) in names.iter().enumerate() {
            let f = fit(&tr, &["t", n])?;
            if f.deviance < best.0 {
                best = (f.deviance, i)
            }
        }
        let m = predict(&tr, r, &["t", &names[best.1]])?;
        let b = predict(&tr, r, &["t"])?;
        *chosen.entry(months[best.1].to_string()).or_default() += 1;
        folds.push(json!({"season":s,"chosen":months[best.1],"prediction":m}));
        yy.push(r["y"]);
        mm.push(m);
        bb.push(b);
    }
    Ok(
        json!({"skill":1.-glm::deviance(&yy,&mm)/glm::deviance(&yy,&bb),"mae":stats::mean(&yy.iter().zip(&mm).map(|(y,m)|(y-m).abs()).collect::<Vec<_>>()),"mae_trend":stats::mean(&yy.iter().zip(&bb).map(|(y,m)|(y-m).abs()).collect::<Vec<_>>()),"chosen":chosen,"n":d.len(),"folds":folds}),
    )
}
/// Fit each July forecast only on winters through s−2; select April/May/June within training.
pub fn issue(y: &Series, x: &BTreeMap<String, Series>) -> Result<Frame> {
    let names: Vec<_> = x.iter().map(|(n, s)| (n.as_str(), s)).collect();
    let d = frame(y, &names);
    let mut out = Frame::new();
    for s in 1995..=2025 {
        let Some(one) = d.get(&s).filter(|r| r["y"].is_finite()) else {
            continue;
        };
        let tr: Frame = d
            .range(..=s - 2)
            .filter(|(_, r)| r["y"].is_finite())
            .map(|(s, r)| (*s, r.clone()))
            .collect();
        let yy: Vec<_> = tr.values().map(|r| r["y"]).collect();
        let mut r = BTreeMap::from([
            ("obs".into(), one["y"]),
            ("n_train".into(), tr.len() as f64),
            ("clim".into(), stats::mean(&yy)),
            ("clim_median".into(), stats::quantile(&yy, 0.5)),
            ("trend".into(), predict(&tr, one, &["t"])?),
        ]);
        for name in x.keys() {
            let dd = complete(&tr, &["t", name]);
            let mu = if one[name].is_finite() && dd.len() >= 10 {
                predict(&dd, one, &["t", name])?
            } else {
                f64::NAN
            };
            r.insert(name.clone(), mu);
        }
        let mut best = (f64::INFINITY, 4);
        for m in 4..=6 {
            let name = format!("giss_m{m}");
            let f = fit(&tr, &["t", &name])?;
            if f.deviance < best.0 {
                best = (f.deviance, m)
            }
        }
        let name = format!("giss_m{}", best.1);
        r.insert("giss_selected".into(), predict(&tr, one, &["t", &name])?);
        r.insert("selected_month".into(), best.1 as f64);
        out.insert(s, r);
    }
    Ok(out)
}
/// Score a forecast relative to another forecast on their common winters.
pub fn score(h: &Frame, col: &str, reference: &str, rng: &mut Pcg64) -> Value {
    let rows: Vec<_> = h
        .values()
        .filter(|r| {
            r.get(col).is_some_and(|x| x.is_finite())
                && r.get(reference).is_some_and(|x| x.is_finite())
        })
        .collect();
    let y: Vec<_> = rows.iter().map(|r| r["obs"]).collect();
    let m: Vec<_> = rows.iter().map(|r| r[col]).collect();
    let b: Vec<_> = rows.iter().map(|r| r[reference]).collect();
    let e: Vec<_> = y.iter().zip(&m).map(|(a, b)| (a - b).abs()).collect();
    let e0: Vec<_> = y.iter().zip(&b).map(|(a, b)| (a - b).abs()).collect();
    let diff: Vec<_> = e0.iter().zip(&e).map(|(a, b)| a - b).collect();
    json!({"n":y.len(),"mae":stats::mean(&e),"mae_ref":stats::mean(&e0),"gain":stats::mean(&diff),"ci":bootstrap::interval(rng,&diff),"skill":1.-glm::deviance(&y,&m)/glm::deviance(&y,&b),"wins":diff.iter().filter(|x|**x>0.).count()})
}
/// Selected predictor and all candidates ranked by their training LOO deviance gain.
pub type Selection = (Option<String>, Vec<(String, f64)>);

/// Select a second predictor using only LOO deviance on the supplied training winters.
pub fn choose(
    base: &Frame,
    candidates: &BTreeMap<String, Series>,
    issue: i32,
    coastal: bool,
) -> Result<Selection> {
    let mut ranked = vec![];
    for (name, c) in candidates {
        if coastal && !name.starts_with("msl_") {
            continue;
        }
        if !c.get(&issue).is_some_and(|v| v.is_finite()) {
            continue;
        }
        let mut d = base.clone();
        for (s, r) in &mut d {
            r.insert("c".into(), *c.get(s).unwrap_or(&f64::NAN));
        }
        let d = complete(&d, &["t", "x", "c"]);
        if d.len() < 15 {
            continue;
        }
        let gain = loo_dev(&d, &["t", "x"])? - loo_dev(&d, &["t", "x", "c"])?;
        ranked.push((name.clone(), gain));
    }
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let best = ranked
        .first()
        .filter(|(_, g)| *g > 0.)
        .map(|(n, _)| n.clone());
    Ok((best, ranked))
}
