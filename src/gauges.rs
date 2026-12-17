//! Matched-rate and fixed-threshold neighboring gauge analyses.
use crate::{hindcast as h, io, predictors as p, stats, targets};
use anyhow::Result;
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
/// Rebuild Table B2 using each gauge's own 1979–2026 daily record.
pub fn run(processed: &Path, results: &Path, raw: &BTreeMap<String, p::Monthly>) -> Result<()> {
    let battery = targets::build(
        io::read_daily(&processed.join("daily_the_battery.csv"))?,
        Some(0.3),
    );
    let q = 1. - battery.rate;
    let nino = p::month(&p::anomaly(&raw["nino34_giss"]), 6);
    let oni = p::jas(&p::anomaly(&p::end_dated(&raw["oni"])));
    let mut out = json!({"battery_quantile_of_0.30m":q,"gauges":{}});
    for name in [
        "the_battery",
        "sandy_hook",
        "kings_point",
        "montauk",
        "atlantic_city",
        "boston",
        "sewells_point",
    ] {
        let t = targets::build(
            io::read_daily(&processed.join(format!("daily_{name}.csv")))?,
            Some(0.3),
        );
        let tr: Vec<_> = targets::indices(
            &t.daily,
            targets::date(1981, 1, 1),
            targets::date(2010, 12, 31),
        )
        .iter()
        .map(|i| t.dm[*i] - t.bg365[*i])
        .filter(|v| v.is_finite())
        .collect();
        let mut o = json!({"n_train_days":tr.len()});
        for (label, thr) in [("matched", stats::quantile(&tr, q)), ("fixed_0.30", 0.3)] {
            if label == "matched" && tr.len() <= 3000 {
                continue;
            }
            let y = targets::counts(&t, thr);
            let count = y.values().filter(|v| v.is_finite()).count();
            let mut r = json!({"threshold_m":thr,"n_winters":count,"mean_days":stats::mean(&y.values().copied().collect::<Vec<_>>()),"w1997":y[&1997],"w2015":y[&2015],"w2023":y[&2023]});
            if count >= 25 {
                let d = h::frame(&y, &[("x", &oni)]);
                let ev = h::evaluate(&d, &["x"]).unwrap_or(json!({}));
                r["oni_jas"] = json!({"rr_all":ev["rr_all"],"rr_all_ci":ev["rr_all_ci"],"p_all":ev["p_all"],"loo_skill":ev["loo_skill"],"test_skill":ev["test_skill"]});
                let d = h::frame(&y, &[("x", &nino)]);
                let mut rr = h::rr(&d, &["t", "x"], "x")?;
                rr["loo_skill"] = h::evaluate(&d, &["x"]).unwrap_or(json!({}))["loo_skill"].clone();
                r["nino34_june"] = rr;
            }
            o[label] = r;
        }
        out["gauges"][name] = o;
    }
    io::write_json(&results.join("robust_gauges_v2.json"), &out)
}
