# Seasonal surge

Seasonal surge reproduces the analysis, tables and figures in *June El Niño Conditions Predict Winter Storm Surges in New York and High Water in Los Angeles* by Henry H. Shen and Ningzi Chen. It relates the June Niño-3.4 index to October–April surge days at the Battery and high-water days at Los Angeles, evaluates retrospective forecasts, and produces the 2026–27 outlook. The release includes the processed data used by the paper. Version 1.0.0 is archived on Zenodo at [doi:10.5281/zenodo.25336140](https://doi.org/10.5281/zenodo.25336140), and [doi:10.5281/zenodo.25336139](https://doi.org/10.5281/zenodo.25336139) always resolves to the latest version.

## Quick start

Run these commands from the crate directory. Build the program, then reproduce the results from the bundled snapshot:

```sh
cargo build --release --locked
./target/release/seasonal-surge analyze
./target/release/seasonal-surge tables
./target/release/seasonal-surge figures
```

The outputs appear in `results/`. No data download or Python installation is needed for this workflow. Optionally compare the results with the original Python outputs and check the final paper's printed numbers:

```sh
./target/release/seasonal-surge verify
```

Verification writes [docs/VERIFY.md](docs/VERIFY.md) and [docs/PAPER_NUMBERS.md](docs/PAPER_NUMBERS.md). It returns a nonzero exit status for unresolved comparisons or paper-number differences. Deterministic quantities use numerical or printed-precision checks; simulated quantities use Monte Carlo envelopes.

## Requirements

- Rust 1.88 or later. This release was tested with Rust 1.94.
- The libnetcdf development library, `pkg-config`, and a C linker. The tested libnetcdf version is 4.9.2. Debian and Ubuntu provide these through `libnetcdf-dev`, `pkg-config` and `build-essential`.
- DejaVu Sans system fonts for the PDF figures, available as `fonts-dejavu-core` on Debian and Ubuntu.

The analysis runs without network access. Cargo accepts `--offline` when the dependencies in `Cargo.lock` are already cached. The program defaults to eight worker threads and accepts at most 16 through `--threads`.

## Paper outputs

| Paper item | Output file |
|---|---|
| Table 1: issue-date forecasts | `results/tables/table1.tex` |
| Table A1: data sources | `results/tables/tableA1.tex` |
| Table B1: robustness checks | `results/tables/tableB1.tex` |
| Table B2: neighboring gauges | `results/tables/tableB2.tex` |
| Table S1: July–September screen | `results/tables/tableS1.tex` |
| Table S2: June screen | `results/tables/tableS2.tex` |
| Fig. 1: correlation maps and gauges | `results/figures/fig01.pdf` |
| Fig. 2: winter counts and lead-time curves | `results/figures/fig02.pdf` |
| Fig. 3: surge and mean-level routes | `results/figures/fig03.pdf` |
| Fig. 4: hindcasts and early-season monitoring | `results/figures/fig04.pdf` |
| Text percentages, ranges and derived counts | `results/paper_derived.json` |
| Every cataloged manuscript and supplement number | `docs/PAPER_NUMBERS.md` |

The number catalog links text values to `paper_derived.json` and to the underlying site and model outputs. Table fragments use LaTeX `booktabs`; Table A1 also uses a `P{}` paragraph-column definition. Figure SVG sources accompany the PDFs. At the paper's 396 pt figure width, the minimum text size is 7.03 pt, axis titles are 8.30 pt and panel letters are 8.94 pt.

## Commands

| Subcommand | Purpose |
|---|---|
| `fetch` | Download missing raw inputs and write the URL/access-date manifest. Requires a network connection. `--manifest-only` writes the request plan without downloading. |
| `build` | Convert raw downloads into daily gauge records, monthly predictors, daily wind and pressure, and June temperature fields. |
| `analyze` | Compute targets, screens, model fits, validation scores, outlooks, robustness checks and map correlations from the processed snapshot. |
| `tables` | Write the six LaTeX table fragments from the results. |
| `figures` | Write the four monochrome PDF figures and SVG sources from the results. |
| `verify` | Compare results with `reference/` and audit the final paper-number catalog. |
| `all` | Run `build`, `analyze`, `tables`, `figures` and `verify`; requires the complete raw downloads. |

To download the raw inputs and rebuild the snapshot:

```sh
./target/release/seasonal-surge fetch
./target/release/seasonal-surge build
```

`fetch` retains existing files, including the bundled frozen live responses, and records successful access times in `data/raw/manifest.json`. To obtain a new data vintage, use an empty directory with `fetch --raw PATH`, then pass it to `build --source PATH` and set `--live-inputs PATH/live`. Set `--processed` to a separate destination to retain the paper snapshot. Provider revisions can change the refreshed results.

Global options `--processed`, `--results`, `--reference`, `--report`, `--live-inputs` and `--threads` select the input/output paths and thread limit. `--report` defaults to `docs/VERIFY.md`; the paper reports are written beside it. Each command supports `--help`.

## Data layout

| Location | Contents |
|---|---|
| `data/processed/` | Bundled snapshot: daily residual means and valid-hour counts for each gauge, monthly predictors, daily NASA POWER wind/pressure, June GISTEMP fields, ERSST June values, monthly Los Angeles sea level, map outlines and provenance. |
| `data/raw/live/` | Bundled 2026 observations, tide predictions, Los Angeles monthly means and CPC ERSSTv5 responses, with `ACCESS_LOG.tsv`. |
| `data/raw/data_raw/` | Downloaded Battery and neighboring-gauge hourly records, plus `explore/` predictor files. |
| `data/raw/westcoast/data_raw/` | Downloaded Los Angeles hourly records. |
| `results/new_york/`, `results/los_angeles/` | Site-level season tables, model estimates, forecasts and checks in JSON and CSV. |
| `results/` | Combined scores, map correlations, derived text values, simulation diagnostics, tables and figures. |
| `reference/` | Outputs of the original Python analysis, read only by `verify`. |
| `assets/` | Table templates, the final paper-number catalog, source hashes and declared study constants. |
| `docs/` | Numerical methods, the boundary rule of the negative binomial draws and verification reports. |

Daily gauge files contain `mean_ntr_m` and `valid_hours`; missing means are empty cells. Analysis applies the valid-hour requirement. The snapshot and frozen live inputs are retained by `.gitignore`; generated results, build artifacts and the large raw downloads are ignored.

## Data sources

| Data | Source URL |
|---|---|
| NOAA CO-OPS water levels, tide predictions and monthly means | [CO-OPS Data API](https://api.tidesandcurrents.noaa.gov/api/prod/datagetter) |
| GISTEMP v4 temperature grid | [GHCNv4/ERSSTv5 netCDF](https://data.giss.nasa.gov/pub/gistemp/gistemp1200_GHCNv4_ERSSTv5.nc.gz) |
| CPC ERSSTv5 Niño-3.4 | [Monthly anomalies](https://www.cpc.ncep.noaa.gov/data/indices/ersst5.nino.mth.91-20.ascii) |
| Oceanic Niño Index | [ONI](https://www.cpc.ncep.noaa.gov/data/indices/oni.ascii.txt) |
| North Atlantic Oscillation | [NAO](https://www.cpc.ncep.noaa.gov/products/precip/CWlink/pna/norm.nao.monthly.b5001.current.ascii) |
| Arctic Oscillation | [AO](https://www.cpc.ncep.noaa.gov/products/precip/CWlink/daily_ao_index/monthly.ao.index.b50.current.ascii) |
| Pacific–North American pattern | [PNA](https://www.cpc.ncep.noaa.gov/products/precip/CWlink/pna/norm.pna.monthly.b5001.current.ascii) |
| Quasi-biennial oscillation | [50 hPa zonal wind](https://www.cpc.ncep.noaa.gov/data/indices/qbo.u50.index) |
| Pacific Decadal Oscillation | [ERSSTv5 PDO](https://www.ncei.noaa.gov/pub/data/cmb/ersst/v5/index/ersst.v5.pdo.dat) |
| Arctic sea-ice extent | [NSIDC monthly files](https://noaadata.apps.nsidc.org/NOAA/G02135/north/monthly/data/) |
| Hudson River discharge | [USGS monthly statistics](https://waterservices.usgs.gov/nwis/stat/) |
| Wind and sea-level pressure | NASA POWER [monthly](https://power.larc.nasa.gov/api/temporal/monthly/point) and [daily](https://power.larc.nasa.gov/api/temporal/daily/point) APIs |

`fetch --manifest-only` records the complete request URLs and parameters. Map outlines are bundled in `data/processed/land.json`.

## Methods and numerical conventions

**Targets.** Daily non-tidal residuals are observed water level minus predicted tide, in meters on the MSL datum and in UTC. Days need at least 20 valid hours. The main anomaly subtracts a centered 365-day mean with at least 180 valid days. Battery surge days exceed 0.30 m; Los Angeles high-water days exceed its 1981–2010 98th percentile. Complete winters contain all seven October–April months, each with at least 80% determinable days. Event and 31-day-background targets support the route and robustness analyses.

**Quasi-Poisson.** Log-link count models include a linear time trend and standardized predictors. Pearson dispersion scales coefficient covariance; rate ratios and Wald intervals describe the response to one predictor SD. Validation refits models on each training sample and compares Poisson deviance or mean absolute error with the trend-only model.

**Negative binomial.** NB2 has variance `mu + alpha*mu^2`. Maximum-likelihood fits provide parameter and count uncertainty. When fitted `alpha < 1e-6`, predictive draws use a Poisson GLM's coefficients and covariance, with count dispersion fixed at `1e-6`. Other fits use joint NB2 parameter draws with dispersion clipped at `1e-6`.

**Bootstrap.** Gain intervals use 4,000 circular moving-block resamples with blocks of three scored winters, wrapping at the sequence end and skipping missing winters.

**RPS.** Each retrospective forecast uses 20,000 predictive draws. Unit RPS scores the count distribution. Tercile RPS uses fixed bounds from the fitted trend-only NB2 distribution: the smallest integers whose CDF reaches 1/3 and 2/3, with dispersion at least `1e-6`. Forecast draws estimate the probabilities below those bounds. Bounds consume no random draws.

**Random seeds.** Simulations use `rand_pcg::Pcg64`, with analysis seeds 20261214 and 20261215. Explicit independent seeds generate the Monte Carlo calibration repetitions. These streams make the Rust outputs reproducible; they differ from NumPy's streams.

[docs/NUMERICS.md](docs/NUMERICS.md) describes rolling windows, predictor standardization, packed-data arithmetic, fitting and simulation details. [docs/VERIFY.md](docs/VERIFY.md) states the comparison tolerances.

## Tests and citation

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Citation metadata are in [CITATION.cff](CITATION.cff). The code uses [the MIT + NO CLAUDE License (MITNC-1.0)](LICENSE); algorithm notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Data-provider terms apply to the bundled data and map geometry.
