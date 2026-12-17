# Numerical conventions

All paths below are relative to the crate root. The analysis reads only `data/processed/`. The number audit links final-paper occurrences to results through `assets/paper_number_catalog.json`; source filenames and SHA-256 hashes are recorded in `assets/paper_sources.json`.

## Daily series and rolling windows

CO-OPS observations and tide predictions are joined by UTC timestamp. Daily non-tidal residual means retain their valid-hour counts. The target calculation masks days with fewer than 20 valid hours, inserts missing calendar days, and applies pandas-compatible centered rolling-window membership. Even windows include the extra day on the earlier side; sums omit missing values and minimum periods count valid observations. The main background uses 365 days with at least 180 valid days. The storm background uses 31 days with at least 20. Month coverage is 80%; complete winters require all seven October–April months.

Threshold quantiles use linear interpolation and exceedances are strictly greater than the threshold. Event counts merge exceedance days separated by fewer than three nonexceedance days. The early-season monitoring background is the preceding October–September mean. The frozen December 2026 six-minute observations contribute only records at the top of each hour.

## Predictors and packed GISTEMP fields

GISTEMP packed signed shorts are multiplied by the float32 scale factor in float32, then promoted for weighted arithmetic. Latitude weights reproduce NumPy's float32 cosine polynomial. Weighted box means use the 16-value/four-lane longitude accumulation of the einsum kernel, sequential latitude accumulation and 8192-cell Boolean-mask cast buffers in the denominator. All five monthly indices match their 562 archived values exactly. June map centering uses float32 nanmean before float64 detrending and correlation. These operation orders preserve the numerical behavior of the packed netCDF reading and reduction path.

The GISTEMP boxes subtract the 60°S–60°N band mean. Predictor monthly climatologies and sample standard deviations use 1981–2010. The ONI's central-month date is shifted to the final month of its averaging window. The CPC ERSSTv5 parser reads the last ANOM column and standardizes using the pooled 1981–2010 mean and sample SD, then selects June. The 46 June 1980–2025 values agree with the archived comparison series to a maximum absolute difference of 1.11e-16.

The coverage diagnostic includes every winter tied at the fourth-smallest coverage. Missing cells remain missing throughout the calculations.

## Estimation and validation

Poisson log-link fits use iteratively reweighted least squares. Quasi-Poisson covariance is the Poisson covariance multiplied by Pearson dispersion, and rate-ratio intervals are normal Wald intervals on the log scale. OLS intervals use Student t quantiles. Benjamini–Hochberg decisions use sorted p-values and the step-up rule.

The NB2 likelihood has variance `mu + alpha*mu^2`. BFGS optimizes `(beta, log(alpha))`, with at most 300 iterations, a Moré–Thuente line search and the statsmodels starting-value and score conventions. Interior parameter covariance is the inverse negative analytic Hessian in natural `(beta, alpha)` parameters. A fitted dispersion below `1e-6` selects a Poisson GLM's coefficient distribution and fixes count dispersion at `1e-6`. An unusable interior covariance uses point estimates; no such fits occur in the paper analyses. [NB_BOUNDARY.md](NB_BOUNDARY.md) records the fit counts.

Leave-one-winter-out and held-out predictions refit on their training rows. An issue-date forecast for winter s uses winters through s−2. Nested month and second-predictor choices are repeated within those training samples. Thresholds are fixed definitions, with the separately reported training-threshold check.

## Simulation and scores

Pcg64 seeds 20261214 and 20261215 control the analysis streams. Circular bootstrap intervals use 4,000 block-3 resamples. Predictive draws use 20,000 per RPS forecast, 4,000 per LOO coverage fit, 20,000 for the one-index outlooks, and 40,000 for the two-predictor outlooks. The numeric outputs also retain comparison quantities used by the original Python analysis.

Unit RPS uses the empirical CRPS identity, avoiding a sum over a potentially large simulated count range. Tercile bounds use the trend-only NB2 point estimates at the issue row: `mu = exp(beta0 + beta1*t)`, `r = 1/max(alpha_hat, 1e-6)`, and `p = r/(r+mu)`. Each bound is the smallest integer k with CDF at least 1/3 or 2/3. The CDF sums PMFs using log-gamma factorials, a cancellation-resistant rising-factorial ratio and compensated summation, including r = 1,000,000. Every model at an issue uses the same bounds. Tercile RPS sums the squared probability errors at those two bounds, with probabilities estimated from the forecast draws.

RPS Monte Carlo calibration uses 24 independent repetitions of all 20,000-draw forecasts. Repetition seeds are `9061214 + 10000*rep + season`; bootstrap calibration seeds are `8061214 + rep`, for rep = 0,…,23. Each repetition recomputes aggregate scores, RPSS, win counts and circular-bootstrap endpoints. Comparison envelopes are 4.5 times sqrt(2) times the across-repetition standard deviation. The conservative envelope is not a formal family-wise probability guarantee. Summary and per-issue envelopes, single-run standard deviations and repetition summaries are saved in `results/letter_v8_mc*` and the site result directories. The figure's historical-point jitter uses seed 1.

## Final-paper audit

The catalog contains 1,516 occurrences: 996 in the manuscript and 520 in the supplement. Values were re-extracted from their current TeX lines, with output-key links retained by sentence and table-column role. The two spelled-out monitoring counts are included. Formula constants, heading dates and table-header counts are included; formatting arguments, citation keys, cross-reference commands and the 3.4 in the index name are excluded. Scientific notation is normalized to a numeric value without changing its printed precision.

Declared dates, coordinates, method constants and cited external facts reside in `assets/design_metadata.json`; they are identified separately from computed estimates. Each catalog entry preserves its source line, text context, printed value, precision and output key. Table placeholders retain their catalog indices. The Poisson-boundary count links directly to `letter_v8_rps.json#/new_york/boundary_fits`. `verify` compares the catalog with fresh Rust outputs and writes [PAPER_NUMBERS.md](PAPER_NUMBERS.md) and [PAPER_CHANGES.md](PAPER_CHANGES.md).
