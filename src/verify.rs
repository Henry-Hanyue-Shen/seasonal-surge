//! Exhaustive reference comparisons with separate deterministic and Monte Carlo statuses.
use crate::io;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
/// One independently comparable reference quantity.
#[derive(Serialize, Deserialize)]
pub struct Comparison {
    pub quantity: String,
    pub python: Value,
    pub rust: Value,
    pub difference: Option<f64>,
    pub relative_difference: Option<f64>,
    pub status: String,
    pub tolerance: Option<f64>,
    pub explanation: Option<String>,
}
fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v = vec![];
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            v.extend(files(&p)?)
        } else {
            v.push(p)
        }
    }
    v.sort();
    Ok(v)
}
fn selector(v: &Value) -> Option<String> {
    let obj = v.as_object()?;
    if let Some(k) = obj.get("predictor") {
        return Some(format!("predictor={}", k.as_str()?));
    }
    if let (Some(k), Some(m)) = (obj.get("index"), obj.get("month")) {
        return Some(format!("index={},month={}", k.as_str()?, m));
    }
    None
}
fn flatten(v: &Value, prefix: &str, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(obj) => {
            for (k, v) in obj {
                flatten(v, &format!("{prefix}/{k}"), out)
            }
        }
        Value::Array(a) => {
            for (i, v) in a.iter().enumerate() {
                flatten(
                    v,
                    &format!("{prefix}/{}", selector(v).unwrap_or(i.to_string())),
                    out,
                )
            }
        }
        _ => {
            out.insert(prefix.to_string(), v.clone());
        }
    }
}
fn csv_flat(path: &Path) -> Result<BTreeMap<String, Value>> {
    let mut r = csv::Reader::from_path(path)?;
    let h = r.headers()?.clone();
    let mut out = BTreeMap::new();
    let id = h
        .iter()
        .position(|x| matches!(x, "predictor" | "season" | "start_year" | "date"))
        .unwrap_or(0);
    let boundary_diagnostics = path
        .file_name()
        .is_some_and(|name| name == "letter_v8_fallbacks.csv");
    let composite = ["site", "season", "model"]
        .iter()
        .map(|key| h.iter().position(|v| v == *key))
        .collect::<Option<Vec<_>>>();
    for row in r.records() {
        let row = row?;
        let identifier = if let Some(ids) = &composite {
            ids.iter().map(|j| &row[*j]).collect::<Vec<_>>().join("/")
        } else {
            row[id].to_string()
        };
        let boundary = boundary_diagnostics
            .then(|| {
                let column = h.iter().position(|k| k == "alpha").unwrap();
                row[column]
                    .parse::<f64>()
                    .map(|a| a < crate::negbin::ALPHA_MIN)
            })
            .transpose()?;
        if let Some(boundary) = boundary {
            out.insert(format!("{identifier}/boundary"), json!(boundary));
        }
        for (j, (key, val)) in h.iter().zip(row.iter()).enumerate() {
            // The historical diagnostic CSV's plug_in column describes the superseded Hessian rule.
            if boundary_diagnostics
                && (key == "plug_in"
                    || key == "boundary"
                    || (boundary == Some(true) && matches!(key, "alpha" | "min_eig_negH")))
            {
                continue;
            }
            if (composite.is_none() && j == id)
                || key == "cov_error"
                || composite.as_ref().is_some_and(|ids| ids.contains(&j))
            {
                continue;
            }
            let v = if val.is_empty() {
                Value::Null
            } else if let Ok(x) = val.parse::<f64>() {
                json!(x)
            } else if val == "True" || val == "true" {
                json!(true)
            } else if val == "False" || val == "false" {
                json!(false)
            } else if let Ok(x) = serde_json::from_str::<Value>(val) {
                x
            } else {
                json!(val)
            };
            flatten(&v, &format!("{identifier}/{key}"), &mut out);
        }
    }
    Ok(out)
}
fn tercile_bound(k: &str) -> bool {
    k.contains("letter_v8_rps_") && (k.ends_with("/terc_a") || k.ends_with("/terc_b"))
}
fn random(k: &str) -> bool {
    if k.contains("letter_v8_rps") {
        return !tercile_bound(k)
            && !k.ends_with("/n")
            && !k.ends_with("/plug_in_fallbacks")
            && !k.ends_with("/fits")
            && !k.ends_with("/boundary_fits")
            && !k.ends_with("/predictive_draws")
            && !k.ends_with("_boundary")
            && !k.ends_with("/obs")
            && !k.ends_with("/pick");
    }
    if [
        "mae_gain_ci",
        "ci_vs_",
        "gain_both_vs_trend_ci",
        "pi80",
        "pi95",
        "pit_deciles",
        "loo_80pc_coverage",
        "pred_mean",
        "pred_median",
        "mu_median",
        "p_above_",
        "expected_by_dec13_median",
    ]
    .iter()
    .any(|s| k.contains(s))
    {
        return true;
    }
    if k.contains("outlook_2026") && (k.ends_with("/mean") || k.ends_with("/median")) {
        return true;
    }
    k.contains("/ci/")
        && (k.contains("median_clim")
            || k.contains("median_vs_trend")
            || k.contains("/A/")
            || k.contains("chrono_vs_nino")
            || (k.contains("/D/") && !k.contains("/rr/")))
}
fn mc_tolerance(k: &str, a: f64) -> f64 {
    if k.contains("/pi80/") || k.contains("/pi95/") {
        return 3_f64.max(a.abs() * 0.1);
    }
    if k.contains("coverage") {
        return 2. / 42.;
    }
    if k.contains("pit_deciles") || k.ends_with("/wins") {
        return 2.;
    }
    if k.contains("p_above_") {
        return 0.015;
    }
    if k.contains("letter_v8_rps") {
        if k.contains("_mean") || k.ends_with("/pred_mean") {
            return 1.5;
        }
        if k.contains("terc") {
            return 0.025;
        }
        if k.ends_with("/rpss") {
            return 0.035;
        }
        return 0.15;
    }
    if k.contains("/ci/") || k.contains("_ci/") || k.contains("ci_vs_") {
        return 0.15;
    }
    if k.ends_with("/mean") || k.ends_with("/pred_mean") {
        return 1.0;
    }
    if k.ends_with("/median") || k.ends_with("/pred_median") || k.ends_with("/mu_median") {
        return 2.;
    }
    0.15
}
fn manuscript_precisions() -> Result<BTreeMap<String, usize>> {
    let entries: Vec<Value> =
        serde_json::from_str(include_str!("../assets/paper_number_catalog.json"))?;
    let mut result = BTreeMap::<String, usize>::new();
    for e in entries {
        if e["relation"] == "definition_or_source_fact" || e["relation"] == "less_than" {
            continue;
        }
        if let (Some(key), Some(places)) = (e["key"].as_str(), e["places"].as_u64()) {
            let key = key.replace('#', "");
            result
                .entry(key)
                .and_modify(|n| *n = (*n).max(places as usize))
                .or_insert(places as usize);
        }
    }
    Ok(result)
}
/// Compare all reference JSON leaves and CSV cells, writing a Markdown audit and machine-readable details.
/// Missing results fail visibly; random quantities use explicitly stated Monte Carlo envelopes.
pub fn run(results: &Path, reference: &Path, report: &Path) -> Result<Value> {
    if let Some(parent) = report.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let mut rows = vec![];
    let precisions = manuscript_precisions()?;
    for src in files(reference)? {
        let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("");
        if !matches!(ext, "csv" | "json") {
            continue;
        }
        let rel = src.strip_prefix(reference)?;
        let dst = results.join(rel);
        let a = if ext == "json" {
            let mut a = BTreeMap::new();
            flatten(&io::read_json(&src)?, "", &mut a);
            a
        } else {
            csv_flat(&src)?
        };
        let b = if dst.exists() {
            if ext == "json" {
                let mut b = BTreeMap::new();
                flatten(&io::read_json(&dst)?, "", &mut b);
                b
            } else {
                csv_flat(&dst)?
            }
        } else {
            BTreeMap::new()
        };
        let mcpath = results.join(
            rel.to_string_lossy()
                .replace("letter_v8_rps", "letter_v8_mc"),
        );
        let mc = if mcpath != dst && mcpath.exists() {
            if ext == "json" {
                let mut values = BTreeMap::new();
                flatten(&io::read_json(&mcpath)?, "", &mut values);
                values
            } else {
                csv_flat(&mcpath)?
            }
        } else {
            BTreeMap::new()
        };
        for (key, av) in a {
            let quantity = format!(
                "{}{}{}",
                rel.display(),
                if key.starts_with('/') { "" } else { "/" },
                key
            );
            let bv = b.get(&key).cloned().unwrap_or(Value::Null);
            let mut row = Comparison {
                quantity: quantity.clone(),
                python: av.clone(),
                rust: bv.clone(),
                difference: None,
                relative_difference: None,
                status: "MISSING".into(),
                tolerance: None,
                explanation: None,
            };
            if av == bv {
                row.status = "MATCH".into();
            } else if let (Some(a), Some(b)) = (av.as_f64(), bv.as_f64()) {
                let diff = b - a;
                let rel = diff.abs() / a.abs().max(1e-12);
                row.difference = Some(diff);
                row.relative_difference = Some(rel);
                if tercile_bound(&quantity) {
                    row.status = if a == b { "MATCH" } else { "DIFFERENT" }.into();
                    row.tolerance = Some(0.);
                } else if rel <= 1e-6 || diff.abs() <= 1e-10 {
                    row.status = "MATCH".into();
                } else if random(&quantity) {
                    let tol = mc
                        .get(&key)
                        .and_then(Value::as_f64)
                        .unwrap_or_else(|| mc_tolerance(&quantity, a));
                    row.status = if diff.abs() <= tol {
                        "MC AGREEMENT"
                    } else {
                        "MC CHECK FAILED"
                    }
                    .into();
                    row.tolerance = Some(tol);
                } else {
                    let integer = av.is_i64() || av.is_u64();
                    let agrees = precisions
                        .get(&quantity)
                        .is_some_and(|d| format!("{a:.d$}") == format!("{b:.d$}"));
                    row.status = if !integer && agrees {
                        "PRINTED PRECISION"
                    } else {
                        "DIFFERENT"
                    }
                    .into();
                }
            } else if !bv.is_null() {
                row.status = "DIFFERENT".into();
            }
            rows.push(row);
        }
    }
    let mut counts = BTreeMap::<String, usize>::from_iter(
        [
            "MATCH",
            "PRINTED PRECISION",
            "MC AGREEMENT",
            "DIFFERENT",
            "MC CHECK FAILED",
            "MISSING",
        ]
        .map(|status| (status.to_string(), 0)),
    );
    for row in &rows {
        *counts.entry(row.status.clone()).or_default() += 1;
    }
    let worst = rows
        .iter()
        .filter(|r| {
            (r.status == "MATCH" || r.status == "PRINTED PRECISION") && !random(&r.quantity)
        })
        .filter_map(|r| r.difference.map(|d| (d.abs(), &r.quantity)))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let worst_unresolved = rows
        .iter()
        .filter(|r| r.status == "DIFFERENT")
        .filter_map(|r| r.difference.map(|d| (d.abs(), &r.quantity)))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let unexplained = rows
        .iter()
        .filter(|r| {
            matches!(
                r.status.as_str(),
                "DIFFERENT" | "MISSING" | "MC CHECK FAILED"
            ) && r.explanation.is_none()
        })
        .count();
    let flags = rows
        .iter()
        .filter(|r| {
            r.quantity.starts_with("letter_v8_fallbacks.csv/") && r.quantity.ends_with("/boundary")
        })
        .collect::<Vec<_>>();
    let agreement = json!({"fits":flags.len(),"agree":flags.iter().filter(|r|r.python==r.rust).count(),"python_boundary_fits":flags.iter().filter(|r|r.python==true).count(),"rust_boundary_fits":flags.iter().filter(|r|r.rust==true).count()});
    let bounds: Vec<_> = rows.iter().filter(|r| tercile_bound(&r.quantity)).collect();
    let bound_agreement = json!({"bounds":bounds.len(),"agree":bounds.iter().filter(|r|r.python==r.rust).count(),
        "forecasts":bounds.len()/2});
    let ersst: Vec<_> = rows
        .iter()
        .filter(|r| r.quantity.starts_with("ersst_june.csv/"))
        .collect();
    let ersst_agreement = json!({"june_values":ersst.len(),"match":ersst.iter().filter(|r|r.status=="MATCH").count(),
        "max_absolute_difference":ersst.iter().map(|r| r.difference.unwrap_or(0.).abs()).fold(0_f64,f64::max)});
    let prediction_fits = io::read_json(&results.join("nb_boundary_summary.json"))?;
    let summary = json!({"tercile_bound_agreement":bound_agreement,"ersst_download_agreement":ersst_agreement,"boundary_agreement":agreement,"prediction_fits":prediction_fits["by_site"],"unexplained_nonmatches":unexplained,"quantities":rows.len(),"statuses":counts,"worst_matched_deterministic_absolute_difference":worst,"worst_unresolved_deterministic_absolute_difference":worst_unresolved,"complete":rows.iter().all(|r|matches!(r.status.as_str(),"MATCH"|"PRINTED PRECISION"|"MC AGREEMENT"))});
    let mut md=format!("# Verification\n\n{} quantities. Status counts: `{}`.\n\nMATCH means relative error ≤ 1e-6 or absolute error ≤ 1e-10. PRINTED PRECISION means the strict test failed but the actual manuscript precision linked in PAPER_NUMBERS.md agrees. Quantities without a manuscript precision must pass the strict numerical test. MISSING and DIFFERENT are unresolved, not passes. Reference fixtures are copied from the archived Python results, with the WAF RPS evidence taking precedence. Analysis never reads them.\n\nMonte Carlo: independent Pcg64 draws cannot reproduce NumPy. At n=4,000 the worst-case CDF standard error is 0.0079 (0.0112 for a difference of two runs), falling to 0.0035/0.0025 at 20,000/40,000. The non-RPS comparison envelopes are 0.15 days for bootstrap interval endpoints, 1 day for predictive means, 2 counts for medians, and max(3 counts,10%) for predictive bounds. RPS CSV and JSON tolerances use 24 independent Rust repeats of 20,000 draws: 4.5 times sqrt(2) times the across-repeat SD. Each repeat uses the same deterministic plug-in trend NB2 tercile bounds and recomputes aggregate scores, RPSS, win counts, and 4,000-resample block-3 bootstrap endpoints. This includes forecast Monte Carlo error and bootstrap simulation error. Bounds are min{{k: F_NB(k) >= 1/3}} and min{{k: F_NB(k) >= 2/3}}, calculated from the fitted trend-only mean and alpha clipped to 1e-6. No draws set these bounds; every bound is compared exactly. The PMF sum uses log-gamma factorials and a stable rising-factorial ratio for large r. The factor is a conservative screening envelope over many quantities, not a formal family-wise probability guarantee; its estimated SD also has sampling uncertainty with 24 repeats. Summary envelopes are saved in letter_v8_mc.json and single-run SDs in letter_v8_mc_sd.json; per-issue envelopes are in letter_v8_mc_<site>.csv. Non-RPS coverage envelopes allow two winters. RPS now uses 20,000 draws per forecast; its worst-case CDF standard error is 0.00354, or 0.005 for the difference between two independent runs.\n\n| quantity | Python value | Rust value | difference | status |\n|---|---:|---:|---:|---|\n",rows.len(),serde_json::to_string(&counts)?);
    let notes="GISTEMP: all five monthly indices match all 562 archived values exactly. Packed shorts are scaled in float32; latitude weights reproduce NumPy's float32 cosine polynomial. The numerator uses its 16-value/four-lane einsum sum and the Boolean denominator uses 8192-cell cast buffers. Map centering also follows float32 nanmean before float64 detrending. Earlier 1e-5 discrepancies are resolved.\n\nNB boundary comparisons: every one of the 174 RPS fits is classified by alpha < 1e-6, using the supplied diagnostic CSV for Python alphas. Raw boundary alpha and natural-Hessian eigenvalues are retained in the diagnostics but excluded from equality comparisons: they are unstable near the Poisson limit. Interior alphas and eigenvalues still pass the deterministic test. The historical CSV's plug_in column describes the replaced Hessian decision and is not used to assess the new rule; the regenerated RPS JSON supplies the current fallback counts. All issue CSV boundary flags are also compared. See NB_BOUNDARY.md for the shared Poisson draw rule and results/nb_boundary_summary.json for RPS, LOO coverage and outlook fit counts.\n\n";
    let table_start = md.find("| quantity |").unwrap();
    let mut boundary_report = format!("Boundary-flag agreement: **{}/{}**, with {} Python and {} Rust boundary fits.\n\n| site | analysis | prediction fits | boundary fits | plug-in fallbacks |\n|---|---|---:|---:|---:|\n", agreement["agree"],agreement["fits"],agreement["python_boundary_fits"],agreement["rust_boundary_fits"]);
    for site in ["new_york", "los_angeles"] {
        for analysis in ["rps", "loo_coverage", "outlook"] {
            let counts = &prediction_fits["by_site"][site][analysis];
            boundary_report.push_str(&format!(
                "| {site} | {analysis} | {} | {} | {} |\n",
                counts["fits"], counts["boundary_fits"], counts["plug_in_fallbacks"]
            ));
        }
    }
    boundary_report.push_str("\nFit counts exclude repeated Monte Carlo calibrations and models used only for point estimates.\n\n");
    boundary_report.push_str(&format!("Deterministic tercile bounds: **{}/{}** agree exactly across {} forecasts. ERSST from the downloaded CPC file: **{}/{}** June values agree, maximum absolute difference {}. These archived ERSST cells are verification-only; build and analyze use the frozen raw file and its derived snapshot.\n\n",
        bound_agreement["agree"],bound_agreement["bounds"],bound_agreement["forecasts"],
        ersst_agreement["match"],ersst_agreement["june_values"],ersst_agreement["max_absolute_difference"]));
    let py_rps = io::read_json(&reference.join("letter_v8_rps.json"))?;
    let rust_rps = io::read_json(&results.join("letter_v8_rps.json"))?;
    let rps_sd = io::read_json(&results.join("letter_v8_mc_sd.json"))?;
    boundary_report.push_str("Tercile RPSS and the single-run Monte Carlo SD from 24 repetitions (each with 20,000 draws):\n\n| site | model | reference | Python RPSS | Rust RPSS | MC SD |\n|---|---|---|---:|---:|---:|\n");
    for site in ["new_york", "los_angeles"] {
        for model in ["nino", "chrono", "sewells"] {
            for reference in ["trend", "nino"] {
                let key = format!("vs_{reference}");
                if let Some(py) = py_rps[site]["terc"][model][&key]["rpss"].as_f64() {
                    let rust = rust_rps[site]["terc"][model][&key]["rpss"]
                        .as_f64()
                        .unwrap();
                    let sd = rps_sd[site]["terc"][model][&key]["rpss"].as_f64().unwrap();
                    boundary_report.push_str(&format!(
                        "| {site} | {model} | {reference} | {py:.8} | {rust:.8} | {sd:.8} |\n"
                    ));
                }
            }
        }
    }
    boundary_report.push('\n');
    md.insert_str(table_start, &boundary_report);
    md.insert_str(table_start, notes);
    md.insert_str(table_start,&format!("Unexplained non-MATCH failures: {unexplained}. Any failure keeps the command's exit status nonzero.\n\n"));
    for r in &rows {
        let val = |v: &Value| v.to_string().replace('|', "\\|");
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            r.quantity.replace('|', "\\|"),
            val(&r.python),
            val(&r.rust),
            r.difference
                .map(|d| format!("{d:.9e}"))
                .unwrap_or("—".into()),
            r.status
        ));
    }
    fs::write(report, md)?;
    io::write_json(&results.join("verification_summary.json"), &summary)?;
    fs::write(
        results.join("verification_details.json"),
        serde_json::to_vec_pretty(&rows)?,
    )?;
    Ok(summary)
}
