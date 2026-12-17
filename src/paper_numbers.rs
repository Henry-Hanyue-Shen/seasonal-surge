//! Manuscript-number cross-reference audit, including explicit mapping ambiguity.
use crate::io;
use anyhow::Result;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};
#[derive(Deserialize)]
struct Entry {
    source: String,
    line: usize,
    printed: String,
    key: Option<String>,
    places: usize,
    relation: String,
    context: String,
    #[serde(default)]
    alternatives: Vec<String>,
}
fn lookup(results: &Path, key: &str, cache: &mut BTreeMap<String, Value>) -> Result<Value> {
    let (file, pointer) = key.split_once('#').unwrap();
    if !cache.contains_key(file) {
        let path = results.join(file);
        let data = if !path.exists() {
            Value::Null
        } else if file.ends_with(".csv") {
            let mut reader = csv::Reader::from_path(&path)?;
            let headers = reader.headers()?.clone();
            let id = headers
                .iter()
                .position(|h| matches!(h, "predictor" | "season" | "start_year" | "date"))
                .unwrap_or(0);
            let mut records = serde_json::Map::new();
            for record in reader.records() {
                let record = record?;
                let mut row = serde_json::Map::new();
                for (name, value) in headers.iter().zip(record.iter()) {
                    let value = if value.is_empty() {
                        Value::Null
                    } else if let Ok(v) = serde_json::from_str::<Value>(value) {
                        v
                    } else if let Ok(v) = value.parse::<f64>() {
                        json!(v)
                    } else {
                        json!(value)
                    };
                    row.insert(name.into(), value);
                }
                records.insert(record[id].into(), Value::Object(row));
            }
            Value::Object(records)
        } else {
            io::read_json(&path)?
        };
        cache.insert(file.into(), data);
    }
    Ok(cache[file].pointer(pointer).cloned().unwrap_or(Value::Null))
}
/// Write the manuscript/supplement number catalog, updating comparisons to current Rust outputs.
/// Each computed number is linked by site, model and field; declared constants remain separate.
pub fn run(results: &Path, report: &Path) -> Result<Value> {
    if let Some(parent) = report.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let entries: Vec<Entry> =
        serde_json::from_str(include_str!("../assets/paper_number_catalog.json"))?;
    let mut cache = BTreeMap::new();
    let mut rows = String::new();
    let mut differences = vec![];
    let mut missing = 0;
    let mut ambiguous = 0;
    let mut mapped = 0;
    for e in &entries {
        let value = if let Some(key) = &e.key {
            mapped += 1;
            lookup(results, key, &mut cache)?
        } else {
            Value::Null
        };
        let mut status = "MATCH";
        let actual = if let Some(v) = value.as_f64() {
            if e.relation == "less_than" {
                if v < e.printed.parse::<f64>()? {
                    format!("<{:.3}", e.printed.parse::<f64>()?)
                } else {
                    status = "DIFFERENT";
                    v.to_string()
                }
            } else {
                let s = format!("{v:.d$}", d = e.places);
                let expected = format!("{:.d$}", e.printed.parse::<f64>()?, d = e.places);
                if s != expected {
                    status = "DIFFERENT";
                }
                s
            }
        } else {
            status = "MISSING";
            missing += 1;
            "unavailable".into()
        };
        if status == "DIFFERENT" {
            differences.push(json!({"source":e.source,"line":e.line,"paper":e.printed,"rust":actual,"key":e.key,"provisional":!e.alternatives.is_empty(),"context":e.context}));
        }
        if !e.alternatives.is_empty() {
            ambiguous += 1;
        }
        let note = if e.relation == "definition_or_source_fact" {
            "source declaration"
        } else if !e.alternatives.is_empty() {
            "provisional: alternative keys in catalog"
        } else {
            "direct"
        };
        rows.push_str(&format!(
            "| {}:{} | {} | {} | {} | {} | {} |\n",
            e.source,
            e.line,
            e.printed,
            e.key
                .clone()
                .unwrap_or("UNMAPPED".into())
                .replace('|', "\\|"),
            actual,
            status,
            note
        ));
    }
    let mut text=format!("# Paper numbers\n\nThe catalog inventories {} numeric occurrences in the manuscript and supplement, including the spelled-out monitoring counts, after excluding TeX layout instructions, citation keys, and the 3.4 in the index name. {} have output-key links. {} are unavailable from current outputs. {} links remain ambiguous. Numeric tokens were reviewed against sentence and table-column meanings. Definitions and cited external facts are source declarations, not newly computed results. Static dates, coordinates, source identifiers and method constants are declared separately in `design_metadata.json`; they are not counted as computed estimates.\n\n`assets/paper_number_catalog.json` preserves paragraph/row context and alternative matches. Table S1/S2 links are assigned explicitly by predictor, site and field. Main-text and appendix links are assigned explicitly by sentence and table-column roles. Occurrences that cannot be computed from the archived inputs remain MISSING.\n\n## Differences at printed precision\n\n| location | paper | Rust | output key | mapping |\n|---|---:|---:|---|---|\n",entries.len(),mapped,missing,ambiguous);
    let heading = text.find("## Differences at printed precision").unwrap();
    let sources: Value = serde_json::from_str(include_str!("../assets/paper_sources.json"))?;
    let mut provenance = format!("**{} occurrences differ at printed precision.** The catalog was extracted from the final manuscript and unchanged supplement. It includes numbers in headings, equations, table headers, captions and data rows. Output-key links follow their sentence or column roles; the six Poisson-boundary fits map to `letter_v8_rps.json#/new_york/boundary_fits`. The methods specify 20,000 RPS draws and deterministic trend-only NB2 terciles. See [PAPER_CHANGES.md](PAPER_CHANGES.md) and [NUMERICS.md](NUMERICS.md).\n\n| source | occurrences | source SHA-256 |\n|---|---:|---|\n", differences.len());
    for source in ["manuscript", "supplement"] {
        provenance.push_str(&format!(
            "| {} | {} | `{}` |\n",
            sources[source]["file"].as_str().unwrap(),
            sources[source]["numeric_occurrences"],
            sources[source]["sha256"].as_str().unwrap()
        ));
    }
    provenance.push('\n');
    text.insert_str(heading, &provenance);
    let mut unique = BTreeMap::new();
    for d in &differences {
        unique
            .entry(d["key"].as_str().unwrap().to_string())
            .or_insert(d);
    }
    let mut changes=format!("# Changes at printed precision\n\n{} distinct output keys, across {} manuscript and supplement occurrences. Values below are paper → Rust. The complete final-paper inventory and source hashes are in [PAPER_NUMBERS.md](PAPER_NUMBERS.md).\n\n| output key | paper → Rust | first location |\n|---|---:|---|\n",unique.len(),differences.len());
    for (key, d) in &unique {
        changes.push_str(&format!(
            "| {} | {} → {} | {}:{} |\n",
            key.replace('|', "\\|"),
            d["paper"].as_str().unwrap(),
            d["rust"].as_str().unwrap(),
            d["source"].as_str().unwrap(),
            d["line"]
        ));
    }
    fs::write(report.with_file_name("PAPER_CHANGES.md"), changes)?;
    for d in &differences {
        text.push_str(&format!(
            "| {}:{} | {} | {} | {} | {} |\n",
            d["source"].as_str().unwrap(),
            d["line"],
            d["paper"].as_str().unwrap(),
            d["rust"].as_str().unwrap(),
            d["key"].as_str().unwrap_or("").replace('|', "\\|"),
            if d["provisional"] == true {
                "provisional"
            } else {
                "direct"
            }
        ));
    }
    text.push_str("\n## Complete occurrence inventory\n\n| location | paper number | Rust output key | Rust value at stated precision | status | mapping |\n|---|---:|---|---:|---|---|\n");
    text.push_str(&rows);
    fs::write(report, text)?;
    io::write_json(
        &results.join("paper_number_differences.json"),
        &json!(differences),
    )?;
    let summary = json!({"occurrences":entries.len(),"mapped":mapped,"missing":missing,"provisional_links":ambiguous,"printed_differences":differences.len(),"distinct_changed_keys":unique.len()});
    io::write_json(&results.join("paper_number_summary.json"), &summary)?;
    Ok(summary)
}
/// Expose static manuscript definitions as metadata, separate from recomputed scientific results.
pub fn write_definitions(results: &Path) -> Result<()> {
    fs::write(
        results.join("design_metadata.json"),
        include_str!("../assets/design_metadata.json"),
    )?;
    Ok(())
}

/// Fill manuscript table-row templates from the current Rust output keys.
/// Numeric and FDR placeholders are evaluated at rendering time, never copied from references.
pub(crate) fn table_rows(results: &Path, template: &str) -> Result<String> {
    let entries: Vec<Entry> =
        serde_json::from_str(include_str!("../assets/paper_number_catalog.json"))?;
    let re = regex::Regex::new(r"@@([^@]+)@@")?;
    let mut cache = BTreeMap::new();
    let mut out = String::new();
    let mut previous = 0;
    for cap in re.captures_iter(template) {
        let whole = cap.get(0).unwrap();
        out.push_str(&template[previous..whole.start()]);
        let key = &cap[1];
        let value = if let Some(key) = key.strip_prefix("F:") {
            if lookup(results, key, &mut cache)? == true {
                "yes".into()
            } else {
                String::new()
            }
        } else {
            let e = &entries[key.parse::<usize>()?];
            let value = lookup(results, e.key.as_ref().unwrap(), &mut cache)?;
            if let Some(v) = value.as_f64() {
                if e.relation == "less_than" && v < e.printed.parse::<f64>()? {
                    format!("$<$ {}", e.printed)
                } else if e.printed.starts_with('+') {
                    format!("{v:+.d$}", d = e.places).replace('-', "$-$")
                } else {
                    format!("{v:.d$}", d = e.places).replace('-', "$-$")
                }
            } else {
                "--".into()
            }
        };
        out.push_str(&value);
        previous = whole.end();
    }
    out.push_str(&template[previous..]);
    Ok(out)
}
