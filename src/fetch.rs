//! Public-source URL manifest and resumable raw downloads.
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path, time::Duration};
/// A raw download with its public source and actual access timestamp.
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub path: String,
    pub url: String,
    pub accessed_utc: Option<String>,
    pub bytes: Option<u64>,
}
fn coops(st: &str, product: &str, begin: &str, end: &str) -> String {
    format!("https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?product={product}&station={st}&begin_date={begin}&end_date={end}&datum=MSL&units=metric&time_zone=gmt&format=json&application=seasonal-surge{}",if product=="predictions"{"&interval=h"}else{""})
}
/// Enumerate every public input used by this release, using the Python fetch URLs.
pub fn manifest() -> Vec<Entry> {
    let mut out = vec![];
    let mut add = |path: String, url: String| {
        out.push(Entry {
            path,
            url,
            accessed_utc: None,
            bytes: None,
        })
    };
    for st in [
        "8518750", "9410660", "8531680", "8516945", "8510560", "8534720", "8443970", "8638610",
    ] {
        for y in 1979..=2026 {
            for product in ["hourly_height", "predictions"] {
                let dir = if st == "9410660" {
                    "westcoast/data_raw"
                } else if st == "8518750" && y >= 1980 {
                    "data_raw"
                } else {
                    "data_raw/gauges"
                };
                let url = coops(st, product, &format!("{y}0101"), &format!("{y}1231"));
                add(format!("{dir}/{st}_{product}_{y}.json"), url.clone());
                if st == "8518750" && y >= 1980 {
                    add(format!("data_raw/gauges/{st}_{product}_{y}.json"), url);
                }
            }
        }
        if matches!(st, "8518750" | "9410660") {
            for (product, begin, end) in [
                ("hourly_height", "20260101", "20261130"),
                ("water_level", "20261201", "20261213"),
                ("predictions", "20260101", "20261213"),
            ] {
                add(
                    format!("live/{st}_{product}_{begin}_{end}.json"),
                    coops(st, product, begin, end).replace(
                        "application=seasonal-surge",
                        "application=SeaLevelDetective",
                    ),
                );
            }
        }
    }
    for (name,url) in [("gistemp1200_GHCNv4_ERSSTv5.nc.gz","https://data.giss.nasa.gov/pub/gistemp/gistemp1200_GHCNv4_ERSSTv5.nc.gz"),("oni.txt","https://www.cpc.ncep.noaa.gov/data/indices/oni.ascii.txt"),("ersst5.nino.mth.91-20.ascii","https://www.cpc.ncep.noaa.gov/data/indices/ersst5.nino.mth.91-20.ascii"),("nao.txt","https://www.cpc.ncep.noaa.gov/products/precip/CWlink/pna/norm.nao.monthly.b5001.current.ascii"),("ao.txt","https://www.cpc.ncep.noaa.gov/products/precip/CWlink/daily_ao_index/monthly.ao.index.b50.current.ascii"),("pna.txt","https://www.cpc.ncep.noaa.gov/products/precip/CWlink/pna/norm.pna.monthly.b5001.current.ascii"),("qbo.txt","https://www.cpc.ncep.noaa.gov/data/indices/qbo.u50.index"),("pdo.txt","https://www.ncei.noaa.gov/pub/data/cmb/ersst/v5/index/ersst.v5.pdo.dat")]{add(if name.starts_with("ersst5."){format!("live/{name}")}else{format!("data_raw/explore/{name}")},url.into());}
    for m in 1..=12 {
        add(format!("data_raw/explore/seaice_N_{m:02}.csv"),format!("https://noaadata.apps.nsidc.org/NOAA/G02135/north/monthly/data/N_{m:02}_extent_v4.0.csv"));
    }
    for st in [
        "2695540", "8418150", "8443970", "8510560", "8516945", "8531680", "8534720", "8638610",
        "8665530", "8724580",
    ] {
        for y in (1970..=2020).step_by(10) {
            add(
                format!("data_raw/explore/msl_{st}_{y}.json"),
                coops(
                    st,
                    "monthly_mean",
                    &format!("{y}0101"),
                    &format!("{}1231", (y + 9).min(2026)),
                ),
            );
        }
    }
    add(
        "live/9410660_monthly_mean_20151001_20261213.json".into(),
        coops("9410660", "monthly_mean", "20151001", "20261213")
            .replace("application=seasonal-surge", "application=research_client"),
    );
    for (name, lat, lon) in [
        ("iceland", 65.08, -22.73),
        ("azores", 37.74, -25.68),
        ("aleutian", 50., -165.),
        ("polar", 85., 0.),
    ] {
        add(format!("data_raw/explore/power_monthly_{name}_2026.json"),format!("https://power.larc.nasa.gov/api/temporal/monthly/point?parameters=SLP,TS&community=RE&longitude={lon}&latitude={lat}&start=1981&end=2026&format=JSON"));
    }
    for (start, end) in [
        ("19810101", "19951231"),
        ("19960101", "20101231"),
        ("20110101", "20261031"),
    ] {
        add(format!("data_raw/explore/power_daily_nybight_{start}.json"),format!("https://power.larc.nasa.gov/api/temporal/daily/point?parameters=U10M,V10M,SLP&community=RE&longitude=-73&latitude=40.25&start={start}&end={end}&format=JSON"));
    }
    add("data_raw/explore/usgs_hudson.rdb".into(),"https://waterservices.usgs.gov/nwis/stat/?format=rdb&sites=01358000&statReportType=monthly&statTypeCd=mean&parameterCd=00060&startDT=1980-01&endDT=2026-10".into());
    out
}
/// Download missing inputs atomically and checkpoint URL/access provenance after every file.
/// With manifest_only, write the URL plan without accessing the network.
pub fn run(raw: &Path, manifest_only: bool) -> Result<()> {
    fs::create_dir_all(raw)?;
    let path = raw.join("manifest.json");
    let mut entries = manifest();
    if path.exists() {
        let old: Vec<Entry> = serde_json::from_reader(fs::File::open(&path)?)?;
        for e in &mut entries {
            if let Some(p) = old.iter().find(|o| o.path == e.path && o.url == e.url) {
                e.accessed_utc = p.accessed_utc.clone();
                e.bytes = p.bytes;
            }
        }
    }
    let access_log = raw.join("live/ACCESS_LOG.tsv");
    if access_log.exists() {
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .from_path(&access_log)?;
        for row in reader.records() {
            let row = row?;
            if let Some(entry) = entries
                .iter_mut()
                .find(|e| e.path == format!("live/{}", &row[0]))
            {
                entry.url = row[2].to_owned();
                entry.accessed_utc = Some(row[1].to_owned());
                entry.bytes = fs::metadata(raw.join(&entry.path)).ok().map(|m| m.len());
            }
        }
    }
    fs::write(&path, serde_json::to_vec_pretty(&entries)?)?;
    if manifest_only {
        return Ok(());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(300))
        .build();
    for i in 0..entries.len() {
        let dst = raw.join(&entries[i].path);
        if dst.exists() && dst.metadata()?.len() > 0 {
            continue;
        }
        fs::create_dir_all(dst.parent().unwrap())?;
        let tmp = dst.with_extension("part");
        let mut last = None;
        for _ in 0..4 {
            match agent
                .get(&entries[i].url)
                .set(
                    "User-Agent",
                    concat!(
                        "seasonal-surge/",
                        env!("CARGO_PKG_VERSION"),
                        " (scientific reproduction)"
                    ),
                )
                .call()
            {
                Ok(res) => {
                    let bytes =
                        std::io::copy(&mut res.into_reader(), &mut fs::File::create(&tmp)?)?;
                    fs::rename(&tmp, &dst)?;
                    entries[i].bytes = Some(bytes);
                    entries[i].accessed_utc = Some(Utc::now().to_rfc3339());
                    last = None;
                    break;
                }
                Err(e) => last = Some(e),
            }
        }
        if let Some(e) = last {
            return Err(e).with_context(|| format!("fetch {}", entries[i].url));
        }
        fs::write(&path, serde_json::to_vec_pretty(&entries)?)?;
    }
    Ok(())
}
