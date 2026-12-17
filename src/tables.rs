//! LaTeX manuscript rows populated with live Rust outputs through explicit provenance keys.
use crate::paper_numbers;
use anyhow::Result;
use std::{fs, path::Path};
/// Write the six manuscript/supplement tables, evaluating every statistical value and FDR decision.
/// Layout and descriptive labels follow the manuscript; random interval endpoints use Rust draws.
pub fn run(results: &Path) -> Result<()> {
    let out = results.join("tables");
    fs::create_dir_all(&out)?;
    for (name,columns,header,template) in [
        ("table1","lrrrrrrrr","Forecast & NY MAE & Gain (95\\%) & Skill & Wins & LA MAE & Gain (95\\%) & Skill & Wins",include_str!("../assets/table1_rows.tex")),
        ("tableB1","lp{7cm}lp{5cm}","Site & Variant & Rate ratio or skill & Note",include_str!("../assets/tableB1_rows.tex")),
        ("tableB2","llrrrlrr","Gauge & Threshold & m & Winters & Mean days & Rate ratio & LOO & 1997--98",include_str!("../assets/tableB2_rows.tex")),
        ("tableS1","lrrrcrrrrcrr","Candidate & $n$ & Ratio & $p$ & FDR & Held-out & LOO & Ratio & $p$ & FDR & Held-out & LOO",include_str!("../assets/tableS1_rows.tex")),
        ("tableS2","lrrrcrrrrcrr","Candidate & $n$ & Ratio & $p$ & FDR & Held-out & LOO & Ratio & $p$ & FDR & Held-out & LOO",include_str!("../assets/tableS2_rows.tex")),
    ] {
        let rows=paper_numbers::table_rows(results,template)?;
        fs::write(out.join(format!("{name}.tex")),format!("% Generated from Rust results; requires booktabs.\n\\begin{{tabular}}{{{columns}}}\n\\toprule\n{header}\\\\\n\\midrule\n{rows}\\bottomrule\n\\end{{tabular}}\n"))?;
    }
    fs::write(
        out.join("tableA1.tex"),
        include_str!("../assets/tableA1.tex"),
    )?;
    Ok(())
}
