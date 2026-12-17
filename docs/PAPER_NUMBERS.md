# Paper numbers

The catalog inventories 1516 numeric occurrences in the manuscript and supplement, including the spelled-out monitoring counts, after excluding TeX layout instructions, citation keys, and the 3.4 in the index name. 1516 have output-key links. 0 are unavailable from current outputs. 0 links remain ambiguous. Numeric tokens were reviewed against sentence and table-column meanings. Definitions and cited external facts are source declarations, not newly computed results. Static dates, coordinates, source identifiers and method constants are declared separately in `design_metadata.json`; they are not counted as computed estimates.

`assets/paper_number_catalog.json` preserves paragraph/row context and alternative matches. Table S1/S2 links are assigned explicitly by predictor, site and field. Main-text and appendix links are assigned explicitly by sentence and table-column roles. Occurrences that cannot be computed from the archived inputs remain MISSING.

**0 occurrences differ at printed precision.** The catalog was extracted from the final manuscript and unchanged supplement. It includes numbers in headings, equations, table headers, captions and data rows. Output-key links follow their sentence or column roles; the six Poisson-boundary fits map to `letter_v8_rps.json#/new_york/boundary_fits`. The methods specify 20,000 RPS draws and deterministic trend-only NB2 terciles. See [PAPER_CHANGES.md](PAPER_CHANGES.md) and [NUMERICS.md](NUMERICS.md).

| source | occurrences | source SHA-256 |
|---|---:|---|
| Shen_Seasonal_Surge_WAF.tex | 996 | `0603b5cc732b57e4b0c0b46edc26ae32e3a6065e68e5215e90023d5260f80fcd` |
| Shen_Seasonal_Surge_WAF_supplement.tex | 520 | `c39431dae6e4116f2b6a948face1dad6d46ad40b770101818fc7311d9b2eb0e5` |

## Differences at printed precision

| location | paper | Rust | output key | mapping |
|---|---:|---:|---|---|

## Complete occurrence inventory

| location | paper number | Rust output key | Rust value at stated precision | status | mapping |
|---|---:|---|---:|---|---|
| supplement:30 | 25 | new_york/letter_v4b_screen_jas.csv#/oni/n_train | 25 | MATCH | direct |
| supplement:30 | 1.63 | new_york/letter_v4b_screen_jas.csv#/oni/rr_train | 1.63 | MATCH | direct |
| supplement:30 | 0.002 | new_york/letter_v4b_screen_jas.csv#/oni/p_train | 0.002 | MATCH | direct |
| supplement:30 | +0.03 | new_york/letter_v4b_screen_jas.csv#/oni/test_skill | 0.03 | MATCH | direct |
| supplement:30 | +0.26 | new_york/letter_v4b_screen_jas.csv#/oni/loo_skill | 0.26 | MATCH | direct |
| supplement:30 | 2.94 | los_angeles/letter_v4b_screen_jas.csv#/oni/rr_train | 2.94 | MATCH | direct |
| supplement:30 | 0.001 | los_angeles/letter_v4b_screen_jas.csv#/oni/p_train | <0.001 | MATCH | direct |
| supplement:30 | +0.31 | los_angeles/letter_v4b_screen_jas.csv#/oni/test_skill | 0.31 | MATCH | direct |
| supplement:30 | +0.39 | los_angeles/letter_v4b_screen_jas.csv#/oni/loo_skill | 0.39 | MATCH | direct |
| supplement:31 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_portland/n_train | 25 | MATCH | direct |
| supplement:31 | 2.20 | new_york/letter_v4b_screen_jas.csv#/msl_portland/rr_train | 2.20 | MATCH | direct |
| supplement:31 | 0.002 | new_york/letter_v4b_screen_jas.csv#/msl_portland/p_train | 0.002 | MATCH | direct |
| supplement:31 | -2.88 | new_york/letter_v4b_screen_jas.csv#/msl_portland/test_skill | -2.88 | MATCH | direct |
| supplement:31 | +0.02 | new_york/letter_v4b_screen_jas.csv#/msl_portland/loo_skill | 0.02 | MATCH | direct |
| supplement:31 | 0.77 | los_angeles/letter_v4b_screen_jas.csv#/msl_portland/rr_train | 0.77 | MATCH | direct |
| supplement:31 | 0.732 | los_angeles/letter_v4b_screen_jas.csv#/msl_portland/p_train | 0.732 | MATCH | direct |
| supplement:31 | +0.13 | los_angeles/letter_v4b_screen_jas.csv#/msl_portland/test_skill | 0.13 | MATCH | direct |
| supplement:31 | -0.02 | los_angeles/letter_v4b_screen_jas.csv#/msl_portland/loo_skill | -0.02 | MATCH | direct |
| supplement:32 | 25 | new_york/letter_v4b_screen_jas.csv#/pdo_ncei/n_train | 25 | MATCH | direct |
| supplement:32 | 1.50 | new_york/letter_v4b_screen_jas.csv#/pdo_ncei/rr_train | 1.50 | MATCH | direct |
| supplement:32 | 0.003 | new_york/letter_v4b_screen_jas.csv#/pdo_ncei/p_train | 0.003 | MATCH | direct |
| supplement:32 | -0.79 | new_york/letter_v4b_screen_jas.csv#/pdo_ncei/test_skill | -0.79 | MATCH | direct |
| supplement:32 | +0.07 | new_york/letter_v4b_screen_jas.csv#/pdo_ncei/loo_skill | 0.07 | MATCH | direct |
| supplement:32 | 1.31 | los_angeles/letter_v4b_screen_jas.csv#/pdo_ncei/rr_train | 1.31 | MATCH | direct |
| supplement:32 | 0.390 | los_angeles/letter_v4b_screen_jas.csv#/pdo_ncei/p_train | 0.390 | MATCH | direct |
| supplement:32 | +0.26 | los_angeles/letter_v4b_screen_jas.csv#/pdo_ncei/test_skill | 0.26 | MATCH | direct |
| supplement:32 | +0.03 | los_angeles/letter_v4b_screen_jas.csv#/pdo_ncei/loo_skill | 0.03 | MATCH | direct |
| supplement:33 | 25 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/n_train | 25 | MATCH | direct |
| supplement:33 | 1.41 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/rr_train | 1.41 | MATCH | direct |
| supplement:33 | 0.016 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/p_train | 0.016 | MATCH | direct |
| supplement:33 | +0.34 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/test_skill | 0.34 | MATCH | direct |
| supplement:33 | +0.22 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/loo_skill | 0.22 | MATCH | direct |
| supplement:33 | 2.69 | los_angeles/letter_v4b_screen_jas.csv#/nino34_giss/rr_train | 2.69 | MATCH | direct |
| supplement:33 | 0.001 | los_angeles/letter_v4b_screen_jas.csv#/nino34_giss/p_train | <0.001 | MATCH | direct |
| supplement:33 | +0.50 | los_angeles/letter_v4b_screen_jas.csv#/nino34_giss/test_skill | 0.50 | MATCH | direct |
| supplement:33 | +0.41 | los_angeles/letter_v4b_screen_jas.csv#/nino34_giss/loo_skill | 0.41 | MATCH | direct |
| supplement:34 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_atlantic_city/n_train | 25 | MATCH | direct |
| supplement:34 | 2.15 | new_york/letter_v4b_screen_jas.csv#/msl_atlantic_city/rr_train | 2.15 | MATCH | direct |
| supplement:34 | 0.038 | new_york/letter_v4b_screen_jas.csv#/msl_atlantic_city/p_train | 0.038 | MATCH | direct |
| supplement:34 | -0.72 | new_york/letter_v4b_screen_jas.csv#/msl_atlantic_city/test_skill | -0.72 | MATCH | direct |
| supplement:34 | +0.03 | new_york/letter_v4b_screen_jas.csv#/msl_atlantic_city/loo_skill | 0.03 | MATCH | direct |
| supplement:34 | 1.07 | los_angeles/letter_v4b_screen_jas.csv#/msl_atlantic_city/rr_train | 1.07 | MATCH | direct |
| supplement:34 | 0.939 | los_angeles/letter_v4b_screen_jas.csv#/msl_atlantic_city/p_train | 0.939 | MATCH | direct |
| supplement:34 | -0.01 | los_angeles/letter_v4b_screen_jas.csv#/msl_atlantic_city/test_skill | -0.01 | MATCH | direct |
| supplement:34 | -0.03 | los_angeles/letter_v4b_screen_jas.csv#/msl_atlantic_city/loo_skill | -0.03 | MATCH | direct |
| supplement:35 | 24 | new_york/letter_v4b_screen_jas.csv#/msl_boston/n_train | 24 | MATCH | direct |
| supplement:35 | 1.76 | new_york/letter_v4b_screen_jas.csv#/msl_boston/rr_train | 1.76 | MATCH | direct |
| supplement:35 | 0.080 | new_york/letter_v4b_screen_jas.csv#/msl_boston/p_train | 0.080 | MATCH | direct |
| supplement:35 | +0.18 | new_york/letter_v4b_screen_jas.csv#/msl_boston/test_skill | 0.18 | MATCH | direct |
| supplement:35 | +0.01 | new_york/letter_v4b_screen_jas.csv#/msl_boston/loo_skill | 0.01 | MATCH | direct |
| supplement:35 | 0.27 | los_angeles/letter_v4b_screen_jas.csv#/msl_boston/rr_train | 0.27 | MATCH | direct |
| supplement:35 | 0.154 | los_angeles/letter_v4b_screen_jas.csv#/msl_boston/p_train | 0.154 | MATCH | direct |
| supplement:35 | -0.45 | los_angeles/letter_v4b_screen_jas.csv#/msl_boston/test_skill | -0.45 | MATCH | direct |
| supplement:35 | -0.01 | los_angeles/letter_v4b_screen_jas.csv#/msl_boston/loo_skill | -0.01 | MATCH | direct |
| supplement:36 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_sandy_hook/n_train | 25 | MATCH | direct |
| supplement:36 | 1.79 | new_york/letter_v4b_screen_jas.csv#/msl_sandy_hook/rr_train | 1.79 | MATCH | direct |
| supplement:36 | 0.089 | new_york/letter_v4b_screen_jas.csv#/msl_sandy_hook/p_train | 0.089 | MATCH | direct |
| supplement:36 | -0.43 | new_york/letter_v4b_screen_jas.csv#/msl_sandy_hook/test_skill | -0.43 | MATCH | direct |
| supplement:36 | -0.04 | new_york/letter_v4b_screen_jas.csv#/msl_sandy_hook/loo_skill | -0.04 | MATCH | direct |
| supplement:36 | 0.24 | los_angeles/letter_v4b_screen_jas.csv#/msl_sandy_hook/rr_train | 0.24 | MATCH | direct |
| supplement:36 | 0.055 | los_angeles/letter_v4b_screen_jas.csv#/msl_sandy_hook/p_train | 0.055 | MATCH | direct |
| supplement:36 | +0.02 | los_angeles/letter_v4b_screen_jas.csv#/msl_sandy_hook/test_skill | 0.02 | MATCH | direct |
| supplement:36 | +0.03 | los_angeles/letter_v4b_screen_jas.csv#/msl_sandy_hook/loo_skill | 0.03 | MATCH | direct |
| supplement:37 | 24 | new_york/letter_v4b_screen_jas.csv#/msl_montauk/n_train | 24 | MATCH | direct |
| supplement:37 | 1.74 | new_york/letter_v4b_screen_jas.csv#/msl_montauk/rr_train | 1.74 | MATCH | direct |
| supplement:37 | 0.132 | new_york/letter_v4b_screen_jas.csv#/msl_montauk/p_train | 0.132 | MATCH | direct |
| supplement:37 | -0.16 | new_york/letter_v4b_screen_jas.csv#/msl_montauk/test_skill | -0.16 | MATCH | direct |
| supplement:37 | -0.01 | new_york/letter_v4b_screen_jas.csv#/msl_montauk/loo_skill | -0.01 | MATCH | direct |
| supplement:37 | 0.26 | los_angeles/letter_v4b_screen_jas.csv#/msl_montauk/rr_train | 0.26 | MATCH | direct |
| supplement:37 | 0.116 | los_angeles/letter_v4b_screen_jas.csv#/msl_montauk/p_train | 0.116 | MATCH | direct |
| supplement:37 | +0.07 | los_angeles/letter_v4b_screen_jas.csv#/msl_montauk/test_skill | 0.07 | MATCH | direct |
| supplement:37 | +0.02 | los_angeles/letter_v4b_screen_jas.csv#/msl_montauk/loo_skill | 0.02 | MATCH | direct |
| supplement:38 | 25 | new_york/letter_v4b_screen_jas.csv#/subpolar_giss/n_train | 25 | MATCH | direct |
| supplement:38 | 0.84 | new_york/letter_v4b_screen_jas.csv#/subpolar_giss/rr_train | 0.84 | MATCH | direct |
| supplement:38 | 0.156 | new_york/letter_v4b_screen_jas.csv#/subpolar_giss/p_train | 0.156 | MATCH | direct |
| supplement:38 | -1.04 | new_york/letter_v4b_screen_jas.csv#/subpolar_giss/test_skill | -1.04 | MATCH | direct |
| supplement:38 | -0.05 | new_york/letter_v4b_screen_jas.csv#/subpolar_giss/loo_skill | -0.05 | MATCH | direct |
| supplement:38 | 0.66 | los_angeles/letter_v4b_screen_jas.csv#/subpolar_giss/rr_train | 0.66 | MATCH | direct |
| supplement:38 | 0.143 | los_angeles/letter_v4b_screen_jas.csv#/subpolar_giss/p_train | 0.143 | MATCH | direct |
| supplement:38 | -0.62 | los_angeles/letter_v4b_screen_jas.csv#/subpolar_giss/test_skill | -0.62 | MATCH | direct |
| supplement:38 | +0.03 | los_angeles/letter_v4b_screen_jas.csv#/subpolar_giss/loo_skill | 0.03 | MATCH | direct |
| supplement:39 | 15 | new_york/letter_v4b_screen_jas.csv#/msl_bermuda/n_train | 15 | MATCH | direct |
| supplement:39 | 0.78 | new_york/letter_v4b_screen_jas.csv#/msl_bermuda/rr_train | 0.78 | MATCH | direct |
| supplement:39 | 0.183 | new_york/letter_v4b_screen_jas.csv#/msl_bermuda/p_train | 0.183 | MATCH | direct |
| supplement:39 | -0.34 | new_york/letter_v4b_screen_jas.csv#/msl_bermuda/test_skill | -0.34 | MATCH | direct |
| supplement:39 | -0.07 | new_york/letter_v4b_screen_jas.csv#/msl_bermuda/loo_skill | -0.07 | MATCH | direct |
| supplement:39 | 0.89 | los_angeles/letter_v4b_screen_jas.csv#/msl_bermuda/rr_train | 0.89 | MATCH | direct |
| supplement:39 | 0.802 | los_angeles/letter_v4b_screen_jas.csv#/msl_bermuda/p_train | 0.802 | MATCH | direct |
| supplement:39 | +0.00 | los_angeles/letter_v4b_screen_jas.csv#/msl_bermuda/test_skill | 0.00 | MATCH | direct |
| supplement:39 | -0.08 | los_angeles/letter_v4b_screen_jas.csv#/msl_bermuda/loo_skill | -0.08 | MATCH | direct |
| supplement:40 | 25 | new_york/letter_v4b_screen_jas.csv#/natl_giss/n_train | 25 | MATCH | direct |
| supplement:40 | 0.81 | new_york/letter_v4b_screen_jas.csv#/natl_giss/rr_train | 0.81 | MATCH | direct |
| supplement:40 | 0.193 | new_york/letter_v4b_screen_jas.csv#/natl_giss/p_train | 0.193 | MATCH | direct |
| supplement:40 | -0.22 | new_york/letter_v4b_screen_jas.csv#/natl_giss/test_skill | -0.22 | MATCH | direct |
| supplement:40 | -0.04 | new_york/letter_v4b_screen_jas.csv#/natl_giss/loo_skill | -0.04 | MATCH | direct |
| supplement:40 | 0.34 | los_angeles/letter_v4b_screen_jas.csv#/natl_giss/rr_train | 0.34 | MATCH | direct |
| supplement:40 | 0.008 | los_angeles/letter_v4b_screen_jas.csv#/natl_giss/p_train | 0.008 | MATCH | direct |
| supplement:40 | -0.20 | los_angeles/letter_v4b_screen_jas.csv#/natl_giss/test_skill | -0.20 | MATCH | direct |
| supplement:40 | +0.16 | los_angeles/letter_v4b_screen_jas.csv#/natl_giss/loo_skill | 0.16 | MATCH | direct |
| supplement:41 | 25 | new_york/letter_v4b_screen_jas.csv#/pna_cpc/n_train | 25 | MATCH | direct |
| supplement:41 | 1.26 | new_york/letter_v4b_screen_jas.csv#/pna_cpc/rr_train | 1.26 | MATCH | direct |
| supplement:41 | 0.238 | new_york/letter_v4b_screen_jas.csv#/pna_cpc/p_train | 0.238 | MATCH | direct |
| supplement:41 | -0.09 | new_york/letter_v4b_screen_jas.csv#/pna_cpc/test_skill | -0.09 | MATCH | direct |
| supplement:41 | -0.03 | new_york/letter_v4b_screen_jas.csv#/pna_cpc/loo_skill | -0.03 | MATCH | direct |
| supplement:41 | 1.45 | los_angeles/letter_v4b_screen_jas.csv#/pna_cpc/rr_train | 1.45 | MATCH | direct |
| supplement:41 | 0.372 | los_angeles/letter_v4b_screen_jas.csv#/pna_cpc/p_train | 0.372 | MATCH | direct |
| supplement:41 | +0.01 | los_angeles/letter_v4b_screen_jas.csv#/pna_cpc/test_skill | 0.01 | MATCH | direct |
| supplement:41 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/pna_cpc/loo_skill | -0.05 | MATCH | direct |
| supplement:42 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_charleston/n_train | 25 | MATCH | direct |
| supplement:42 | 1.22 | new_york/letter_v4b_screen_jas.csv#/msl_charleston/rr_train | 1.22 | MATCH | direct |
| supplement:42 | 0.249 | new_york/letter_v4b_screen_jas.csv#/msl_charleston/p_train | 0.249 | MATCH | direct |
| supplement:42 | -0.09 | new_york/letter_v4b_screen_jas.csv#/msl_charleston/test_skill | -0.09 | MATCH | direct |
| supplement:42 | +0.00 | new_york/letter_v4b_screen_jas.csv#/msl_charleston/loo_skill | 0.00 | MATCH | direct |
| supplement:42 | 1.34 | los_angeles/letter_v4b_screen_jas.csv#/msl_charleston/rr_train | 1.34 | MATCH | direct |
| supplement:42 | 0.440 | los_angeles/letter_v4b_screen_jas.csv#/msl_charleston/p_train | 0.440 | MATCH | direct |
| supplement:42 | -0.03 | los_angeles/letter_v4b_screen_jas.csv#/msl_charleston/test_skill | -0.03 | MATCH | direct |
| supplement:42 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/msl_charleston/loo_skill | -0.05 | MATCH | direct |
| supplement:43 | 25 | new_york/letter_v4b_screen_jas.csv#/wind_ne_power/n_train | 25 | MATCH | direct |
| supplement:43 | 1.32 | new_york/letter_v4b_screen_jas.csv#/wind_ne_power/rr_train | 1.32 | MATCH | direct |
| supplement:43 | 0.320 | new_york/letter_v4b_screen_jas.csv#/wind_ne_power/p_train | 0.320 | MATCH | direct |
| supplement:43 | -0.04 | new_york/letter_v4b_screen_jas.csv#/wind_ne_power/test_skill | -0.04 | MATCH | direct |
| supplement:43 | -0.03 | new_york/letter_v4b_screen_jas.csv#/wind_ne_power/loo_skill | -0.03 | MATCH | direct |
| supplement:43 | 1.01 | los_angeles/letter_v4b_screen_jas.csv#/wind_ne_power/rr_train | 1.01 | MATCH | direct |
| supplement:43 | 0.993 | los_angeles/letter_v4b_screen_jas.csv#/wind_ne_power/p_train | 0.993 | MATCH | direct |
| supplement:43 | +0.00 | los_angeles/letter_v4b_screen_jas.csv#/wind_ne_power/test_skill | 0.00 | MATCH | direct |
| supplement:43 | -0.04 | los_angeles/letter_v4b_screen_jas.csv#/wind_ne_power/loo_skill | -0.04 | MATCH | direct |
| supplement:44 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_sewells_point/n_train | 25 | MATCH | direct |
| supplement:44 | 1.30 | new_york/letter_v4b_screen_jas.csv#/msl_sewells_point/rr_train | 1.30 | MATCH | direct |
| supplement:44 | 0.329 | new_york/letter_v4b_screen_jas.csv#/msl_sewells_point/p_train | 0.329 | MATCH | direct |
| supplement:44 | -0.08 | new_york/letter_v4b_screen_jas.csv#/msl_sewells_point/test_skill | -0.08 | MATCH | direct |
| supplement:44 | -0.03 | new_york/letter_v4b_screen_jas.csv#/msl_sewells_point/loo_skill | -0.03 | MATCH | direct |
| supplement:44 | 0.82 | los_angeles/letter_v4b_screen_jas.csv#/msl_sewells_point/rr_train | 0.82 | MATCH | direct |
| supplement:44 | 0.740 | los_angeles/letter_v4b_screen_jas.csv#/msl_sewells_point/p_train | 0.740 | MATCH | direct |
| supplement:44 | -0.02 | los_angeles/letter_v4b_screen_jas.csv#/msl_sewells_point/test_skill | -0.02 | MATCH | direct |
| supplement:44 | -0.03 | los_angeles/letter_v4b_screen_jas.csv#/msl_sewells_point/loo_skill | -0.03 | MATCH | direct |
| supplement:45 | 25 | new_york/letter_v4b_screen_jas.csv#/qbo_cpc/n_train | 25 | MATCH | direct |
| supplement:45 | 1.09 | new_york/letter_v4b_screen_jas.csv#/qbo_cpc/rr_train | 1.09 | MATCH | direct |
| supplement:45 | 0.371 | new_york/letter_v4b_screen_jas.csv#/qbo_cpc/p_train | 0.371 | MATCH | direct |
| supplement:45 | -0.02 | new_york/letter_v4b_screen_jas.csv#/qbo_cpc/test_skill | -0.02 | MATCH | direct |
| supplement:45 | -0.03 | new_york/letter_v4b_screen_jas.csv#/qbo_cpc/loo_skill | -0.03 | MATCH | direct |
| supplement:45 | 1.14 | los_angeles/letter_v4b_screen_jas.csv#/qbo_cpc/rr_train | 1.14 | MATCH | direct |
| supplement:45 | 0.587 | los_angeles/letter_v4b_screen_jas.csv#/qbo_cpc/p_train | 0.587 | MATCH | direct |
| supplement:45 | +0.02 | los_angeles/letter_v4b_screen_jas.csv#/qbo_cpc/test_skill | 0.02 | MATCH | direct |
| supplement:45 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/qbo_cpc/loo_skill | -0.05 | MATCH | direct |
| supplement:46 | 25 | new_york/letter_v4b_screen_jas.csv#/nao_cpc/n_train | 25 | MATCH | direct |
| supplement:46 | 1.15 | new_york/letter_v4b_screen_jas.csv#/nao_cpc/rr_train | 1.15 | MATCH | direct |
| supplement:46 | 0.502 | new_york/letter_v4b_screen_jas.csv#/nao_cpc/p_train | 0.502 | MATCH | direct |
| supplement:46 | -0.35 | new_york/letter_v4b_screen_jas.csv#/nao_cpc/test_skill | -0.35 | MATCH | direct |
| supplement:46 | -0.03 | new_york/letter_v4b_screen_jas.csv#/nao_cpc/loo_skill | -0.03 | MATCH | direct |
| supplement:46 | 2.86 | los_angeles/letter_v4b_screen_jas.csv#/nao_cpc/rr_train | 2.86 | MATCH | direct |
| supplement:46 | 0.031 | los_angeles/letter_v4b_screen_jas.csv#/nao_cpc/p_train | 0.031 | MATCH | direct |
| supplement:46 | -2.03 | los_angeles/letter_v4b_screen_jas.csv#/nao_cpc/test_skill | -2.03 | MATCH | direct |
| supplement:46 | -0.06 | los_angeles/letter_v4b_screen_jas.csv#/nao_cpc/loo_skill | -0.06 | MATCH | direct |
| supplement:47 | 25 | new_york/letter_v4b_screen_jas.csv#/slp_nybight_power/n_train | 25 | MATCH | direct |
| supplement:47 | 1.29 | new_york/letter_v4b_screen_jas.csv#/slp_nybight_power/rr_train | 1.29 | MATCH | direct |
| supplement:47 | 0.542 | new_york/letter_v4b_screen_jas.csv#/slp_nybight_power/p_train | 0.542 | MATCH | direct |
| supplement:47 | -0.38 | new_york/letter_v4b_screen_jas.csv#/slp_nybight_power/test_skill | -0.38 | MATCH | direct |
| supplement:47 | -0.03 | new_york/letter_v4b_screen_jas.csv#/slp_nybight_power/loo_skill | -0.03 | MATCH | direct |
| supplement:47 | 1.88 | los_angeles/letter_v4b_screen_jas.csv#/slp_nybight_power/rr_train | 1.88 | MATCH | direct |
| supplement:47 | 0.492 | los_angeles/letter_v4b_screen_jas.csv#/slp_nybight_power/p_train | 0.492 | MATCH | direct |
| supplement:47 | -0.29 | los_angeles/letter_v4b_screen_jas.csv#/slp_nybight_power/test_skill | -0.29 | MATCH | direct |
| supplement:47 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/slp_nybight_power/loo_skill | -0.05 | MATCH | direct |
| supplement:48 | 25 | new_york/letter_v4b_screen_jas.csv#/polar_slp_power/n_train | 25 | MATCH | direct |
| supplement:48 | 1.13 | new_york/letter_v4b_screen_jas.csv#/polar_slp_power/rr_train | 1.13 | MATCH | direct |
| supplement:48 | 0.588 | new_york/letter_v4b_screen_jas.csv#/polar_slp_power/p_train | 0.588 | MATCH | direct |
| supplement:48 | +0.07 | new_york/letter_v4b_screen_jas.csv#/polar_slp_power/test_skill | 0.07 | MATCH | direct |
| supplement:48 | -0.02 | new_york/letter_v4b_screen_jas.csv#/polar_slp_power/loo_skill | -0.02 | MATCH | direct |
| supplement:48 | 0.59 | los_angeles/letter_v4b_screen_jas.csv#/polar_slp_power/rr_train | 0.59 | MATCH | direct |
| supplement:48 | 0.274 | los_angeles/letter_v4b_screen_jas.csv#/polar_slp_power/p_train | 0.274 | MATCH | direct |
| supplement:48 | -0.28 | los_angeles/letter_v4b_screen_jas.csv#/polar_slp_power/test_skill | -0.28 | MATCH | direct |
| supplement:48 | -0.07 | los_angeles/letter_v4b_screen_jas.csv#/polar_slp_power/loo_skill | -0.07 | MATCH | direct |
| supplement:49 | 21 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/n_train | 21 | MATCH | direct |
| supplement:49 | 1.06 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/rr_train | 1.06 | MATCH | direct |
| supplement:49 | 0.659 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/p_train | 0.659 | MATCH | direct |
| supplement:49 | -0.18 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/test_skill | -0.18 | MATCH | direct |
| supplement:49 | -0.04 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/loo_skill | -0.04 | MATCH | direct |
| supplement:49 | 0.72 | los_angeles/letter_v4b_screen_jas.csv#/previous_winter_count/rr_train | 0.72 | MATCH | direct |
| supplement:49 | 0.310 | los_angeles/letter_v4b_screen_jas.csv#/previous_winter_count/p_train | 0.310 | MATCH | direct |
| supplement:49 | -0.03 | los_angeles/letter_v4b_screen_jas.csv#/previous_winter_count/test_skill | -0.03 | MATCH | direct |
| supplement:49 | -0.02 | los_angeles/letter_v4b_screen_jas.csv#/previous_winter_count/loo_skill | -0.02 | MATCH | direct |
| supplement:50 | 25 | new_york/letter_v4b_screen_jas.csv#/nao_power/n_train | 25 | MATCH | direct |
| supplement:50 | 1.10 | new_york/letter_v4b_screen_jas.csv#/nao_power/rr_train | 1.10 | MATCH | direct |
| supplement:50 | 0.706 | new_york/letter_v4b_screen_jas.csv#/nao_power/p_train | 0.706 | MATCH | direct |
| supplement:50 | -0.17 | new_york/letter_v4b_screen_jas.csv#/nao_power/test_skill | -0.17 | MATCH | direct |
| supplement:50 | -0.01 | new_york/letter_v4b_screen_jas.csv#/nao_power/loo_skill | -0.01 | MATCH | direct |
| supplement:50 | 1.72 | los_angeles/letter_v4b_screen_jas.csv#/nao_power/rr_train | 1.72 | MATCH | direct |
| supplement:50 | 0.380 | los_angeles/letter_v4b_screen_jas.csv#/nao_power/p_train | 0.380 | MATCH | direct |
| supplement:50 | -0.47 | los_angeles/letter_v4b_screen_jas.csv#/nao_power/test_skill | -0.47 | MATCH | direct |
| supplement:50 | -0.04 | los_angeles/letter_v4b_screen_jas.csv#/nao_power/loo_skill | -0.04 | MATCH | direct |
| supplement:51 | 25 | new_york/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/n_train | 25 | MATCH | direct |
| supplement:51 | 0.94 | new_york/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/rr_train | 0.94 | MATCH | direct |
| supplement:51 | 0.780 | new_york/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/p_train | 0.780 | MATCH | direct |
| supplement:51 | +0.04 | new_york/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/test_skill | 0.04 | MATCH | direct |
| supplement:51 | -0.04 | new_york/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/loo_skill | -0.04 | MATCH | direct |
| supplement:51 | 0.37 | los_angeles/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/rr_train | 0.37 | MATCH | direct |
| supplement:51 | 0.038 | los_angeles/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/p_train | 0.038 | MATCH | direct |
| supplement:51 | -0.17 | los_angeles/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/test_skill | -0.17 | MATCH | direct |
| supplement:51 | +0.06 | los_angeles/letter_v4b_screen_jas.csv#/nwatl_shelf_giss/loo_skill | 0.06 | MATCH | direct |
| supplement:52 | 25 | new_york/letter_v4b_screen_jas.csv#/trop_natl_giss/n_train | 25 | MATCH | direct |
| supplement:52 | 0.96 | new_york/letter_v4b_screen_jas.csv#/trop_natl_giss/rr_train | 0.96 | MATCH | direct |
| supplement:52 | 0.791 | new_york/letter_v4b_screen_jas.csv#/trop_natl_giss/p_train | 0.791 | MATCH | direct |
| supplement:52 | -0.03 | new_york/letter_v4b_screen_jas.csv#/trop_natl_giss/test_skill | -0.03 | MATCH | direct |
| supplement:52 | -0.04 | new_york/letter_v4b_screen_jas.csv#/trop_natl_giss/loo_skill | -0.04 | MATCH | direct |
| supplement:52 | 0.48 | los_angeles/letter_v4b_screen_jas.csv#/trop_natl_giss/rr_train | 0.48 | MATCH | direct |
| supplement:52 | 0.030 | los_angeles/letter_v4b_screen_jas.csv#/trop_natl_giss/p_train | 0.030 | MATCH | direct |
| supplement:52 | -0.25 | los_angeles/letter_v4b_screen_jas.csv#/trop_natl_giss/test_skill | -0.25 | MATCH | direct |
| supplement:52 | +0.06 | los_angeles/letter_v4b_screen_jas.csv#/trop_natl_giss/loo_skill | 0.06 | MATCH | direct |
| supplement:53 | 25 | new_york/letter_v4b_screen_jas.csv#/msl_key_west/n_train | 25 | MATCH | direct |
| supplement:53 | 1.04 | new_york/letter_v4b_screen_jas.csv#/msl_key_west/rr_train | 1.04 | MATCH | direct |
| supplement:53 | 0.810 | new_york/letter_v4b_screen_jas.csv#/msl_key_west/p_train | 0.810 | MATCH | direct |
| supplement:53 | +0.01 | new_york/letter_v4b_screen_jas.csv#/msl_key_west/test_skill | 0.01 | MATCH | direct |
| supplement:53 | -0.03 | new_york/letter_v4b_screen_jas.csv#/msl_key_west/loo_skill | -0.03 | MATCH | direct |
| supplement:53 | 1.32 | los_angeles/letter_v4b_screen_jas.csv#/msl_key_west/rr_train | 1.32 | MATCH | direct |
| supplement:53 | 0.479 | los_angeles/letter_v4b_screen_jas.csv#/msl_key_west/p_train | 0.479 | MATCH | direct |
| supplement:53 | +0.05 | los_angeles/letter_v4b_screen_jas.csv#/msl_key_west/test_skill | 0.05 | MATCH | direct |
| supplement:53 | -0.06 | los_angeles/letter_v4b_screen_jas.csv#/msl_key_west/loo_skill | -0.06 | MATCH | direct |
| supplement:54 | 25 | new_york/letter_v4b_screen_jas.csv#/seaice_arctic/n_train | 25 | MATCH | direct |
| supplement:54 | 0.97 | new_york/letter_v4b_screen_jas.csv#/seaice_arctic/rr_train | 0.97 | MATCH | direct |
| supplement:54 | 0.835 | new_york/letter_v4b_screen_jas.csv#/seaice_arctic/p_train | 0.835 | MATCH | direct |
| supplement:54 | +0.02 | new_york/letter_v4b_screen_jas.csv#/seaice_arctic/test_skill | 0.02 | MATCH | direct |
| supplement:54 | -0.04 | new_york/letter_v4b_screen_jas.csv#/seaice_arctic/loo_skill | -0.04 | MATCH | direct |
| supplement:54 | 1.25 | los_angeles/letter_v4b_screen_jas.csv#/seaice_arctic/rr_train | 1.25 | MATCH | direct |
| supplement:54 | 0.578 | los_angeles/letter_v4b_screen_jas.csv#/seaice_arctic/p_train | 0.578 | MATCH | direct |
| supplement:54 | +0.04 | los_angeles/letter_v4b_screen_jas.csv#/seaice_arctic/test_skill | 0.04 | MATCH | direct |
| supplement:54 | -0.02 | los_angeles/letter_v4b_screen_jas.csv#/seaice_arctic/loo_skill | -0.02 | MATCH | direct |
| supplement:55 | 25 | new_york/letter_v4b_screen_jas.csv#/storminess_power/n_train | 25 | MATCH | direct |
| supplement:55 | 0.94 | new_york/letter_v4b_screen_jas.csv#/storminess_power/rr_train | 0.94 | MATCH | direct |
| supplement:55 | 0.840 | new_york/letter_v4b_screen_jas.csv#/storminess_power/p_train | 0.840 | MATCH | direct |
| supplement:55 | -0.01 | new_york/letter_v4b_screen_jas.csv#/storminess_power/test_skill | -0.01 | MATCH | direct |
| supplement:55 | -0.07 | new_york/letter_v4b_screen_jas.csv#/storminess_power/loo_skill | -0.07 | MATCH | direct |
| supplement:55 | 1.55 | los_angeles/letter_v4b_screen_jas.csv#/storminess_power/rr_train | 1.55 | MATCH | direct |
| supplement:55 | 0.526 | los_angeles/letter_v4b_screen_jas.csv#/storminess_power/p_train | 0.526 | MATCH | direct |
| supplement:55 | +0.02 | los_angeles/letter_v4b_screen_jas.csv#/storminess_power/test_skill | 0.02 | MATCH | direct |
| supplement:55 | -0.09 | los_angeles/letter_v4b_screen_jas.csv#/storminess_power/loo_skill | -0.09 | MATCH | direct |
| supplement:56 | 25 | new_york/letter_v4b_screen_jas.csv#/npi_power/n_train | 25 | MATCH | direct |
| supplement:56 | 1.05 | new_york/letter_v4b_screen_jas.csv#/npi_power/rr_train | 1.05 | MATCH | direct |
| supplement:56 | 0.903 | new_york/letter_v4b_screen_jas.csv#/npi_power/p_train | 0.903 | MATCH | direct |
| supplement:56 | -0.01 | new_york/letter_v4b_screen_jas.csv#/npi_power/test_skill | -0.01 | MATCH | direct |
| supplement:56 | -0.06 | new_york/letter_v4b_screen_jas.csv#/npi_power/loo_skill | -0.06 | MATCH | direct |
| supplement:56 | 0.17 | los_angeles/letter_v4b_screen_jas.csv#/npi_power/rr_train | 0.17 | MATCH | direct |
| supplement:56 | 0.039 | los_angeles/letter_v4b_screen_jas.csv#/npi_power/p_train | 0.039 | MATCH | direct |
| supplement:56 | -0.45 | los_angeles/letter_v4b_screen_jas.csv#/npi_power/test_skill | -0.45 | MATCH | direct |
| supplement:56 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/npi_power/loo_skill | -0.05 | MATCH | direct |
| supplement:57 | 23 | new_york/letter_v4b_screen_jas.csv#/hudson_flow/n_train | 23 | MATCH | direct |
| supplement:57 | 1.04 | new_york/letter_v4b_screen_jas.csv#/hudson_flow/rr_train | 1.04 | MATCH | direct |
| supplement:57 | 0.909 | new_york/letter_v4b_screen_jas.csv#/hudson_flow/p_train | 0.909 | MATCH | direct |
| supplement:57 | -0.01 | new_york/letter_v4b_screen_jas.csv#/hudson_flow/test_skill | -0.01 | MATCH | direct |
| supplement:57 | -0.04 | new_york/letter_v4b_screen_jas.csv#/hudson_flow/loo_skill | -0.04 | MATCH | direct |
| supplement:57 | 1.19 | los_angeles/letter_v4b_screen_jas.csv#/hudson_flow/rr_train | 1.19 | MATCH | direct |
| supplement:57 | 0.823 | los_angeles/letter_v4b_screen_jas.csv#/hudson_flow/p_train | 0.823 | MATCH | direct |
| supplement:57 | -0.03 | los_angeles/letter_v4b_screen_jas.csv#/hudson_flow/test_skill | -0.03 | MATCH | direct |
| supplement:57 | -0.06 | los_angeles/letter_v4b_screen_jas.csv#/hudson_flow/loo_skill | -0.06 | MATCH | direct |
| supplement:58 | 25 | new_york/letter_v4b_screen_jas.csv#/ao_cpc/n_train | 25 | MATCH | direct |
| supplement:58 | 0.98 | new_york/letter_v4b_screen_jas.csv#/ao_cpc/rr_train | 0.98 | MATCH | direct |
| supplement:58 | 0.969 | new_york/letter_v4b_screen_jas.csv#/ao_cpc/p_train | 0.969 | MATCH | direct |
| supplement:58 | +0.01 | new_york/letter_v4b_screen_jas.csv#/ao_cpc/test_skill | 0.01 | MATCH | direct |
| supplement:58 | -0.04 | new_york/letter_v4b_screen_jas.csv#/ao_cpc/loo_skill | -0.04 | MATCH | direct |
| supplement:58 | 1.90 | los_angeles/letter_v4b_screen_jas.csv#/ao_cpc/rr_train | 1.90 | MATCH | direct |
| supplement:58 | 0.511 | los_angeles/letter_v4b_screen_jas.csv#/ao_cpc/p_train | 0.511 | MATCH | direct |
| supplement:58 | -0.28 | los_angeles/letter_v4b_screen_jas.csv#/ao_cpc/test_skill | -0.28 | MATCH | direct |
| supplement:58 | -0.05 | los_angeles/letter_v4b_screen_jas.csv#/ao_cpc/loo_skill | -0.05 | MATCH | direct |
| supplement:73 | 25 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/n_train | 25 | MATCH | direct |
| supplement:73 | 1.64 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/rr_train | 1.64 | MATCH | direct |
| supplement:73 | 0.001 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/p_train | <0.001 | MATCH | direct |
| supplement:73 | +0.21 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/test_skill | 0.21 | MATCH | direct |
| supplement:73 | +0.26 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/loo_skill | 0.26 | MATCH | direct |
| supplement:73 | 2.30 | los_angeles/letter_v4_screen_june.csv#/msl_sewells_point/rr_train | 2.30 | MATCH | direct |
| supplement:73 | 0.020 | los_angeles/letter_v4_screen_june.csv#/msl_sewells_point/p_train | 0.020 | MATCH | direct |
| supplement:73 | -0.12 | los_angeles/letter_v4_screen_june.csv#/msl_sewells_point/test_skill | -0.12 | MATCH | direct |
| supplement:73 | +0.08 | los_angeles/letter_v4_screen_june.csv#/msl_sewells_point/loo_skill | 0.08 | MATCH | direct |
| supplement:74 | 25 | new_york/letter_v4_screen_june.csv#/nino34_giss/n_train | 25 | MATCH | direct |
| supplement:74 | 1.70 | new_york/letter_v4_screen_june.csv#/nino34_giss/rr_train | 1.70 | MATCH | direct |
| supplement:74 | 0.001 | new_york/letter_v4_screen_june.csv#/nino34_giss/p_train | <0.001 | MATCH | direct |
| supplement:74 | +0.21 | new_york/letter_v4_screen_june.csv#/nino34_giss/test_skill | 0.21 | MATCH | direct |
| supplement:74 | +0.30 | new_york/letter_v4_screen_june.csv#/nino34_giss/loo_skill | 0.30 | MATCH | direct |
| supplement:74 | 3.45 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/rr_train | 3.45 | MATCH | direct |
| supplement:74 | 0.001 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/p_train | <0.001 | MATCH | direct |
| supplement:74 | +0.44 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/test_skill | 0.44 | MATCH | direct |
| supplement:74 | +0.37 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/loo_skill | 0.37 | MATCH | direct |
| supplement:75 | 25 | new_york/letter_v4_screen_june.csv#/msl_charleston/n_train | 25 | MATCH | direct |
| supplement:75 | 1.38 | new_york/letter_v4_screen_june.csv#/msl_charleston/rr_train | 1.38 | MATCH | direct |
| supplement:75 | 0.001 | new_york/letter_v4_screen_june.csv#/msl_charleston/p_train | 0.001 | MATCH | direct |
| supplement:75 | -0.32 | new_york/letter_v4_screen_june.csv#/msl_charleston/test_skill | -0.32 | MATCH | direct |
| supplement:75 | +0.25 | new_york/letter_v4_screen_june.csv#/msl_charleston/loo_skill | 0.25 | MATCH | direct |
| supplement:75 | 1.76 | los_angeles/letter_v4_screen_june.csv#/msl_charleston/rr_train | 1.76 | MATCH | direct |
| supplement:75 | 0.025 | los_angeles/letter_v4_screen_june.csv#/msl_charleston/p_train | 0.025 | MATCH | direct |
| supplement:75 | -0.74 | los_angeles/letter_v4_screen_june.csv#/msl_charleston/test_skill | -0.74 | MATCH | direct |
| supplement:75 | +0.04 | los_angeles/letter_v4_screen_june.csv#/msl_charleston/loo_skill | 0.04 | MATCH | direct |
| supplement:76 | 25 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/n_train | 25 | MATCH | direct |
| supplement:76 | 1.56 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/rr_train | 1.56 | MATCH | direct |
| supplement:76 | 0.002 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/p_train | 0.002 | MATCH | direct |
| supplement:76 | +0.04 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/test_skill | 0.04 | MATCH | direct |
| supplement:76 | +0.19 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/loo_skill | 0.19 | MATCH | direct |
| supplement:76 | 2.21 | los_angeles/letter_v4_screen_june.csv#/msl_atlantic_city/rr_train | 2.21 | MATCH | direct |
| supplement:76 | 0.022 | los_angeles/letter_v4_screen_june.csv#/msl_atlantic_city/p_train | 0.022 | MATCH | direct |
| supplement:76 | -0.30 | los_angeles/letter_v4_screen_june.csv#/msl_atlantic_city/test_skill | -0.30 | MATCH | direct |
| supplement:76 | +0.05 | los_angeles/letter_v4_screen_june.csv#/msl_atlantic_city/loo_skill | 0.05 | MATCH | direct |
| supplement:77 | 25 | new_york/letter_v4_screen_june.csv#/msl_sandy_hook/n_train | 25 | MATCH | direct |
| supplement:77 | 1.57 | new_york/letter_v4_screen_june.csv#/msl_sandy_hook/rr_train | 1.57 | MATCH | direct |
| supplement:77 | 0.003 | new_york/letter_v4_screen_june.csv#/msl_sandy_hook/p_train | 0.003 | MATCH | direct |
| supplement:77 | -0.07 | new_york/letter_v4_screen_june.csv#/msl_sandy_hook/test_skill | -0.07 | MATCH | direct |
| supplement:77 | +0.14 | new_york/letter_v4_screen_june.csv#/msl_sandy_hook/loo_skill | 0.14 | MATCH | direct |
| supplement:77 | 2.06 | los_angeles/letter_v4_screen_june.csv#/msl_sandy_hook/rr_train | 2.06 | MATCH | direct |
| supplement:77 | 0.072 | los_angeles/letter_v4_screen_june.csv#/msl_sandy_hook/p_train | 0.072 | MATCH | direct |
| supplement:77 | -0.32 | los_angeles/letter_v4_screen_june.csv#/msl_sandy_hook/test_skill | -0.32 | MATCH | direct |
| supplement:77 | -0.02 | los_angeles/letter_v4_screen_june.csv#/msl_sandy_hook/loo_skill | -0.02 | MATCH | direct |
| supplement:78 | 25 | new_york/letter_v4_screen_june.csv#/oni/n_train | 25 | MATCH | direct |
| supplement:78 | 1.59 | new_york/letter_v4_screen_june.csv#/oni/rr_train | 1.59 | MATCH | direct |
| supplement:78 | 0.003 | new_york/letter_v4_screen_june.csv#/oni/p_train | 0.003 | MATCH | direct |
| supplement:78 | -0.51 | new_york/letter_v4_screen_june.csv#/oni/test_skill | -0.51 | MATCH | direct |
| supplement:78 | +0.16 | new_york/letter_v4_screen_june.csv#/oni/loo_skill | 0.16 | MATCH | direct |
| supplement:78 | 2.28 | los_angeles/letter_v4_screen_june.csv#/oni/rr_train | 2.28 | MATCH | direct |
| supplement:78 | 0.031 | los_angeles/letter_v4_screen_june.csv#/oni/p_train | 0.031 | MATCH | direct |
| supplement:78 | +0.00 | los_angeles/letter_v4_screen_june.csv#/oni/test_skill | 0.00 | MATCH | direct |
| supplement:78 | +0.18 | los_angeles/letter_v4_screen_june.csv#/oni/loo_skill | 0.18 | MATCH | direct |
| supplement:79 | 25 | new_york/letter_v4_screen_june.csv#/pna_cpc/n_train | 25 | MATCH | direct |
| supplement:79 | 1.40 | new_york/letter_v4_screen_june.csv#/pna_cpc/rr_train | 1.40 | MATCH | direct |
| supplement:79 | 0.006 | new_york/letter_v4_screen_june.csv#/pna_cpc/p_train | 0.006 | MATCH | direct |
| supplement:79 | -1.58 | new_york/letter_v4_screen_june.csv#/pna_cpc/test_skill | -1.58 | MATCH | direct |
| supplement:79 | +0.08 | new_york/letter_v4_screen_june.csv#/pna_cpc/loo_skill | 0.08 | MATCH | direct |
| supplement:79 | 1.11 | los_angeles/letter_v4_screen_june.csv#/pna_cpc/rr_train | 1.11 | MATCH | direct |
| supplement:79 | 0.731 | los_angeles/letter_v4_screen_june.csv#/pna_cpc/p_train | 0.731 | MATCH | direct |
| supplement:79 | -0.08 | los_angeles/letter_v4_screen_june.csv#/pna_cpc/test_skill | -0.08 | MATCH | direct |
| supplement:79 | -0.08 | los_angeles/letter_v4_screen_june.csv#/pna_cpc/loo_skill | -0.08 | MATCH | direct |
| supplement:80 | 25 | new_york/letter_v4_screen_june.csv#/npi_power/n_train | 25 | MATCH | direct |
| supplement:80 | 0.60 | new_york/letter_v4_screen_june.csv#/npi_power/rr_train | 0.60 | MATCH | direct |
| supplement:80 | 0.009 | new_york/letter_v4_screen_june.csv#/npi_power/p_train | 0.009 | MATCH | direct |
| supplement:80 | -1.35 | new_york/letter_v4_screen_june.csv#/npi_power/test_skill | -1.35 | MATCH | direct |
| supplement:80 | +0.03 | new_york/letter_v4_screen_june.csv#/npi_power/loo_skill | 0.03 | MATCH | direct |
| supplement:80 | 0.54 | los_angeles/letter_v4_screen_june.csv#/npi_power/rr_train | 0.54 | MATCH | direct |
| supplement:80 | 0.256 | los_angeles/letter_v4_screen_june.csv#/npi_power/p_train | 0.256 | MATCH | direct |
| supplement:80 | -0.46 | los_angeles/letter_v4_screen_june.csv#/npi_power/test_skill | -0.46 | MATCH | direct |
| supplement:80 | -0.01 | los_angeles/letter_v4_screen_june.csv#/npi_power/loo_skill | -0.01 | MATCH | direct |
| supplement:81 | 22 | new_york/letter_v4_screen_june.csv#/msl_montauk/n_train | 22 | MATCH | direct |
| supplement:81 | 1.63 | new_york/letter_v4_screen_june.csv#/msl_montauk/rr_train | 1.63 | MATCH | direct |
| supplement:81 | 0.014 | new_york/letter_v4_screen_june.csv#/msl_montauk/p_train | 0.014 | MATCH | direct |
| supplement:81 | -0.13 | new_york/letter_v4_screen_june.csv#/msl_montauk/test_skill | -0.13 | MATCH | direct |
| supplement:81 | +0.07 | new_york/letter_v4_screen_june.csv#/msl_montauk/loo_skill | 0.07 | MATCH | direct |
| supplement:81 | 2.97 | los_angeles/letter_v4_screen_june.csv#/msl_montauk/rr_train | 2.97 | MATCH | direct |
| supplement:81 | 0.014 | los_angeles/letter_v4_screen_june.csv#/msl_montauk/p_train | 0.014 | MATCH | direct |
| supplement:81 | -0.64 | los_angeles/letter_v4_screen_june.csv#/msl_montauk/test_skill | -0.64 | MATCH | direct |
| supplement:81 | -0.01 | los_angeles/letter_v4_screen_june.csv#/msl_montauk/loo_skill | -0.01 | MATCH | direct |
| supplement:82 | 25 | new_york/letter_v4_screen_june.csv#/msl_boston/n_train | 25 | MATCH | direct |
| supplement:82 | 1.39 | new_york/letter_v4_screen_june.csv#/msl_boston/rr_train | 1.39 | MATCH | direct |
| supplement:82 | 0.023 | new_york/letter_v4_screen_june.csv#/msl_boston/p_train | 0.023 | MATCH | direct |
| supplement:82 | -0.03 | new_york/letter_v4_screen_june.csv#/msl_boston/test_skill | -0.03 | MATCH | direct |
| supplement:82 | +0.09 | new_york/letter_v4_screen_june.csv#/msl_boston/loo_skill | 0.09 | MATCH | direct |
| supplement:82 | 1.81 | los_angeles/letter_v4_screen_june.csv#/msl_boston/rr_train | 1.81 | MATCH | direct |
| supplement:82 | 0.129 | los_angeles/letter_v4_screen_june.csv#/msl_boston/p_train | 0.129 | MATCH | direct |
| supplement:82 | -0.34 | los_angeles/letter_v4_screen_june.csv#/msl_boston/test_skill | -0.34 | MATCH | direct |
| supplement:82 | -0.04 | los_angeles/letter_v4_screen_june.csv#/msl_boston/loo_skill | -0.04 | MATCH | direct |
| supplement:83 | 15 | new_york/letter_v4_screen_june.csv#/msl_bermuda/n_train | 15 | MATCH | direct |
| supplement:83 | 1.42 | new_york/letter_v4_screen_june.csv#/msl_bermuda/rr_train | 1.42 | MATCH | direct |
| supplement:83 | 0.040 | new_york/letter_v4_screen_june.csv#/msl_bermuda/p_train | 0.040 | MATCH | direct |
| supplement:83 | -0.52 | new_york/letter_v4_screen_june.csv#/msl_bermuda/test_skill | -0.52 | MATCH | direct |
| supplement:83 | +0.10 | new_york/letter_v4_screen_june.csv#/msl_bermuda/loo_skill | 0.10 | MATCH | direct |
| supplement:83 | 3.28 | los_angeles/letter_v4_screen_june.csv#/msl_bermuda/rr_train | 3.28 | MATCH | direct |
| supplement:83 | 0.003 | los_angeles/letter_v4_screen_june.csv#/msl_bermuda/p_train | 0.003 | MATCH | direct |
| supplement:83 | -3.10 | los_angeles/letter_v4_screen_june.csv#/msl_bermuda/test_skill | -3.10 | MATCH | direct |
| supplement:83 | +0.14 | los_angeles/letter_v4_screen_june.csv#/msl_bermuda/loo_skill | 0.14 | MATCH | direct |
| supplement:84 | 25 | new_york/letter_v4_screen_june.csv#/wind_ne_power/n_train | 25 | MATCH | direct |
| supplement:84 | 1.28 | new_york/letter_v4_screen_june.csv#/wind_ne_power/rr_train | 1.28 | MATCH | direct |
| supplement:84 | 0.051 | new_york/letter_v4_screen_june.csv#/wind_ne_power/p_train | 0.051 | MATCH | direct |
| supplement:84 | +0.25 | new_york/letter_v4_screen_june.csv#/wind_ne_power/test_skill | 0.25 | MATCH | direct |
| supplement:84 | +0.15 | new_york/letter_v4_screen_june.csv#/wind_ne_power/loo_skill | 0.15 | MATCH | direct |
| supplement:84 | 1.80 | los_angeles/letter_v4_screen_june.csv#/wind_ne_power/rr_train | 1.80 | MATCH | direct |
| supplement:84 | 0.038 | los_angeles/letter_v4_screen_june.csv#/wind_ne_power/p_train | 0.038 | MATCH | direct |
| supplement:84 | +0.21 | los_angeles/letter_v4_screen_june.csv#/wind_ne_power/test_skill | 0.21 | MATCH | direct |
| supplement:84 | +0.13 | los_angeles/letter_v4_screen_june.csv#/wind_ne_power/loo_skill | 0.13 | MATCH | direct |
| supplement:85 | 25 | new_york/letter_v4_screen_june.csv#/ao_cpc/n_train | 25 | MATCH | direct |
| supplement:85 | 0.72 | new_york/letter_v4_screen_june.csv#/ao_cpc/rr_train | 0.72 | MATCH | direct |
| supplement:85 | 0.052 | new_york/letter_v4_screen_june.csv#/ao_cpc/p_train | 0.052 | MATCH | direct |
| supplement:85 | +0.12 | new_york/letter_v4_screen_june.csv#/ao_cpc/test_skill | 0.12 | MATCH | direct |
| supplement:85 | +0.08 | new_york/letter_v4_screen_june.csv#/ao_cpc/loo_skill | 0.08 | MATCH | direct |
| supplement:85 | 0.48 | los_angeles/letter_v4_screen_june.csv#/ao_cpc/rr_train | 0.48 | MATCH | direct |
| supplement:85 | 0.076 | los_angeles/letter_v4_screen_june.csv#/ao_cpc/p_train | 0.076 | MATCH | direct |
| supplement:85 | -0.11 | los_angeles/letter_v4_screen_june.csv#/ao_cpc/test_skill | -0.11 | MATCH | direct |
| supplement:85 | +0.02 | los_angeles/letter_v4_screen_june.csv#/ao_cpc/loo_skill | 0.02 | MATCH | direct |
| supplement:86 | 25 | new_york/letter_v4_screen_june.csv#/msl_portland/n_train | 25 | MATCH | direct |
| supplement:86 | 1.33 | new_york/letter_v4_screen_june.csv#/msl_portland/rr_train | 1.33 | MATCH | direct |
| supplement:86 | 0.055 | new_york/letter_v4_screen_june.csv#/msl_portland/p_train | 0.055 | MATCH | direct |
| supplement:86 | -0.27 | new_york/letter_v4_screen_june.csv#/msl_portland/test_skill | -0.27 | MATCH | direct |
| supplement:86 | +0.02 | new_york/letter_v4_screen_june.csv#/msl_portland/loo_skill | 0.02 | MATCH | direct |
| supplement:86 | 1.45 | los_angeles/letter_v4_screen_june.csv#/msl_portland/rr_train | 1.45 | MATCH | direct |
| supplement:86 | 0.318 | los_angeles/letter_v4_screen_june.csv#/msl_portland/p_train | 0.318 | MATCH | direct |
| supplement:86 | -0.51 | los_angeles/letter_v4_screen_june.csv#/msl_portland/test_skill | -0.51 | MATCH | direct |
| supplement:86 | -0.06 | los_angeles/letter_v4_screen_june.csv#/msl_portland/loo_skill | -0.06 | MATCH | direct |
| supplement:87 | 25 | new_york/letter_v4_screen_june.csv#/msl_key_west/n_train | 25 | MATCH | direct |
| supplement:87 | 1.22 | new_york/letter_v4_screen_june.csv#/msl_key_west/rr_train | 1.22 | MATCH | direct |
| supplement:87 | 0.106 | new_york/letter_v4_screen_june.csv#/msl_key_west/p_train | 0.106 | MATCH | direct |
| supplement:87 | -0.08 | new_york/letter_v4_screen_june.csv#/msl_key_west/test_skill | -0.08 | MATCH | direct |
| supplement:87 | +0.06 | new_york/letter_v4_screen_june.csv#/msl_key_west/loo_skill | 0.06 | MATCH | direct |
| supplement:87 | 2.05 | los_angeles/letter_v4_screen_june.csv#/msl_key_west/rr_train | 2.05 | MATCH | direct |
| supplement:87 | 0.013 | los_angeles/letter_v4_screen_june.csv#/msl_key_west/p_train | 0.013 | MATCH | direct |
| supplement:87 | -0.84 | los_angeles/letter_v4_screen_june.csv#/msl_key_west/test_skill | -0.84 | MATCH | direct |
| supplement:87 | +0.05 | los_angeles/letter_v4_screen_june.csv#/msl_key_west/loo_skill | 0.05 | MATCH | direct |
| supplement:88 | 25 | new_york/letter_v4_screen_june.csv#/subpolar_giss/n_train | 25 | MATCH | direct |
| supplement:88 | 0.82 | new_york/letter_v4_screen_june.csv#/subpolar_giss/rr_train | 0.82 | MATCH | direct |
| supplement:88 | 0.118 | new_york/letter_v4_screen_june.csv#/subpolar_giss/p_train | 0.118 | MATCH | direct |
| supplement:88 | -1.37 | new_york/letter_v4_screen_june.csv#/subpolar_giss/test_skill | -1.37 | MATCH | direct |
| supplement:88 | -0.06 | new_york/letter_v4_screen_june.csv#/subpolar_giss/loo_skill | -0.06 | MATCH | direct |
| supplement:88 | 0.67 | los_angeles/letter_v4_screen_june.csv#/subpolar_giss/rr_train | 0.67 | MATCH | direct |
| supplement:88 | 0.189 | los_angeles/letter_v4_screen_june.csv#/subpolar_giss/p_train | 0.189 | MATCH | direct |
| supplement:88 | -0.61 | los_angeles/letter_v4_screen_june.csv#/subpolar_giss/test_skill | -0.61 | MATCH | direct |
| supplement:88 | +0.01 | los_angeles/letter_v4_screen_june.csv#/subpolar_giss/loo_skill | 0.01 | MATCH | direct |
| supplement:89 | 25 | new_york/letter_v4_screen_june.csv#/natl_giss/n_train | 25 | MATCH | direct |
| supplement:89 | 0.85 | new_york/letter_v4_screen_june.csv#/natl_giss/rr_train | 0.85 | MATCH | direct |
| supplement:89 | 0.197 | new_york/letter_v4_screen_june.csv#/natl_giss/p_train | 0.197 | MATCH | direct |
| supplement:89 | -0.34 | new_york/letter_v4_screen_june.csv#/natl_giss/test_skill | -0.34 | MATCH | direct |
| supplement:89 | -0.04 | new_york/letter_v4_screen_june.csv#/natl_giss/loo_skill | -0.04 | MATCH | direct |
| supplement:89 | 0.46 | los_angeles/letter_v4_screen_june.csv#/natl_giss/rr_train | 0.46 | MATCH | direct |
| supplement:89 | 0.004 | los_angeles/letter_v4_screen_june.csv#/natl_giss/p_train | 0.004 | MATCH | direct |
| supplement:89 | -0.34 | los_angeles/letter_v4_screen_june.csv#/natl_giss/test_skill | -0.34 | MATCH | direct |
| supplement:89 | +0.17 | los_angeles/letter_v4_screen_june.csv#/natl_giss/loo_skill | 0.17 | MATCH | direct |
| supplement:90 | 25 | new_york/letter_v4_screen_june.csv#/polar_slp_power/n_train | 25 | MATCH | direct |
| supplement:90 | 1.20 | new_york/letter_v4_screen_june.csv#/polar_slp_power/rr_train | 1.20 | MATCH | direct |
| supplement:90 | 0.199 | new_york/letter_v4_screen_june.csv#/polar_slp_power/p_train | 0.199 | MATCH | direct |
| supplement:90 | +0.06 | new_york/letter_v4_screen_june.csv#/polar_slp_power/test_skill | 0.06 | MATCH | direct |
| supplement:90 | +0.00 | new_york/letter_v4_screen_june.csv#/polar_slp_power/loo_skill | 0.00 | MATCH | direct |
| supplement:90 | 1.76 | los_angeles/letter_v4_screen_june.csv#/polar_slp_power/rr_train | 1.76 | MATCH | direct |
| supplement:90 | 0.084 | los_angeles/letter_v4_screen_june.csv#/polar_slp_power/p_train | 0.084 | MATCH | direct |
| supplement:90 | -0.09 | los_angeles/letter_v4_screen_june.csv#/polar_slp_power/test_skill | -0.09 | MATCH | direct |
| supplement:90 | +0.03 | los_angeles/letter_v4_screen_june.csv#/polar_slp_power/loo_skill | 0.03 | MATCH | direct |
| supplement:91 | 25 | new_york/letter_v4_screen_june.csv#/pdo_ncei/n_train | 25 | MATCH | direct |
| supplement:91 | 1.16 | new_york/letter_v4_screen_june.csv#/pdo_ncei/rr_train | 1.16 | MATCH | direct |
| supplement:91 | 0.228 | new_york/letter_v4_screen_june.csv#/pdo_ncei/p_train | 0.228 | MATCH | direct |
| supplement:91 | -0.01 | new_york/letter_v4_screen_june.csv#/pdo_ncei/test_skill | -0.01 | MATCH | direct |
| supplement:91 | -0.01 | new_york/letter_v4_screen_june.csv#/pdo_ncei/loo_skill | -0.01 | MATCH | direct |
| supplement:91 | 0.82 | los_angeles/letter_v4_screen_june.csv#/pdo_ncei/rr_train | 0.82 | MATCH | direct |
| supplement:91 | 0.429 | los_angeles/letter_v4_screen_june.csv#/pdo_ncei/p_train | 0.429 | MATCH | direct |
| supplement:91 | -0.19 | los_angeles/letter_v4_screen_june.csv#/pdo_ncei/test_skill | -0.19 | MATCH | direct |
| supplement:91 | -0.17 | los_angeles/letter_v4_screen_june.csv#/pdo_ncei/loo_skill | -0.17 | MATCH | direct |
| supplement:92 | 25 | new_york/letter_v4_screen_june.csv#/qbo_cpc/n_train | 25 | MATCH | direct |
| supplement:92 | 1.12 | new_york/letter_v4_screen_june.csv#/qbo_cpc/rr_train | 1.12 | MATCH | direct |
| supplement:92 | 0.333 | new_york/letter_v4_screen_june.csv#/qbo_cpc/p_train | 0.333 | MATCH | direct |
| supplement:92 | +0.02 | new_york/letter_v4_screen_june.csv#/qbo_cpc/test_skill | 0.02 | MATCH | direct |
| supplement:92 | -0.02 | new_york/letter_v4_screen_june.csv#/qbo_cpc/loo_skill | -0.02 | MATCH | direct |
| supplement:92 | 1.11 | los_angeles/letter_v4_screen_june.csv#/qbo_cpc/rr_train | 1.11 | MATCH | direct |
| supplement:92 | 0.709 | los_angeles/letter_v4_screen_june.csv#/qbo_cpc/p_train | 0.709 | MATCH | direct |
| supplement:92 | -0.02 | los_angeles/letter_v4_screen_june.csv#/qbo_cpc/test_skill | -0.02 | MATCH | direct |
| supplement:92 | -0.07 | los_angeles/letter_v4_screen_june.csv#/qbo_cpc/loo_skill | -0.07 | MATCH | direct |
| supplement:93 | 25 | new_york/letter_v4_screen_june.csv#/nwatl_shelf_giss/n_train | 25 | MATCH | direct |
| supplement:93 | 0.87 | new_york/letter_v4_screen_june.csv#/nwatl_shelf_giss/rr_train | 0.87 | MATCH | direct |
| supplement:93 | 0.424 | new_york/letter_v4_screen_june.csv#/nwatl_shelf_giss/p_train | 0.424 | MATCH | direct |
| supplement:93 | +0.12 | new_york/letter_v4_screen_june.csv#/nwatl_shelf_giss/test_skill | 0.12 | MATCH | direct |
| supplement:93 | +0.00 | new_york/letter_v4_screen_june.csv#/nwatl_shelf_giss/loo_skill | 0.00 | MATCH | direct |
| supplement:93 | 0.55 | los_angeles/letter_v4_screen_june.csv#/nwatl_shelf_giss/rr_train | 0.55 | MATCH | direct |
| supplement:93 | 0.101 | los_angeles/letter_v4_screen_june.csv#/nwatl_shelf_giss/p_train | 0.101 | MATCH | direct |
| supplement:93 | +0.18 | los_angeles/letter_v4_screen_june.csv#/nwatl_shelf_giss/test_skill | 0.18 | MATCH | direct |
| supplement:93 | +0.08 | los_angeles/letter_v4_screen_june.csv#/nwatl_shelf_giss/loo_skill | 0.08 | MATCH | direct |
| supplement:94 | 25 | new_york/letter_v4_screen_june.csv#/seaice_arctic/n_train | 25 | MATCH | direct |
| supplement:94 | 1.27 | new_york/letter_v4_screen_june.csv#/seaice_arctic/rr_train | 1.27 | MATCH | direct |
| supplement:94 | 0.492 | new_york/letter_v4_screen_june.csv#/seaice_arctic/p_train | 0.492 | MATCH | direct |
| supplement:94 | -0.04 | new_york/letter_v4_screen_june.csv#/seaice_arctic/test_skill | -0.04 | MATCH | direct |
| supplement:94 | -0.04 | new_york/letter_v4_screen_june.csv#/seaice_arctic/loo_skill | -0.04 | MATCH | direct |
| supplement:94 | 3.74 | los_angeles/letter_v4_screen_june.csv#/seaice_arctic/rr_train | 3.74 | MATCH | direct |
| supplement:94 | 0.130 | los_angeles/letter_v4_screen_june.csv#/seaice_arctic/p_train | 0.130 | MATCH | direct |
| supplement:94 | -0.23 | los_angeles/letter_v4_screen_june.csv#/seaice_arctic/test_skill | -0.23 | MATCH | direct |
| supplement:94 | +0.02 | los_angeles/letter_v4_screen_june.csv#/seaice_arctic/loo_skill | 0.02 | MATCH | direct |
| supplement:95 | 25 | new_york/letter_v4_screen_june.csv#/storminess_power/n_train | 25 | MATCH | direct |
| supplement:95 | 1.10 | new_york/letter_v4_screen_june.csv#/storminess_power/rr_train | 1.10 | MATCH | direct |
| supplement:95 | 0.547 | new_york/letter_v4_screen_june.csv#/storminess_power/p_train | 0.547 | MATCH | direct |
| supplement:95 | -0.01 | new_york/letter_v4_screen_june.csv#/storminess_power/test_skill | -0.01 | MATCH | direct |
| supplement:95 | -0.05 | new_york/letter_v4_screen_june.csv#/storminess_power/loo_skill | -0.05 | MATCH | direct |
| supplement:95 | 0.65 | los_angeles/letter_v4_screen_june.csv#/storminess_power/rr_train | 0.65 | MATCH | direct |
| supplement:95 | 0.230 | los_angeles/letter_v4_screen_june.csv#/storminess_power/p_train | 0.230 | MATCH | direct |
| supplement:95 | -0.28 | los_angeles/letter_v4_screen_june.csv#/storminess_power/test_skill | -0.28 | MATCH | direct |
| supplement:95 | -0.02 | los_angeles/letter_v4_screen_june.csv#/storminess_power/loo_skill | -0.02 | MATCH | direct |
| supplement:96 | 25 | new_york/letter_v4_screen_june.csv#/slp_nybight_power/n_train | 25 | MATCH | direct |
| supplement:96 | 0.93 | new_york/letter_v4_screen_june.csv#/slp_nybight_power/rr_train | 0.93 | MATCH | direct |
| supplement:96 | 0.666 | new_york/letter_v4_screen_june.csv#/slp_nybight_power/p_train | 0.666 | MATCH | direct |
| supplement:96 | +0.02 | new_york/letter_v4_screen_june.csv#/slp_nybight_power/test_skill | 0.02 | MATCH | direct |
| supplement:96 | -0.08 | new_york/letter_v4_screen_june.csv#/slp_nybight_power/loo_skill | -0.08 | MATCH | direct |
| supplement:96 | 0.90 | los_angeles/letter_v4_screen_june.csv#/slp_nybight_power/rr_train | 0.90 | MATCH | direct |
| supplement:96 | 0.791 | los_angeles/letter_v4_screen_june.csv#/slp_nybight_power/p_train | 0.791 | MATCH | direct |
| supplement:96 | -0.00 | los_angeles/letter_v4_screen_june.csv#/slp_nybight_power/test_skill | -0.00 | MATCH | direct |
| supplement:96 | -0.06 | los_angeles/letter_v4_screen_june.csv#/slp_nybight_power/loo_skill | -0.06 | MATCH | direct |
| supplement:97 | 23 | new_york/letter_v4_screen_june.csv#/hudson_flow/n_train | 23 | MATCH | direct |
| supplement:97 | 1.05 | new_york/letter_v4_screen_june.csv#/hudson_flow/rr_train | 1.05 | MATCH | direct |
| supplement:97 | 0.688 | new_york/letter_v4_screen_june.csv#/hudson_flow/p_train | 0.688 | MATCH | direct |
| supplement:97 | -0.04 | new_york/letter_v4_screen_june.csv#/hudson_flow/test_skill | -0.04 | MATCH | direct |
| supplement:97 | -0.05 | new_york/letter_v4_screen_june.csv#/hudson_flow/loo_skill | -0.05 | MATCH | direct |
| supplement:97 | 0.86 | los_angeles/letter_v4_screen_june.csv#/hudson_flow/rr_train | 0.86 | MATCH | direct |
| supplement:97 | 0.675 | los_angeles/letter_v4_screen_june.csv#/hudson_flow/p_train | 0.675 | MATCH | direct |
| supplement:97 | -0.02 | los_angeles/letter_v4_screen_june.csv#/hudson_flow/test_skill | -0.02 | MATCH | direct |
| supplement:97 | -0.04 | los_angeles/letter_v4_screen_june.csv#/hudson_flow/loo_skill | -0.04 | MATCH | direct |
| supplement:98 | 25 | new_york/letter_v4_screen_june.csv#/trop_natl_giss/n_train | 25 | MATCH | direct |
| supplement:98 | 1.03 | new_york/letter_v4_screen_june.csv#/trop_natl_giss/rr_train | 1.03 | MATCH | direct |
| supplement:98 | 0.794 | new_york/letter_v4_screen_june.csv#/trop_natl_giss/p_train | 0.794 | MATCH | direct |
| supplement:98 | -0.00 | new_york/letter_v4_screen_june.csv#/trop_natl_giss/test_skill | -0.00 | MATCH | direct |
| supplement:98 | -0.07 | new_york/letter_v4_screen_june.csv#/trop_natl_giss/loo_skill | -0.07 | MATCH | direct |
| supplement:98 | 0.62 | los_angeles/letter_v4_screen_june.csv#/trop_natl_giss/rr_train | 0.62 | MATCH | direct |
| supplement:98 | 0.110 | los_angeles/letter_v4_screen_june.csv#/trop_natl_giss/p_train | 0.110 | MATCH | direct |
| supplement:98 | -0.15 | los_angeles/letter_v4_screen_june.csv#/trop_natl_giss/test_skill | -0.15 | MATCH | direct |
| supplement:98 | +0.02 | los_angeles/letter_v4_screen_june.csv#/trop_natl_giss/loo_skill | 0.02 | MATCH | direct |
| supplement:99 | 25 | new_york/letter_v4_screen_june.csv#/nao_cpc/n_train | 25 | MATCH | direct |
| supplement:99 | 0.99 | new_york/letter_v4_screen_june.csv#/nao_cpc/rr_train | 0.99 | MATCH | direct |
| supplement:99 | 0.921 | new_york/letter_v4_screen_june.csv#/nao_cpc/p_train | 0.921 | MATCH | direct |
| supplement:99 | +0.02 | new_york/letter_v4_screen_june.csv#/nao_cpc/test_skill | 0.02 | MATCH | direct |
| supplement:99 | -0.04 | new_york/letter_v4_screen_june.csv#/nao_cpc/loo_skill | -0.04 | MATCH | direct |
| supplement:99 | 0.69 | los_angeles/letter_v4_screen_june.csv#/nao_cpc/rr_train | 0.69 | MATCH | direct |
| supplement:99 | 0.097 | los_angeles/letter_v4_screen_june.csv#/nao_cpc/p_train | 0.097 | MATCH | direct |
| supplement:99 | -0.10 | los_angeles/letter_v4_screen_june.csv#/nao_cpc/test_skill | -0.10 | MATCH | direct |
| supplement:99 | -0.00 | los_angeles/letter_v4_screen_june.csv#/nao_cpc/loo_skill | -0.00 | MATCH | direct |
| manuscript:45 | 1980 | design_metadata.json#/504/value | 1980 | MATCH | source declaration |
| manuscript:45 | 29 | new_york/letter_v3.json#/screen_n/candidates | 29 | MATCH | direct |
| manuscript:45 | 1.67 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 1.67 | MATCH | direct |
| manuscript:45 | 3.63 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 3.63 | MATCH | direct |
| manuscript:45 | 5.3 | los_angeles/letter_v4.json#/level/slope_cm_per_sd | 5.3 | MATCH | direct |
| manuscript:45 | 32 | paper_derived.json#/la_nino_mae_reduction_percent | 32 | MATCH | direct |
| manuscript:45 | 16 | paper_derived.json#/ny_chrono_mae_reduction_percent | 16 | MATCH | direct |
| manuscript:45 | 25 | paper_derived.json#/la_nino_unit_rpss_percent | 25 | MATCH | direct |
| manuscript:45 | 10 | paper_derived.json#/ny_nino_unit_rpss_percent | 10 | MATCH | direct |
| manuscript:45 | 13 | paper_derived.json#/ny_chrono_unit_rpss_percent | 13 | MATCH | direct |
| manuscript:51 | 1980 | design_metadata.json#/514/value | 1980 | MATCH | source declaration |
| manuscript:51 | 32 | paper_derived.json#/la_nino_mae_reduction_percent | 32 | MATCH | direct |
| manuscript:51 | 16 | paper_derived.json#/ny_chrono_mae_reduction_percent | 16 | MATCH | direct |
| manuscript:51 | 2026 | design_metadata.json#/517/value | 2026 | MATCH | source declaration |
| manuscript:51 | 27 | design_metadata.json#/518/value | 27 | MATCH | source declaration |
| manuscript:51 | 1.5 | paper_derived.json#/ny_outlook_twofactor_ratio | 1.5 | MATCH | direct |
| manuscript:51 | 2 | paper_derived.json#/ny_outlook_onefactor_ratio | 2 | MATCH | direct |
| manuscript:55 | 23 | design_metadata.json#/521/value | 23 | MATCH | source declaration |
| manuscript:61 | 29 | new_york/letter_v3.json#/screen_n/candidates | 29 | MATCH | direct |
| manuscript:61 | 15 | design_metadata.json#/523/value | 15 | MATCH | source declaration |
| manuscript:65 | 8518750 | design_metadata.json#/524/value | 8518750 | MATCH | source declaration |
| manuscript:65 | 9410660 | design_metadata.json#/525/value | 9410660 | MATCH | source declaration |
| manuscript:65 | 1980 | design_metadata.json#/526/value | 1980 | MATCH | source declaration |
| manuscript:65 | 2025 | design_metadata.json#/527/value | 2025 | MATCH | source declaration |
| manuscript:65 | 1 | design_metadata.json#/528/value | 1 | MATCH | source declaration |
| manuscript:65 | 2026 | design_metadata.json#/529/value | 2026 | MATCH | source declaration |
| manuscript:67 | 4 | design_metadata.json#/530/value | 4 | MATCH | source declaration |
| manuscript:67 | 5 | design_metadata.json#/531/value | 5 | MATCH | source declaration |
| manuscript:67 | 28 | paper_derived.json#/monthly_screen_candidates | 28 | MATCH | direct |
| manuscript:67 | 2 | design_metadata.json#/533/value | 2 | MATCH | source declaration |
| manuscript:67 | 2 | design_metadata.json#/534/value | 2 | MATCH | source declaration |
| manuscript:67 | 29 | new_york/letter_v3.json#/screen_n/candidates | 29 | MATCH | direct |
| manuscript:72 | 20 | design_metadata.json#/536/value | 20 | MATCH | source declaration |
| manuscript:72 | 365 | design_metadata.json#/537/value | 365 | MATCH | source declaration |
| manuscript:72 | 0.30 | new_york/letter_v3.json#/thr | 0.30 | MATCH | direct |
| manuscript:72 | 0.30 | design_metadata.json#/539/value | 0.30 | MATCH | source declaration |
| manuscript:72 | 2 | paper_derived.json#/la_winters_exceeding_030m | 2 | MATCH | direct |
| manuscript:72 | 46 | los_angeles/letter_v3.json#/n_winters/surge7 | 46 | MATCH | direct |
| manuscript:72 | 1981 | design_metadata.json#/542/value | 1981 | MATCH | source declaration |
| manuscript:72 | 2010 | design_metadata.json#/543/value | 2010 | MATCH | source declaration |
| manuscript:72 | 98 | design_metadata.json#/544/value | 98 | MATCH | source declaration |
| manuscript:72 | 0.12 | los_angeles/letter_v3.json#/thr | 0.12 | MATCH | direct |
| manuscript:72 | 42 | new_york/letter_v3.json#/n_winters/surge7 | 42 | MATCH | direct |
| manuscript:72 | 1981 | new_york/letter_v3.json#/missing_surge7/0 | 1981 | MATCH | direct |
| manuscript:72 | 1997 | new_york/letter_v3.json#/missing_surge7/1 | 1997 | MATCH | direct |
| manuscript:72 | 2000 | new_york/letter_v3.json#/missing_surge7/2 | 2000 | MATCH | direct |
| manuscript:72 | 2003 | new_york/letter_v3.json#/missing_surge7/3 | 2003 | MATCH | direct |
| manuscript:72 | 46 | los_angeles/letter_v3.json#/n_winters/surge7 | 46 | MATCH | direct |
| manuscript:72 | 10.4 | new_york/letter_v3.json#/mean_days/surge7 | 10.4 | MATCH | direct |
| manuscript:72 | 5.3 | los_angeles/letter_v3.json#/mean_days/surge7 | 5.3 | MATCH | direct |
| manuscript:74 | 31 | design_metadata.json#/554/value | 31 | MATCH | source declaration |
| manuscript:74 | 365 | design_metadata.json#/555/value | 365 | MATCH | source declaration |
| manuscript:74 | 1981 | design_metadata.json#/556/value | 1981 | MATCH | source declaration |
| manuscript:74 | 2010 | design_metadata.json#/557/value | 2010 | MATCH | source declaration |
| manuscript:74 | 0.27 | new_york/letter_v3.json#/thr30 | 0.27 | MATCH | direct |
| manuscript:74 | 0.08 | los_angeles/letter_v3.json#/thr30 | 0.08 | MATCH | direct |
| manuscript:74 | 80 | design_metadata.json#/560/value | 80 | MATCH | source declaration |
| manuscript:74 | 43 | new_york/letter_v4.json#/level/n | 43 | MATCH | direct |
| manuscript:76 | 5 | design_metadata.json#/562/value | 5 | MATCH | source declaration |
| manuscript:76 | 5 | design_metadata.json#/563/value | 5 | MATCH | source declaration |
| manuscript:76 | 170 | design_metadata.json#/564/value | 170 | MATCH | source declaration |
| manuscript:76 | 120 | design_metadata.json#/565/value | 120 | MATCH | source declaration |
| manuscript:76 | 60 | design_metadata.json#/566/value | 60 | MATCH | source declaration |
| manuscript:76 | 60 | design_metadata.json#/567/value | 60 | MATCH | source declaration |
| manuscript:76 | 1981 | design_metadata.json#/568/value | 1981 | MATCH | source declaration |
| manuscript:76 | 2010 | design_metadata.json#/569/value | 2010 | MATCH | source declaration |
| manuscript:76 | 1981 | design_metadata.json#/570/value | 1981 | MATCH | source declaration |
| manuscript:76 | 2010 | design_metadata.json#/571/value | 2010 | MATCH | source declaration |
| manuscript:76 | 0.82 | new_york/letter_v4.json#/giss_sd_degC | 0.82 | MATCH | direct |
| manuscript:78 | 40.25 | design_metadata.json#/573/value | 40.25 | MATCH | source declaration |
| manuscript:78 | 73.0 | design_metadata.json#/574/value | 73.0 | MATCH | source declaration |
| manuscript:78 | 2 | design_metadata.json#/575/value | 2 | MATCH | source declaration |
| manuscript:78 | 1981 | design_metadata.json#/576/value | 1981 | MATCH | source declaration |
| manuscript:78 | 2010 | design_metadata.json#/577/value | 2010 | MATCH | source declaration |
| manuscript:78 | 90 | design_metadata.json#/578/value | 90 | MATCH | source declaration |
| manuscript:78 | 4.6 | new_york/letter_v3.json#/bridge/ne90_ms | 4.6 | MATCH | direct |
| manuscript:78 | -1 | design_metadata.json#/580/value | -1 | MATCH | source declaration |
| manuscript:78 | 10 | design_metadata.json#/581/value | 10 | MATCH | source declaration |
| manuscript:78 | 100.7 | new_york/letter_v3.json#/bridge/slp10_kpa | 100.7 | MATCH | direct |
| manuscript:78 | 1981 | design_metadata.json#/583/value | 1981 | MATCH | source declaration |
| manuscript:78 | 41 | new_york/letter_v4.json#/mediation/n | 41 | MATCH | direct |
| manuscript:85 | 2 | design_metadata.json#/585/value | 2 | MATCH | source declaration |
| manuscript:85 | 95 | design_metadata.json#/586/value | 95 | MATCH | source declaration |
| manuscript:85 | 80 | design_metadata.json#/587/value | 80 | MATCH | source declaration |
| manuscript:87 | 1981 | design_metadata.json#/588/value | 1981 | MATCH | source declaration |
| manuscript:87 | 2009 | design_metadata.json#/589/value | 2009 | MATCH | source declaration |
| manuscript:87 | 10 | design_metadata.json#/590/value | 10 | MATCH | source declaration |
| manuscript:87 | 2010 | design_metadata.json#/591/value | 2010 | MATCH | source declaration |
| manuscript:87 | 2025 | design_metadata.json#/592/value | 2025 | MATCH | source declaration |
| manuscript:87 | 29 | new_york/letter_v3.json#/screen_n/candidates | 29 | MATCH | direct |
| manuscript:87 | 15 | design_metadata.json#/594/value | 15 | MATCH | source declaration |
| manuscript:87 | 27 | new_york/letter_v4.json#/screen_june_n | 27 | MATCH | direct |
| manuscript:89 | 2.14 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/dispersion | 2.14 | MATCH | direct |
| manuscript:89 | 5.22 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/dispersion | 5.22 | MATCH | direct |
| manuscript:89 | 1981 | design_metadata.json#/598/value | 1981 | MATCH | source declaration |
| manuscript:89 | 2009 | design_metadata.json#/599/value | 2009 | MATCH | source declaration |
| manuscript:89 | 2010 | design_metadata.json#/600/value | 2010 | MATCH | source declaration |
| manuscript:89 | 2025 | design_metadata.json#/601/value | 2025 | MATCH | source declaration |
| manuscript:89 | 15 | design_metadata.json#/602/value | 15 | MATCH | source declaration |
| manuscript:89 | 2010 | design_metadata.json#/603/value | 2010 | MATCH | source declaration |
| manuscript:91 | 4000 | design_metadata.json#/604/value | 4000 | MATCH | source declaration |
| manuscript:94 | 15 | design_metadata.json#/605/value | 15 | MATCH | source declaration |
| manuscript:94 | 10 | design_metadata.json#/606/value | 10 | MATCH | source declaration |
| manuscript:94 | 2 | design_metadata.json#/607/value | 2 | MATCH | source declaration |
| manuscript:94 | 1 | design_metadata.json#/608/value | 1 | MATCH | source declaration |
| manuscript:96 | 1995 | design_metadata.json#/609/value | 1995 | MATCH | source declaration |
| manuscript:96 | 2025 | design_metadata.json#/610/value | 2025 | MATCH | source declaration |
| manuscript:96 | 26 | letter_v7_review.json#/new_york/n_candidates | 26 | MATCH | direct |
| manuscript:96 | 25 | paper_derived.json#/nonenso_june_candidates | 25 | MATCH | direct |
| manuscript:96 | 15 | design_metadata.json#/613/value | 15 | MATCH | source declaration |
| manuscript:96 | 2 | design_metadata.json#/614/value | 2 | MATCH | source declaration |
| manuscript:96 | 15 | design_metadata.json#/615/value | 15 | MATCH | source declaration |
| manuscript:98 | 2026 | design_metadata.json#/616/value | 2026 | MATCH | source declaration |
| manuscript:98 | 27 | design_metadata.json#/617/value | 27 | MATCH | source declaration |
| manuscript:98 | 2024 | design_metadata.json#/618/value | 2024 | MATCH | source declaration |
| manuscript:98 | 2 | design_metadata.json#/619/value | 2 | MATCH | source declaration |
| manuscript:98 | 20000 | design_metadata.json#/620/value | 20000 | MATCH | source declaration |
| manuscript:98 | 10 | design_metadata.json#/621/value | 10 | MATCH | source declaration |
| manuscript:98 | -6 | design_metadata.json#/622/value | -6 | MATCH | source declaration |
| manuscript:98 | 80 | design_metadata.json#/623/value | 80 | MATCH | source declaration |
| manuscript:98 | 81 | paper_derived.json#/ny_loo_coverage_percent | 81 | MATCH | direct |
| manuscript:98 | 89 | paper_derived.json#/la_loo_coverage_percent | 89 | MATCH | direct |
| manuscript:100 | 20000 | letter_v8_rps.json#/new_york/predictive_draws | 20000 | MATCH | direct |
| manuscript:100 | 0 | design_metadata.json#/627/value | 0 | MATCH | source declaration |
| manuscript:100 | 1 | design_metadata.json#/628/value | 1 | MATCH | source declaration |
| manuscript:100 | 2 | design_metadata.json#/629/value | 2 | MATCH | source declaration |
| manuscript:100 | 1 | design_metadata.json#/630/value | 1 | MATCH | source declaration |
| manuscript:100 | 6 | letter_v8_rps.json#/new_york/boundary_fits | 6 | MATCH | direct |
| manuscript:100 | 112 | letter_v8_rps.json#/new_york/fits | 112 | MATCH | direct |
| manuscript:106 | 0.52 | letter_map_stats.json#/NY/r_nino34_box_mean | 0.52 | MATCH | direct |
| manuscript:106 | 0.53 | letter_map_stats.json#/LA/r_nino34_box_mean | 0.53 | MATCH | direct |
| manuscript:106 | 0.016 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/p_train | 0.016 | MATCH | direct |
| manuscript:106 | +0.34 | new_york/letter_v4b_screen_jas.csv#/nino34_giss/test_skill | 0.34 | MATCH | direct |
| manuscript:106 | 1.06 | new_york/letter_v4b_screen_jas.csv#/previous_winter_count/rr_train | 1.06 | MATCH | direct |
| manuscript:111 | 60 | design_metadata.json#/638/value | 60 | MATCH | source declaration |
| manuscript:111 | 60 | design_metadata.json#/639/value | 60 | MATCH | source declaration |
| manuscript:111 | 0.2 | design_metadata.json#/640/value | 0.2 | MATCH | source declaration |
| manuscript:111 | 0.05 | design_metadata.json#/641/value | 0.05 | MATCH | source declaration |
| manuscript:118 | 1980 | design_metadata.json#/642/value | 1980 | MATCH | source declaration |
| manuscript:118 | 2025 | design_metadata.json#/643/value | 2025 | MATCH | source declaration |
| manuscript:118 | 80 | design_metadata.json#/644/value | 80 | MATCH | source declaration |
| manuscript:118 | 2026 | design_metadata.json#/645/value | 2026 | MATCH | source declaration |
| manuscript:118 | 27 | design_metadata.json#/646/value | 27 | MATCH | source declaration |
| manuscript:118 | 95 | design_metadata.json#/647/value | 95 | MATCH | source declaration |
| manuscript:122 | +0.44 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/test_skill | 0.44 | MATCH | direct |
| manuscript:122 | +0.37 | los_angeles/letter_v4_screen_june.csv#/nino34_giss/loo_skill | 0.37 | MATCH | direct |
| manuscript:122 | +0.004 | los_angeles/letter_v4_screen_june.csv#/oni/test_skill | 0.004 | MATCH | direct |
| manuscript:122 | +0.18 | los_angeles/letter_v4_screen_june.csv#/oni/loo_skill | 0.18 | MATCH | direct |
| manuscript:122 | +0.21 | new_york/letter_v4_screen_june.csv#/nino34_giss/test_skill | 0.21 | MATCH | direct |
| manuscript:122 | +0.30 | new_york/letter_v4_screen_june.csv#/nino34_giss/loo_skill | 0.30 | MATCH | direct |
| manuscript:122 | +0.21 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/test_skill | 0.21 | MATCH | direct |
| manuscript:122 | +0.26 | new_york/letter_v4_screen_june.csv#/msl_sewells_point/loo_skill | 0.26 | MATCH | direct |
| manuscript:122 | +0.04 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/test_skill | 0.04 | MATCH | direct |
| manuscript:122 | +0.19 | new_york/letter_v4_screen_june.csv#/msl_atlantic_city/loo_skill | 0.19 | MATCH | direct |
| manuscript:125 | 1.67 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 1.67 | MATCH | direct |
| manuscript:125 | 1.32 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/ci/0 | 1.32 | MATCH | direct |
| manuscript:125 | 2.12 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/ci/1 | 2.12 | MATCH | direct |
| manuscript:125 | 2e-5 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/p | 0.00002 | MATCH | direct |
| manuscript:125 | +0.30 | new_york/letter_v3b.json#/loo_fixed_june/skill | 0.30 | MATCH | direct |
| manuscript:125 | 3.63 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 3.63 | MATCH | direct |
| manuscript:125 | 2.17 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/ci/0 | 2.17 | MATCH | direct |
| manuscript:125 | 6.10 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/ci/1 | 6.10 | MATCH | direct |
| manuscript:125 | +0.37 | los_angeles/letter_v3b.json#/loo_fixed_june/skill | 0.37 | MATCH | direct |
| manuscript:125 | 1.61 | new_york/letter_v3.json#/decomposition/surge7\|ersst_jun/rr | 1.61 | MATCH | direct |
| manuscript:125 | 3.26 | los_angeles/letter_v3.json#/decomposition/surge7\|ersst_jun/rr | 3.26 | MATCH | direct |
| manuscript:125 | +0.19 | paper_derived.json#/ny_later_month_skill_min | 0.19 | MATCH | direct |
| manuscript:125 | +0.25 | paper_derived.json#/ny_later_month_skill_max | 0.25 | MATCH | direct |
| manuscript:125 | 41 | new_york/letter_v3b.json#/nested_apr_oct/chosen/6 | 41 | MATCH | direct |
| manuscript:125 | 42 | new_york/letter_v3b.json#/nested_apr_oct/n | 42 | MATCH | direct |
| manuscript:125 | +0.25 | new_york/letter_v3b.json#/nested_apr_oct/skill | 0.25 | MATCH | direct |
| manuscript:127 | 0.25 | new_york/letter_v3b.json#/thresholds/0/thr_m | 0.25 | MATCH | direct |
| manuscript:127 | 0.40 | new_york/letter_v3b.json#/thresholds/3/thr_m | 0.40 | MATCH | direct |
| manuscript:127 | 1.35 | new_york/letter_v3b.json#/thresholds/0/rr | 1.35 | MATCH | direct |
| manuscript:127 | 1.74 | new_york/letter_v3b.json#/thresholds/3/rr | 1.74 | MATCH | direct |
| manuscript:127 | 97 | design_metadata.json#/678/value | 97 | MATCH | source declaration |
| manuscript:127 | 99 | design_metadata.json#/679/value | 99 | MATCH | source declaration |
| manuscript:127 | 3.19 | los_angeles/letter_v3b.json#/thresholds/0/rr | 3.19 | MATCH | direct |
| manuscript:127 | 5.47 | los_angeles/letter_v3b.json#/thresholds/2/rr | 5.47 | MATCH | direct |
| manuscript:127 | 1.61 | new_york/letter_v3b.json#/drop_episode/0/rr | 1.61 | MATCH | direct |
| manuscript:127 | 1.76 | new_york/letter_v3b.json#/drop_one_rr_range/1 | 1.76 | MATCH | direct |
| manuscript:127 | 3.25 | los_angeles/letter_v3b.json#/drop_episode/2/rr | 3.25 | MATCH | direct |
| manuscript:127 | 4.35 | los_angeles/letter_v3b.json#/drop_episode/1/rr | 4.35 | MATCH | direct |
| manuscript:127 | 1.76 | new_york/letter_v4.json#/causal/rr | 1.76 | MATCH | direct |
| manuscript:127 | 4.40 | los_angeles/letter_v4.json#/causal/rr | 4.40 | MATCH | direct |
| manuscript:127 | 1 | design_metadata.json#/688/value | 1 | MATCH | source declaration |
| manuscript:127 | 1.39 | robust_gauges_v2.json#/gauges/atlantic_city/matched/nino34_june/rr | 1.39 | MATCH | direct |
| manuscript:127 | 1.64 | robust_gauges_v2.json#/gauges/sandy_hook/matched/nino34_june/rr | 1.64 | MATCH | direct |
| manuscript:127 | 0.79 | new_york/letter_v6_degaetano.json#/se_coast_jun/rr | 0.79 | MATCH | direct |
| manuscript:127 | 1.15 | new_york/letter_v6_degaetano.json#/gulf_jfm/rr | 1.15 | MATCH | direct |
| manuscript:127 | 1.63 | new_york/letter_v6_degaetano.json#/se_coast_jun/joint_rr_nino | 1.63 | MATCH | direct |
| manuscript:127 | 1.68 | new_york/letter_v6_degaetano.json#/se_coast_jja/joint_rr_nino | 1.68 | MATCH | direct |
| manuscript:127 | 24 | robust_gauges_v2.json#/gauges/sandy_hook/matched/w1997 | 24 | MATCH | direct |
| manuscript:127 | 1997 | design_metadata.json#/696/value | 1997 | MATCH | source declaration |
| manuscript:127 | 98 | design_metadata.json#/697/value | 98 | MATCH | source declaration |
| manuscript:130 | 2.2 | letter_v7_review.json#/new_york/E_level_slope_cm/slope | 2.2 | MATCH | direct |
| manuscript:130 | -0.1 | letter_v7_review.json#/new_york/E_level_slope_cm/ci/0 | -0.1 | MATCH | direct |
| manuscript:130 | 4.6 | letter_v7_review.json#/new_york/E_level_slope_cm/ci/1 | 4.6 | MATCH | direct |
| manuscript:130 | 2 | design_metadata.json#/701/value | 2 | MATCH | source declaration |
| manuscript:130 | 0.08 | new_york/letter_v4.json#/level/partial_r2 | 0.08 | MATCH | direct |
| manuscript:130 | 43 | new_york/letter_v4.json#/level/n | 43 | MATCH | direct |
| manuscript:130 | 1.56 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/rr | 1.56 | MATCH | direct |
| manuscript:130 | 1.27 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/ci/0 | 1.27 | MATCH | direct |
| manuscript:130 | 1.91 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/ci/1 | 1.91 | MATCH | direct |
| manuscript:130 | 1.02 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/dispersion | 1.02 | MATCH | direct |
| manuscript:130 | 1.27 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/rr | 1.27 | MATCH | direct |
| manuscript:130 | 1.07 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/ci/0 | 1.07 | MATCH | direct |
| manuscript:130 | 1.51 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/ci/1 | 1.51 | MATCH | direct |
| manuscript:130 | 1.46 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/rr | 1.46 | MATCH | direct |
| manuscript:130 | 1.20 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/0 | 1.20 | MATCH | direct |
| manuscript:130 | 1.79 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/1 | 1.79 | MATCH | direct |
| manuscript:130 | 1.17 | new_york/letter_v3.json#/bridge/ne_days/rr | 1.17 | MATCH | direct |
| manuscript:130 | 1.04 | new_york/letter_v3.json#/bridge/ne_days/ci/0 | 1.04 | MATCH | direct |
| manuscript:130 | 1.33 | new_york/letter_v3.json#/bridge/ne_days/ci/1 | 1.33 | MATCH | direct |
| manuscript:130 | 1.16 | new_york/letter_v3.json#/bridge/low_days/rr | 1.16 | MATCH | direct |
| manuscript:130 | 1.03 | new_york/letter_v3.json#/bridge/low_days/ci/0 | 1.03 | MATCH | direct |
| manuscript:130 | 1.31 | new_york/letter_v3.json#/bridge/low_days/ci/1 | 1.31 | MATCH | direct |
| manuscript:130 | 1.67 | new_york/letter_v4.json#/mediation/base/rr | 1.67 | MATCH | direct |
| manuscript:130 | 1.41 | new_york/letter_v4.json#/mediation/plus_atm/rr | 1.41 | MATCH | direct |
| manuscript:130 | 1.15 | new_york/letter_v4.json#/mediation/plus_atm/ci/0 | 1.15 | MATCH | direct |
| manuscript:130 | 1.72 | new_york/letter_v4.json#/mediation/plus_atm/ci/1 | 1.72 | MATCH | direct |
| manuscript:135 | 95 | design_metadata.json#/724/value | 95 | MATCH | source declaration |
| manuscript:139 | 5.3 | letter_v7_review.json#/los_angeles/E_level_slope_cm/slope | 5.3 | MATCH | direct |
| manuscript:139 | 3.9 | letter_v7_review.json#/los_angeles/E_level_slope_cm/ci/0 | 3.9 | MATCH | direct |
| manuscript:139 | 6.7 | letter_v7_review.json#/los_angeles/E_level_slope_cm/ci/1 | 6.7 | MATCH | direct |
| manuscript:139 | 2 | design_metadata.json#/728/value | 2 | MATCH | source declaration |
| manuscript:139 | 0.57 | los_angeles/letter_v4.json#/level/partial_r2 | 0.57 | MATCH | direct |
| manuscript:139 | 46 | los_angeles/letter_v4.json#/level/n | 46 | MATCH | direct |
| manuscript:139 | 3.63 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 3.63 | MATCH | direct |
| manuscript:139 | 1.19 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/rr | 1.19 | MATCH | direct |
| manuscript:139 | 0.58 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/0 | 0.58 | MATCH | direct |
| manuscript:139 | 2.42 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/1 | 2.42 | MATCH | direct |
| manuscript:139 | 0.64 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/p | 0.64 | MATCH | direct |
| manuscript:139 | 1.72 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/rr | 1.72 | MATCH | direct |
| manuscript:139 | 1.32 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/ci/0 | 1.32 | MATCH | direct |
| manuscript:139 | 2.24 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/ci/1 | 2.24 | MATCH | direct |
| manuscript:142 | 5.06 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae_trend | 5.06 | MATCH | direct |
| manuscript:142 | 3.42 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae | 3.42 | MATCH | direct |
| manuscript:142 | 1.64 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 1.64 | MATCH | direct |
| manuscript:142 | 0.54 | los_angeles/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/0 | 0.54 | MATCH | direct |
| manuscript:142 | 2.77 | los_angeles/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/1 | 2.77 | MATCH | direct |
| manuscript:142 | 23 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/wins | 23 | MATCH | direct |
| manuscript:142 | 31 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/n | 31 | MATCH | direct |
| manuscript:142 | 0.89 | los_angeles/letter_v4b.json#/median_clim/gain_giss_vs_median | 0.89 | MATCH | direct |
| manuscript:142 | -0.16 | los_angeles/letter_v4b.json#/median_clim/ci/0 | -0.16 | MATCH | direct |
| manuscript:142 | 2.10 | los_angeles/letter_v4b.json#/median_clim/ci/1 | 2.10 | MATCH | direct |
| manuscript:142 | 4.64 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae_trend | 4.64 | MATCH | direct |
| manuscript:142 | 4.19 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae | 4.19 | MATCH | direct |
| manuscript:142 | 0.44 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 0.44 | MATCH | direct |
| manuscript:142 | -0.13 | new_york/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/0 | -0.13 | MATCH | direct |
| manuscript:142 | 0.98 | new_york/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/1 | 0.98 | MATCH | direct |
| manuscript:142 | 19 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/wins | 19 | MATCH | direct |
| manuscript:142 | 28 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/n | 28 | MATCH | direct |
| manuscript:142 | 0.16 | letter_v7_review.json#/new_york/A/nino_vs_median/gain | 0.16 | MATCH | direct |
| manuscript:142 | -0.50 | letter_v7_review.json#/new_york/A/nino_vs_median/ci/0 | -0.50 | MATCH | direct |
| manuscript:142 | 0.83 | letter_v7_review.json#/new_york/A/nino_vs_median/ci/1 | 0.83 | MATCH | direct |
| manuscript:142 | 21 | new_york/letter_v3.json#/hindcast_surge7/selected_months/6 | 21 | MATCH | direct |
| manuscript:142 | 7 | new_york/letter_v3.json#/hindcast_surge7/selected_months/5 | 7 | MATCH | direct |
| manuscript:142 | 0.24 | new_york/letter_v3.json#/hindcast_surge7/giss_selected/mae_gain | 0.24 | MATCH | direct |
| manuscript:146 | 15 | design_metadata.json#/762/value | 15 | MATCH | source declaration |
| manuscript:146 | 1995 | design_metadata.json#/763/value | 1995 | MATCH | source declaration |
| manuscript:146 | 2025 | design_metadata.json#/764/value | 2025 | MATCH | source declaration |
| manuscript:153 | 95 | design_metadata.json#/765/value | 95 | MATCH | source declaration |
| manuscript:153 | 95 | design_metadata.json#/766/value | 95 | MATCH | source declaration |
| manuscript:155 | 4.64 | new_york/letter_v3.json#/hindcast_surge7/trend/mae | 4.64 | MATCH | direct |
| manuscript:155 | 5.06 | los_angeles/letter_v3.json#/hindcast_surge7/trend/mae | 5.06 | MATCH | direct |
| manuscript:156 | 4.47 | new_york/letter_v3.json#/hindcast_surge7/clim/mae | 4.47 | MATCH | direct |
| manuscript:156 | 0.17 | new_york/letter_v3.json#/hindcast_surge7/clim/mae_gain | 0.17 | MATCH | direct |
| manuscript:156 | -0.15 | new_york/letter_v4.json#/hindcast_circular/clim/ci_vs_trend/0 | -0.15 | MATCH | direct |
| manuscript:156 | 0.61 | new_york/letter_v4.json#/hindcast_circular/clim/ci_vs_trend/1 | 0.61 | MATCH | direct |
| manuscript:156 | 0.08 | new_york/letter_v3.json#/hindcast_surge7/clim/skill_vs_trend | 0.08 | MATCH | direct |
| manuscript:156 | 15 | new_york/letter_v3.json#/hindcast_surge7/clim/wins | 15 | MATCH | direct |
| manuscript:156 | 5.44 | los_angeles/letter_v3.json#/hindcast_surge7/clim/mae | 5.44 | MATCH | direct |
| manuscript:156 | -0.38 | los_angeles/letter_v3.json#/hindcast_surge7/clim/mae_gain | -0.38 | MATCH | direct |
| manuscript:156 | -0.70 | los_angeles/letter_v4.json#/hindcast_circular/clim/ci_vs_trend/0 | -0.70 | MATCH | direct |
| manuscript:156 | -0.07 | los_angeles/letter_v4.json#/hindcast_circular/clim/ci_vs_trend/1 | -0.07 | MATCH | direct |
| manuscript:156 | 0.02 | los_angeles/letter_v3.json#/hindcast_surge7/clim/skill_vs_trend | 0.02 | MATCH | direct |
| manuscript:156 | 12 | los_angeles/letter_v3.json#/hindcast_surge7/clim/wins | 12 | MATCH | direct |
| manuscript:157 | 4.36 | letter_v4c.json#/new_york/median_vs_trend/mae | 4.36 | MATCH | direct |
| manuscript:157 | 0.28 | letter_v4c.json#/new_york/median_vs_trend/gain | 0.28 | MATCH | direct |
| manuscript:157 | -0.06 | letter_v4c.json#/new_york/median_vs_trend/ci/0 | -0.06 | MATCH | direct |
| manuscript:157 | 0.72 | letter_v4c.json#/new_york/median_vs_trend/ci/1 | 0.72 | MATCH | direct |
| manuscript:157 | 15 | letter_v4c.json#/new_york/median_vs_trend/wins | 15 | MATCH | direct |
| manuscript:157 | 4.31 | letter_v4c.json#/los_angeles/median_vs_trend/mae | 4.31 | MATCH | direct |
| manuscript:157 | 0.75 | letter_v4c.json#/los_angeles/median_vs_trend/gain | 0.75 | MATCH | direct |
| manuscript:157 | -0.05 | letter_v4c.json#/los_angeles/median_vs_trend/ci/0 | -0.05 | MATCH | direct |
| manuscript:157 | 1.58 | letter_v4c.json#/los_angeles/median_vs_trend/ci/1 | 1.58 | MATCH | direct |
| manuscript:157 | 18 | letter_v4c.json#/los_angeles/median_vs_trend/wins | 18 | MATCH | direct |
| manuscript:159 | 4.89 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/mae | 4.89 | MATCH | direct |
| manuscript:159 | -0.19 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/mae_gain | -0.19 | MATCH | direct |
| manuscript:159 | -0.42 | new_york/letter_v4.json#/hindcast_circular/local_amj_level/ci_vs_trend/0 | -0.42 | MATCH | direct |
| manuscript:159 | 0.01 | new_york/letter_v4.json#/hindcast_circular/local_amj_level/ci_vs_trend/1 | 0.01 | MATCH | direct |
| manuscript:159 | -0.02 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/skill_vs_trend | -0.02 | MATCH | direct |
| manuscript:159 | 13 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/wins | 13 | MATCH | direct |
| manuscript:159 | 5.20 | los_angeles/letter_v3.json#/hindcast_surge7/local_amj_level/mae | 5.20 | MATCH | direct |
| manuscript:159 | -0.14 | los_angeles/letter_v3.json#/hindcast_surge7/local_amj_level/mae_gain | -0.14 | MATCH | direct |
| manuscript:159 | -0.37 | los_angeles/letter_v4.json#/hindcast_circular/local_amj_level/ci_vs_trend/0 | -0.37 | MATCH | direct |
| manuscript:159 | 0.01 | los_angeles/letter_v4.json#/hindcast_circular/local_amj_level/ci_vs_trend/1 | 0.01 | MATCH | direct |
| manuscript:159 | -0.13 | los_angeles/letter_v3.json#/hindcast_surge7/local_amj_level/skill_vs_trend | -0.13 | MATCH | direct |
| manuscript:159 | 13 | los_angeles/letter_v3.json#/hindcast_surge7/local_amj_level/wins | 13 | MATCH | direct |
| manuscript:160 | 4.83 | new_york/letter_v3.json#/hindcast_surge7/oni_amj/mae | 4.83 | MATCH | direct |
| manuscript:160 | -0.19 | new_york/letter_v3.json#/hindcast_surge7/oni_amj/mae_gain | -0.19 | MATCH | direct |
| manuscript:160 | -0.97 | new_york/letter_v4.json#/hindcast_circular/oni_amj/ci_vs_trend/0 | -0.97 | MATCH | direct |
| manuscript:160 | 0.52 | new_york/letter_v4.json#/hindcast_circular/oni_amj/ci_vs_trend/1 | 0.52 | MATCH | direct |
| manuscript:160 | -0.03 | new_york/letter_v3.json#/hindcast_surge7/oni_amj/skill_vs_trend | -0.03 | MATCH | direct |
| manuscript:160 | 18 | new_york/letter_v3.json#/hindcast_surge7/oni_amj/wins | 18 | MATCH | direct |
| manuscript:160 | 4.17 | los_angeles/letter_v3.json#/hindcast_surge7/oni_amj/mae | 4.17 | MATCH | direct |
| manuscript:160 | 0.89 | los_angeles/letter_v3.json#/hindcast_surge7/oni_amj/mae_gain | 0.89 | MATCH | direct |
| manuscript:160 | 0.31 | los_angeles/letter_v4.json#/hindcast_circular/oni_amj/ci_vs_trend/0 | 0.31 | MATCH | direct |
| manuscript:160 | 1.52 | los_angeles/letter_v4.json#/hindcast_circular/oni_amj/ci_vs_trend/1 | 1.52 | MATCH | direct |
| manuscript:160 | 0.25 | los_angeles/letter_v3.json#/hindcast_surge7/oni_amj/skill_vs_trend | 0.25 | MATCH | direct |
| manuscript:160 | 21 | los_angeles/letter_v3.json#/hindcast_surge7/oni_amj/wins | 21 | MATCH | direct |
| manuscript:161 | 4.26 | new_york/letter_v3.json#/hindcast_surge7/ersst_jun/mae | 4.26 | MATCH | direct |
| manuscript:161 | 0.38 | new_york/letter_v3.json#/hindcast_surge7/ersst_jun/mae_gain | 0.38 | MATCH | direct |
| manuscript:161 | -0.29 | new_york/letter_v4.json#/hindcast_circular/ersst_jun/ci_vs_trend/0 | -0.29 | MATCH | direct |
| manuscript:161 | 1.01 | new_york/letter_v4.json#/hindcast_circular/ersst_jun/ci_vs_trend/1 | 1.01 | MATCH | direct |
| manuscript:161 | 0.17 | new_york/letter_v3.json#/hindcast_surge7/ersst_jun/skill_vs_trend | 0.17 | MATCH | direct |
| manuscript:161 | 18 | new_york/letter_v3.json#/hindcast_surge7/ersst_jun/wins | 18 | MATCH | direct |
| manuscript:161 | 3.38 | los_angeles/letter_v3.json#/hindcast_surge7/ersst_jun/mae | 3.38 | MATCH | direct |
| manuscript:161 | 1.68 | los_angeles/letter_v3.json#/hindcast_surge7/ersst_jun/mae_gain | 1.68 | MATCH | direct |
| manuscript:161 | 0.47 | los_angeles/letter_v4.json#/hindcast_circular/ersst_jun/ci_vs_trend/0 | 0.47 | MATCH | direct |
| manuscript:161 | 2.96 | los_angeles/letter_v4.json#/hindcast_circular/ersst_jun/ci_vs_trend/1 | 2.96 | MATCH | direct |
| manuscript:161 | 0.38 | los_angeles/letter_v3.json#/hindcast_surge7/ersst_jun/skill_vs_trend | 0.38 | MATCH | direct |
| manuscript:161 | 22 | los_angeles/letter_v3.json#/hindcast_surge7/ersst_jun/wins | 22 | MATCH | direct |
| manuscript:162 | 4.19 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae | 4.19 | MATCH | direct |
| manuscript:162 | 0.44 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 0.44 | MATCH | direct |
| manuscript:162 | -0.13 | new_york/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/0 | -0.13 | MATCH | direct |
| manuscript:162 | 0.98 | new_york/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/1 | 0.98 | MATCH | direct |
| manuscript:162 | 0.18 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/skill_vs_trend | 0.18 | MATCH | direct |
| manuscript:162 | 19 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/wins | 19 | MATCH | direct |
| manuscript:162 | 3.42 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae | 3.42 | MATCH | direct |
| manuscript:162 | 1.64 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 1.64 | MATCH | direct |
| manuscript:162 | 0.54 | los_angeles/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/0 | 0.54 | MATCH | direct |
| manuscript:162 | 2.77 | los_angeles/letter_v4.json#/hindcast_circular/giss_jun/ci_vs_trend/1 | 2.77 | MATCH | direct |
| manuscript:162 | 0.41 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/skill_vs_trend | 0.41 | MATCH | direct |
| manuscript:162 | 23 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/wins | 23 | MATCH | direct |
| manuscript:163 | 4.40 | new_york/letter_v3.json#/hindcast_surge7/giss_selected/mae | 4.40 | MATCH | direct |
| manuscript:163 | 0.24 | new_york/letter_v3.json#/hindcast_surge7/giss_selected/mae_gain | 0.24 | MATCH | direct |
| manuscript:163 | -0.40 | new_york/letter_v4.json#/hindcast_circular/giss_selected/ci_vs_trend/0 | -0.40 | MATCH | direct |
| manuscript:163 | 0.88 | new_york/letter_v4.json#/hindcast_circular/giss_selected/ci_vs_trend/1 | 0.88 | MATCH | direct |
| manuscript:163 | 0.06 | new_york/letter_v3.json#/hindcast_surge7/giss_selected/skill_vs_trend | 0.06 | MATCH | direct |
| manuscript:163 | 16 | new_york/letter_v3.json#/hindcast_surge7/giss_selected/wins | 16 | MATCH | direct |
| manuscript:163 | 3.42 | los_angeles/letter_v3.json#/hindcast_surge7/giss_selected/mae | 3.42 | MATCH | direct |
| manuscript:163 | 1.64 | los_angeles/letter_v3.json#/hindcast_surge7/giss_selected/mae_gain | 1.64 | MATCH | direct |
| manuscript:163 | 0.55 | los_angeles/letter_v4.json#/hindcast_circular/giss_selected/ci_vs_trend/0 | 0.55 | MATCH | direct |
| manuscript:163 | 2.72 | los_angeles/letter_v4.json#/hindcast_circular/giss_selected/ci_vs_trend/1 | 2.72 | MATCH | direct |
| manuscript:163 | 0.41 | los_angeles/letter_v3.json#/hindcast_surge7/giss_selected/skill_vs_trend | 0.41 | MATCH | direct |
| manuscript:163 | 23 | los_angeles/letter_v3.json#/hindcast_surge7/giss_selected/wins | 23 | MATCH | direct |
| manuscript:165 | 3.88 | letter_v7_review.json#/new_york/A/all/vs_trend/mae | 3.88 | MATCH | direct |
| manuscript:165 | 0.76 | letter_v7_review.json#/new_york/A/all/vs_trend/gain | 0.76 | MATCH | direct |
| manuscript:165 | -0.61 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/0 | -0.61 | MATCH | direct |
| manuscript:165 | 2.11 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/1 | 2.11 | MATCH | direct |
| manuscript:165 | 0.20 | letter_v7_review.json#/new_york/A/all/vs_trend/skill | 0.20 | MATCH | direct |
| manuscript:165 | 14 | letter_v7_review.json#/new_york/A/all/vs_trend/wins | 14 | MATCH | direct |
| manuscript:166 | 3.29 | letter_v4c.json#/new_york/msl_sewells_point/mae | 3.29 | MATCH | direct |
| manuscript:166 | 1.34 | letter_v4c.json#/new_york/msl_sewells_point/gain | 1.34 | MATCH | direct |
| manuscript:166 | 0.08 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/hindcast/gain_both_vs_trend_ci/0 | 0.08 | MATCH | direct |
| manuscript:166 | 2.55 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/hindcast/gain_both_vs_trend_ci/1 | 2.55 | MATCH | direct |
| manuscript:166 | 0.42 | letter_v4c.json#/new_york/msl_sewells_point/skill_vs_trend | 0.42 | MATCH | direct |
| manuscript:166 | 16 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/hindcast/wins_both | 16 | MATCH | direct |
| manuscript:171 | 26 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/n | 26 | MATCH | direct |
| manuscript:171 | 4.69 | new_york/letter_v3.json#/hindcast_surge7/local_amj_level/mae_trend | 4.69 | MATCH | direct |
| manuscript:171 | 26 | letter_v7_review.json#/new_york/n_candidates | 26 | MATCH | direct |
| manuscript:177 | 15 | design_metadata.json#/866/value | 15 | MATCH | source declaration |
| manuscript:177 | 1 | design_metadata.json#/867/value | 1 | MATCH | source declaration |
| manuscript:177 | 13 | design_metadata.json#/868/value | 13 | MATCH | source declaration |
| manuscript:177 | 1980 | design_metadata.json#/869/value | 1980 | MATCH | source declaration |
| manuscript:177 | 2025 | design_metadata.json#/870/value | 2025 | MATCH | source declaration |
| manuscript:177 | 2026 | design_metadata.json#/871/value | 2026 | MATCH | source declaration |
| manuscript:181 | 26 | letter_v7_review.json#/new_york/n_candidates | 26 | MATCH | direct |
| manuscript:181 | 16 | letter_v7_review.json#/new_york/A/all/pick_counts/msl_sewells_point | 16 | MATCH | direct |
| manuscript:181 | 28 | letter_v7_review.json#/new_york/A/all/vs_trend/n | 28 | MATCH | direct |
| manuscript:181 | 5 | letter_v7_review.json#/new_york/A/all/pick_counts/msl_charleston | 5 | MATCH | direct |
| manuscript:181 | 3 | letter_v7_review.json#/new_york/A/all/pick_counts/pna_cpc | 3 | MATCH | direct |
| manuscript:181 | 3.88 | letter_v7_review.json#/new_york/A/all/vs_trend/mae | 3.88 | MATCH | direct |
| manuscript:181 | 0.76 | letter_v7_review.json#/new_york/A/all/vs_trend/gain | 0.76 | MATCH | direct |
| manuscript:181 | -0.61 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/0 | -0.61 | MATCH | direct |
| manuscript:181 | 2.11 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/1 | 2.11 | MATCH | direct |
| manuscript:181 | +0.20 | letter_v7_review.json#/new_york/A/all/vs_trend/skill | 0.20 | MATCH | direct |
| manuscript:181 | 0.32 | letter_v7_review.json#/new_york/A/all/vs_nino_only/gain | 0.32 | MATCH | direct |
| manuscript:181 | -0.74 | letter_v7_review.json#/new_york/A/all/vs_nino_only/ci/0 | -0.74 | MATCH | direct |
| manuscript:181 | 1.34 | letter_v7_review.json#/new_york/A/all/vs_nino_only/ci/1 | 1.34 | MATCH | direct |
| manuscript:181 | 3.29 | letter_v4c.json#/new_york/msl_sewells_point/mae | 3.29 | MATCH | direct |
| manuscript:181 | 1.34 | letter_v4c.json#/new_york/msl_sewells_point/gain | 1.34 | MATCH | direct |
| manuscript:181 | 0.08 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/hindcast/gain_both_vs_trend_ci/0 | 0.08 | MATCH | direct |
| manuscript:181 | 2.55 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/hindcast/gain_both_vs_trend_ci/1 | 2.55 | MATCH | direct |
| manuscript:181 | -0.27 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/corr_with_giss_jun | -0.27 | MATCH | direct |
| manuscript:181 | 1.57 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_giss/rr | 1.57 | MATCH | direct |
| manuscript:181 | 1.28 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_giss/ci/0 | 1.28 | MATCH | direct |
| manuscript:181 | 1.92 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_giss/ci/1 | 1.92 | MATCH | direct |
| manuscript:181 | 1.45 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_msl_rr | 1.45 | MATCH | direct |
| manuscript:181 | 1.21 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_msl_ci/0 | 1.21 | MATCH | direct |
| manuscript:181 | 1.73 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/joint_msl_ci/1 | 1.73 | MATCH | direct |
| manuscript:181 | +0.30 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/loo_giss/skill | 0.30 | MATCH | direct |
| manuscript:181 | +0.48 | new_york/letter_v4b.json#/coastal_msl_june/msl_sewells_point/loo_both/skill | 0.48 | MATCH | direct |
| manuscript:183 | 1998 | paper_derived.json#/chronological_selected_years/1998 | 1998 | MATCH | direct |
| manuscript:183 | 1999 | paper_derived.json#/chronological_selected_years/1999 | 1999 | MATCH | direct |
| manuscript:183 | 2007 | paper_derived.json#/chronological_selected_years/2007 | 2007 | MATCH | direct |
| manuscript:183 | 2009 | paper_derived.json#/chronological_selected_years/2009 | 2009 | MATCH | direct |
| manuscript:183 | 2011 | paper_derived.json#/chronological_selected_years/2011 | 2011 | MATCH | direct |
| manuscript:183 | 2019 | paper_derived.json#/chronological_selected_years/2019 | 2019 | MATCH | direct |
| manuscript:183 | 2022 | paper_derived.json#/chronological_selected_years/2022 | 2022 | MATCH | direct |
| manuscript:183 | 2023 | paper_derived.json#/chronological_selected_years/2023 | 2023 | MATCH | direct |
| manuscript:183 | 2004 | paper_derived.json#/chronological_selected_years/2004 | 2004 | MATCH | direct |
| manuscript:183 | 2006 | paper_derived.json#/chronological_selected_years/2006 | 2006 | MATCH | direct |
| manuscript:183 | 2024 | paper_derived.json#/chronological_selected_years/2024 | 2024 | MATCH | direct |
| manuscript:183 | 2025 | paper_derived.json#/chronological_selected_years/2025 | 2025 | MATCH | direct |
| manuscript:183 | 2001 | paper_derived.json#/chronological_selected_years/2001 | 2001 | MATCH | direct |
| manuscript:183 | 2002 | paper_derived.json#/chronological_selected_years/2002 | 2002 | MATCH | direct |
| manuscript:183 | 2010 | paper_derived.json#/chronological_selected_years/2010 | 2010 | MATCH | direct |
| manuscript:183 | 2020 | paper_derived.json#/chronological_selected_years/2020 | 2020 | MATCH | direct |
| manuscript:183 | 2021 | paper_derived.json#/chronological_selected_years/2021 | 2021 | MATCH | direct |
| manuscript:183 | 1995 | paper_derived.json#/chronological_selected_years/1995 | 1995 | MATCH | direct |
| manuscript:183 | 1996 | paper_derived.json#/chronological_selected_years/1996 | 1996 | MATCH | direct |
| manuscript:183 | 4.36 | letter_v7_review.json#/new_york/A/median_vs_trend/mae | 4.36 | MATCH | direct |
| manuscript:185 | 0.25 | letter_v8_rps.json#/los_angeles/unit/nino/vs_trend/rpss | 0.25 | MATCH | direct |
| manuscript:185 | 25 | letter_v8_rps.json#/los_angeles/unit/nino/vs_trend/wins | 25 | MATCH | direct |
| manuscript:185 | 31 | letter_v8_rps.json#/los_angeles/n | 31 | MATCH | direct |
| manuscript:185 | 0.83 | letter_v8_rps.json#/los_angeles/unit/nino/vs_trend/mean_diff | 0.83 | MATCH | direct |
| manuscript:185 | 0.19 | letter_v8_rps.json#/los_angeles/unit/nino/vs_trend/ci/0 | 0.19 | MATCH | direct |
| manuscript:185 | 1.57 | letter_v8_rps.json#/los_angeles/unit/nino/vs_trend/ci/1 | 1.57 | MATCH | direct |
| manuscript:185 | 0.10 | letter_v8_rps.json#/new_york/unit/nino/vs_trend/rpss | 0.10 | MATCH | direct |
| manuscript:185 | 18 | letter_v8_rps.json#/new_york/unit/nino/vs_trend/wins | 18 | MATCH | direct |
| manuscript:185 | 28 | letter_v8_rps.json#/new_york/n | 28 | MATCH | direct |
| manuscript:185 | 0.32 | letter_v8_rps.json#/new_york/unit/nino/vs_trend/mean_diff | 0.32 | MATCH | direct |
| manuscript:185 | 0.00 | letter_v8_rps.json#/new_york/unit/nino/vs_trend/ci/0 | 0.00 | MATCH | direct |
| manuscript:185 | 0.63 | letter_v8_rps.json#/new_york/unit/nino/vs_trend/ci/1 | 0.63 | MATCH | direct |
| manuscript:185 | 0.13 | letter_v8_rps.json#/new_york/unit/chrono/vs_trend/rpss | 0.13 | MATCH | direct |
| manuscript:185 | 0.26 | letter_v8_rps.json#/new_york/unit/sewells/vs_trend/rpss | 0.26 | MATCH | direct |
| manuscript:185 | 0.86 | letter_v8_rps.json#/new_york/unit/sewells/vs_trend/mean_diff | 0.86 | MATCH | direct |
| manuscript:185 | 0.03 | letter_v8_rps.json#/new_york/unit/sewells/vs_trend/ci/0 | 0.03 | MATCH | direct |
| manuscript:185 | 1.70 | letter_v8_rps.json#/new_york/unit/sewells/vs_trend/ci/1 | 1.70 | MATCH | direct |
| manuscript:185 | 0.20 | letter_v8_rps.json#/los_angeles/terc/nino/vs_trend/rpss | 0.20 | MATCH | direct |
| manuscript:185 | 0.19 | letter_v8_rps.json#/new_york/terc/nino/vs_trend/rpss | 0.19 | MATCH | direct |
| manuscript:185 | 0.08 | letter_v8_rps.json#/new_york/terc/chrono/vs_trend/rpss | 0.08 | MATCH | direct |
| manuscript:185 | 0.22 | letter_v8_rps.json#/new_york/terc/sewells/vs_trend/rpss | 0.22 | MATCH | direct |
| manuscript:188 | 2026 | design_metadata.json#/939/value | 2026 | MATCH | source declaration |
| manuscript:188 | +0.98 | new_york/letter_v3.json#/giss_2026/jun_sd | 0.98 | MATCH | direct |
| manuscript:188 | 0.80 | new_york/letter_v4.json#/giss_jun_2026_degC | 0.80 | MATCH | direct |
| manuscript:188 | +1.28 | new_york/letter_v3.json#/giss_2026/max_jun_seen_sd | 1.28 | MATCH | direct |
| manuscript:188 | 2024 | design_metadata.json#/943/value | 2024 | MATCH | source declaration |
| manuscript:188 | 22.5 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/mean | 22.5 | MATCH | direct |
| manuscript:188 | 21 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/median | 21 | MATCH | direct |
| manuscript:188 | 80 | design_metadata.json#/946/value | 80 | MATCH | source declaration |
| manuscript:188 | 11 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/pi80/0 | 11 | MATCH | direct |
| manuscript:188 | 36 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/pi80/1 | 36 | MATCH | direct |
| manuscript:188 | 10.5 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/trend_only_mean | 10.5 | MATCH | direct |
| manuscript:188 | 21.6 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/mean | 21.6 | MATCH | direct |
| manuscript:188 | 13 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/median | 13 | MATCH | direct |
| manuscript:188 | 80 | design_metadata.json#/952/value | 80 | MATCH | source declaration |
| manuscript:188 | 2 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/pi80/0 | 2 | MATCH | direct |
| manuscript:188 | 50 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/pi80/1 | 50 | MATCH | direct |
| manuscript:188 | 3.7 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/trend_only_mean | 3.7 | MATCH | direct |
| manuscript:188 | 2026 | design_metadata.json#/956/value | 2026 | MATCH | source declaration |
| manuscript:188 | 36 | paper_derived.json#/ny_historic_sewells_june_above_2026 | 36 | MATCH | direct |
| manuscript:188 | 42 | new_york/letter_v5.json#/june2026/n_hist | 42 | MATCH | direct |
| manuscript:188 | 2026 | design_metadata.json#/959/value | 2026 | MATCH | source declaration |
| manuscript:188 | 15 | new_york/letter_v5.json#/two_factor/pred_median | 15 | MATCH | direct |
| manuscript:188 | 80 | design_metadata.json#/961/value | 80 | MATCH | source declaration |
| manuscript:188 | 9 | new_york/letter_v5.json#/two_factor/pi80/0 | 9 | MATCH | direct |
| manuscript:188 | 23 | new_york/letter_v5.json#/two_factor/pi80/1 | 23 | MATCH | direct |
| manuscript:188 | 81 | paper_derived.json#/ny_twofactor_p_above_trend_percent | 81 | MATCH | direct |
| manuscript:188 | 15 | design_metadata.json#/965/value | 15 | MATCH | source declaration |
| manuscript:188 | 2026 | design_metadata.json#/966/value | 2026 | MATCH | source declaration |
| manuscript:190 | 22 | new_york/letter_v4.json#/causal/nb/outlook_2026/median | 22 | MATCH | direct |
| manuscript:190 | 13 | design_metadata.json#/968/value | 13 | MATCH | source declaration |
| manuscript:190 | 27 | paper_derived.json#/ny_share_by_dec13_percent | 27 | MATCH | direct |
| manuscript:190 | 6 | new_york/letter_v4.json#/early_2026/expected_by_dec13_median | 6 | MATCH | direct |
| manuscript:190 | 5 | new_york/letter_v4.json#/early_2026/days | 5 | MATCH | direct |
| manuscript:190 | 45 | new_york/letter_v4.json#/early_2026/n_hist | 45 | MATCH | direct |
| manuscript:190 | 73 | letter_v7_review.json#/los_angeles/B/2026/days_above_thr | 73 | MATCH | direct |
| manuscript:190 | 74 | letter_v7_review.json#/los_angeles/B/2026/valid_days | 74 | MATCH | direct |
| manuscript:190 | 46 | letter_v7_review.json#/los_angeles/B/1997/days_above_thr | 46 | MATCH | direct |
| manuscript:190 | 1997 | design_metadata.json#/976/value | 1997 | MATCH | source declaration |
| manuscript:190 | 98 | design_metadata.json#/977/value | 98 | MATCH | source declaration |
| manuscript:190 | 2026 | design_metadata.json#/978/value | 2026 | MATCH | source declaration |
| manuscript:190 | 32 | paper_derived.json#/la_early_level_change_cm | 32 | MATCH | direct |
| manuscript:190 | 2015 | design_metadata.json#/980/value | 2015 | MATCH | source declaration |
| manuscript:190 | 2024 | design_metadata.json#/981/value | 2024 | MATCH | source declaration |
| manuscript:190 | 2027 | design_metadata.json#/982/value | 2027 | MATCH | source declaration |
| manuscript:194 | 29 | new_york/letter_v3.json#/screen_n/candidates | 29 | MATCH | direct |
| manuscript:194 | 27 | new_york/letter_v4.json#/screen_june_n | 27 | MATCH | direct |
| manuscript:194 | 5.3 | los_angeles/letter_v4.json#/level/slope_cm_per_sd | 5.3 | MATCH | direct |
| manuscript:194 | 1.6 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 1.6 | MATCH | direct |
| manuscript:194 | 32 | paper_derived.json#/la_nino_mae_reduction_percent | 32 | MATCH | direct |
| manuscript:194 | 0.4 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/mae_gain | 0.4 | MATCH | direct |
| manuscript:194 | 10 | paper_derived.json#/ny_nino_mae_reduction_percent | 10 | MATCH | direct |
| manuscript:194 | 0.8 | letter_v7_review.json#/new_york/A/all/vs_trend/gain | 0.8 | MATCH | direct |
| manuscript:194 | 16 | paper_derived.json#/ny_chrono_mae_reduction_percent | 16 | MATCH | direct |
| manuscript:194 | 25 | paper_derived.json#/la_nino_unit_rpss_percent | 25 | MATCH | direct |
| manuscript:194 | 10 | paper_derived.json#/ny_nino_unit_rpss_percent | 10 | MATCH | direct |
| manuscript:194 | 13 | paper_derived.json#/ny_chrono_unit_rpss_percent | 13 | MATCH | direct |
| manuscript:194 | 2026 | design_metadata.json#/995/value | 2026 | MATCH | source declaration |
| manuscript:194 | 27 | design_metadata.json#/996/value | 27 | MATCH | source declaration |
| manuscript:194 | 15 | new_york/letter_v5.json#/two_factor/pred_median | 15 | MATCH | direct |
| manuscript:194 | 21 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/median | 21 | MATCH | direct |
| manuscript:194 | 10 | new_york/letter_v3.json#/nb_surge7_giss_jun/outlook_2026/trend_only_mean | 10 | MATCH | direct |
| manuscript:198 | 5 | design_metadata.json#/1000/value | 5 | MATCH | source declaration |
| manuscript:198 | 99 | design_metadata.json#/1001/value | 99 | MATCH | source declaration |
| manuscript:200 | 2026 | design_metadata.json#/1002/value | 2026 | MATCH | source declaration |
| manuscript:200 | 27 | design_metadata.json#/1003/value | 27 | MATCH | source declaration |
| manuscript:200 | 2027 | design_metadata.json#/1004/value | 2027 | MATCH | source declaration |
| manuscript:203 | 2026 | design_metadata.json#/1005/value | 2026 | MATCH | source declaration |
| manuscript:206 | 4 | design_metadata.json#/1006/value | 4 | MATCH | source declaration |
| manuscript:206 | 4 | design_metadata.json#/1007/value | 4 | MATCH | source declaration |
| manuscript:206 | 01358000 | design_metadata.json#/1008/value | 1358000 | MATCH | source declaration |
| manuscript:212 | 365 | design_metadata.json#/1009/value | 365 | MATCH | source declaration |
| manuscript:212 | 180 | design_metadata.json#/1010/value | 180 | MATCH | source declaration |
| manuscript:212 | 80 | design_metadata.json#/1011/value | 80 | MATCH | source declaration |
| manuscript:212 | 1997 | design_metadata.json#/1012/value | 1997 | MATCH | source declaration |
| manuscript:212 | 98 | design_metadata.json#/1013/value | 98 | MATCH | source declaration |
| manuscript:212 | 263 | paper_derived.json#/ny_nov1997_valid_hours | 263 | MATCH | direct |
| manuscript:212 | 1997 | design_metadata.json#/1015/value | 1997 | MATCH | source declaration |
| manuscript:212 | 98 | design_metadata.json#/1016/value | 98 | MATCH | source declaration |
| manuscript:212 | 330 | design_metadata.json#/1017/value | 330 | MATCH | source declaration |
| manuscript:212 | 219 | letter_v7c_checks.json#/new_york/coverage/min_valid_in_window | 219 | MATCH | direct |
| manuscript:214 | 1981 | design_metadata.json#/1019/value | 1981 | MATCH | source declaration |
| manuscript:214 | 2010 | design_metadata.json#/1020/value | 2010 | MATCH | source declaration |
| manuscript:214 | 1981 | design_metadata.json#/1021/value | 1981 | MATCH | source declaration |
| manuscript:214 | 2010 | design_metadata.json#/1022/value | 2010 | MATCH | source declaration |
| manuscript:214 | 2026 | design_metadata.json#/1023/value | 2026 | MATCH | source declaration |
| manuscript:214 | +1.85 | paper_derived.json#/giss_jun2026_detrended_sd | 1.85 | MATCH | direct |
| manuscript:214 | +0.98 | new_york/letter_v3.json#/giss_2026/jun_sd | 0.98 | MATCH | direct |
| manuscript:217 | 4 | design_metadata.json#/1026/value | 4 | MATCH | source declaration |
| manuscript:217 | 1200 | design_metadata.json#/1027/value | 1200 | MATCH | source declaration |
| manuscript:217 | 60 | design_metadata.json#/1028/value | 60 | MATCH | source declaration |
| manuscript:217 | 60 | design_metadata.json#/1029/value | 60 | MATCH | source declaration |
| manuscript:217 | 5 | design_metadata.json#/1030/value | 5 | MATCH | source declaration |
| manuscript:217 | 5 | design_metadata.json#/1031/value | 5 | MATCH | source declaration |
| manuscript:217 | 170 | design_metadata.json#/1032/value | 170 | MATCH | source declaration |
| manuscript:217 | 120 | design_metadata.json#/1033/value | 120 | MATCH | source declaration |
| manuscript:217 | 0 | design_metadata.json#/1034/value | 0 | MATCH | source declaration |
| manuscript:217 | 60 | design_metadata.json#/1035/value | 60 | MATCH | source declaration |
| manuscript:217 | 80 | design_metadata.json#/1036/value | 80 | MATCH | source declaration |
| manuscript:217 | 0 | design_metadata.json#/1037/value | 0 | MATCH | source declaration |
| manuscript:217 | 50 | design_metadata.json#/1038/value | 50 | MATCH | source declaration |
| manuscript:217 | 60 | design_metadata.json#/1039/value | 60 | MATCH | source declaration |
| manuscript:217 | 50 | design_metadata.json#/1040/value | 50 | MATCH | source declaration |
| manuscript:217 | 20 | design_metadata.json#/1041/value | 20 | MATCH | source declaration |
| manuscript:217 | 35 | design_metadata.json#/1042/value | 35 | MATCH | source declaration |
| manuscript:217 | 45 | design_metadata.json#/1043/value | 45 | MATCH | source declaration |
| manuscript:217 | 75 | design_metadata.json#/1044/value | 75 | MATCH | source declaration |
| manuscript:217 | 60 | design_metadata.json#/1045/value | 60 | MATCH | source declaration |
| manuscript:217 | 10 | design_metadata.json#/1046/value | 10 | MATCH | source declaration |
| manuscript:217 | 20 | design_metadata.json#/1047/value | 20 | MATCH | source declaration |
| manuscript:217 | 80 | design_metadata.json#/1048/value | 80 | MATCH | source declaration |
| manuscript:217 | 20 | design_metadata.json#/1049/value | 20 | MATCH | source declaration |
| manuscript:217 | 50 | design_metadata.json#/1050/value | 50 | MATCH | source declaration |
| manuscript:217 | 4 | design_metadata.json#/1051/value | 4 | MATCH | source declaration |
| manuscript:217 | 01358000 | design_metadata.json#/1052/value | 1358000 | MATCH | source declaration |
| manuscript:217 | 2695540 | design_metadata.json#/1053/value | 2695540 | MATCH | source declaration |
| manuscript:217 | 8418150 | design_metadata.json#/1054/value | 8418150 | MATCH | source declaration |
| manuscript:217 | 8443970 | design_metadata.json#/1055/value | 8443970 | MATCH | source declaration |
| manuscript:217 | 8510560 | design_metadata.json#/1056/value | 8510560 | MATCH | source declaration |
| manuscript:217 | 8531680 | design_metadata.json#/1057/value | 8531680 | MATCH | source declaration |
| manuscript:217 | 8534720 | design_metadata.json#/1058/value | 8534720 | MATCH | source declaration |
| manuscript:217 | 8638610 | design_metadata.json#/1059/value | 8638610 | MATCH | source declaration |
| manuscript:217 | 8665530 | design_metadata.json#/1060/value | 8665530 | MATCH | source declaration |
| manuscript:217 | 8724580 | design_metadata.json#/1061/value | 8724580 | MATCH | source declaration |
| manuscript:217 | 8516945 | design_metadata.json#/1062/value | 8516945 | MATCH | source declaration |
| manuscript:217 | 1998 | design_metadata.json#/1063/value | 1998 | MATCH | source declaration |
| manuscript:217 | 50 | design_metadata.json#/1064/value | 50 | MATCH | source declaration |
| manuscript:217 | 165 | design_metadata.json#/1065/value | 165 | MATCH | source declaration |
| manuscript:217 | 85 | design_metadata.json#/1066/value | 85 | MATCH | source declaration |
| manuscript:217 | 65.08 | design_metadata.json#/1067/value | 65.08 | MATCH | source declaration |
| manuscript:217 | 22.73 | design_metadata.json#/1068/value | 22.73 | MATCH | source declaration |
| manuscript:217 | 37.74 | design_metadata.json#/1069/value | 37.74 | MATCH | source declaration |
| manuscript:217 | 25.68 | design_metadata.json#/1070/value | 25.68 | MATCH | source declaration |
| manuscript:217 | 40.25 | design_metadata.json#/1071/value | 40.25 | MATCH | source declaration |
| manuscript:217 | 73.0 | design_metadata.json#/1072/value | 73.0 | MATCH | source declaration |
| manuscript:217 | 10 | design_metadata.json#/1073/value | 10 | MATCH | source declaration |
| manuscript:217 | 2 | design_metadata.json#/1074/value | 2 | MATCH | source declaration |
| manuscript:226 | 8518750 | design_metadata.json#/1075/value | 8518750 | MATCH | source declaration |
| manuscript:226 | 9410660 | design_metadata.json#/1076/value | 9410660 | MATCH | source declaration |
| manuscript:226 | 1980 | design_metadata.json#/1077/value | 1980 | MATCH | source declaration |
| manuscript:226 | 2025 | design_metadata.json#/1078/value | 2025 | MATCH | source declaration |
| manuscript:228 | 8516945 | design_metadata.json#/1079/value | 8516945 | MATCH | source declaration |
| manuscript:228 | 1998 | design_metadata.json#/1080/value | 1998 | MATCH | source declaration |
| manuscript:229 | 30 | design_metadata.json#/1081/value | 30 | MATCH | source declaration |
| manuscript:229 | 2026 | design_metadata.json#/1082/value | 2026 | MATCH | source declaration |
| manuscript:229 | 1 | design_metadata.json#/1083/value | 1 | MATCH | source declaration |
| manuscript:229 | 13 | design_metadata.json#/1084/value | 13 | MATCH | source declaration |
| manuscript:229 | 2026 | design_metadata.json#/1085/value | 2026 | MATCH | source declaration |
| manuscript:230 | 1200 | design_metadata.json#/1086/value | 1200 | MATCH | source declaration |
| manuscript:230 | 60 | design_metadata.json#/1087/value | 60 | MATCH | source declaration |
| manuscript:230 | 60 | design_metadata.json#/1088/value | 60 | MATCH | source declaration |
| manuscript:233 | 4 | design_metadata.json#/1089/value | 4 | MATCH | source declaration |
| manuscript:234 | 01358000 | design_metadata.json#/1090/value | 1358000 | MATCH | source declaration |
| manuscript:235 | 2 | design_metadata.json#/1091/value | 2 | MATCH | source declaration |
| manuscript:235 | 1981 | design_metadata.json#/1092/value | 1981 | MATCH | source declaration |
| manuscript:241 | 2026 | design_metadata.json#/1093/value | 2026 | MATCH | source declaration |
| manuscript:241 | 30 | design_metadata.json#/1094/value | 30 | MATCH | source declaration |
| manuscript:241 | 2026 | design_metadata.json#/1095/value | 2026 | MATCH | source declaration |
| manuscript:241 | 1 | design_metadata.json#/1096/value | 1 | MATCH | source declaration |
| manuscript:241 | 13 | design_metadata.json#/1097/value | 13 | MATCH | source declaration |
| manuscript:241 | 2026 | design_metadata.json#/1098/value | 2026 | MATCH | source declaration |
| manuscript:241 | 74 | letter_v7_review.json#/los_angeles/B/2026/valid_days | 74 | MATCH | direct |
| manuscript:241 | 0.25 | letter_v7_review.json#/los_angeles/B/2026/anomaly_mean_m | 0.25 | MATCH | direct |
| manuscript:241 | 0.119 | letter_v7_review.json#/los_angeles/B/2026/anomaly_min_m | 0.119 | MATCH | direct |
| manuscript:241 | 0.120 | los_angeles/letter_v3.json#/thr | 0.120 | MATCH | direct |
| manuscript:241 | 2026 | design_metadata.json#/1103/value | 2026 | MATCH | source declaration |
| manuscript:241 | 0.32 | letter_v7_review.json#/los_angeles/B/monthly_check/noaa_msl_octnov2026_minus_2015_2024_m | 0.32 | MATCH | direct |
| manuscript:241 | 2015 | design_metadata.json#/1105/value | 2015 | MATCH | source declaration |
| manuscript:241 | 2024 | design_metadata.json#/1106/value | 2024 | MATCH | source declaration |
| manuscript:241 | 0.32 | letter_v7_review.json#/los_angeles/B/monthly_check/our_ntr_octnov2026_minus_2015_2024_m | 0.32 | MATCH | direct |
| manuscript:246 | 1 | design_metadata.json#/1108/value | 1 | MATCH | source declaration |
| manuscript:246 | 1981 | design_metadata.json#/1109/value | 1981 | MATCH | source declaration |
| manuscript:246 | 1994 | design_metadata.json#/1110/value | 1994 | MATCH | source declaration |
| manuscript:246 | 0.126 | letter_v7_review.json#/los_angeles/D/1981_1994/thr_m | 0.126 | MATCH | direct |
| manuscript:246 | 0.120 | los_angeles/letter_v3.json#/thr | 0.120 | MATCH | direct |
| manuscript:246 | 3.67 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/rr | 3.67 | MATCH | direct |
| manuscript:246 | 2.19 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/ci/0 | 2.19 | MATCH | direct |
| manuscript:246 | 6.13 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/ci/1 | 6.13 | MATCH | direct |
| manuscript:246 | 1.49 | letter_v7_review.json#/los_angeles/D/1981_1994/gain | 1.49 | MATCH | direct |
| manuscript:246 | 0.57 | letter_v7_review.json#/los_angeles/D/1981_1994/ci/0 | 0.57 | MATCH | direct |
| manuscript:246 | 2.47 | letter_v7_review.json#/los_angeles/D/1981_1994/ci/1 | 2.47 | MATCH | direct |
| manuscript:246 | 1982 | letter_v7c_checks.json#/los_angeles/nested/non_october_folds/0/held_out | 1982 | MATCH | direct |
| manuscript:246 | 1987 | letter_v7c_checks.json#/los_angeles/nested/non_october_folds/1/held_out | 1987 | MATCH | direct |
| manuscript:246 | +0.37 | letter_v7c_checks.json#/los_angeles/nested/nested_skill | 0.37 | MATCH | direct |
| manuscript:246 | +0.50 | letter_v7c_checks.json#/los_angeles/nested/oct_fixed_same_df | 0.50 | MATCH | direct |
| manuscript:248 | 0.30 | design_metadata.json#/1123/value | 0.30 | MATCH | source declaration |
| manuscript:248 | 1998 | design_metadata.json#/1124/value | 1998 | MATCH | source declaration |
| manuscript:248 | 15 | design_metadata.json#/1125/value | 15 | MATCH | source declaration |
| manuscript:248 | 2010 | design_metadata.json#/1126/value | 2010 | MATCH | source declaration |
| manuscript:248 | 1997 | design_metadata.json#/1127/value | 1997 | MATCH | source declaration |
| manuscript:248 | 98 | design_metadata.json#/1128/value | 98 | MATCH | source declaration |
| manuscript:253 | 95 | design_metadata.json#/1129/value | 95 | MATCH | source declaration |
| manuscript:266 | 1.67 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 1.67 | MATCH | direct |
| manuscript:266 | 1.32 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/ci/0 | 1.32 | MATCH | direct |
| manuscript:266 | 2.12 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/ci/1 | 2.12 | MATCH | direct |
| manuscript:266 | 42 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun/n | 42 | MATCH | direct |
| manuscript:267 | 1.56 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/rr | 1.56 | MATCH | direct |
| manuscript:267 | 1.27 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/ci/0 | 1.27 | MATCH | direct |
| manuscript:267 | 1.91 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/ci/1 | 1.91 | MATCH | direct |
| manuscript:267 | 42 | new_york/letter_v3.json#/decomposition/event7\|giss_jun/n | 42 | MATCH | direct |
| manuscript:268 | 1.27 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/rr | 1.27 | MATCH | direct |
| manuscript:268 | 1.07 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/ci/0 | 1.07 | MATCH | direct |
| manuscript:268 | 1.51 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/ci/1 | 1.51 | MATCH | direct |
| manuscript:268 | 42 | new_york/letter_v3.json#/decomposition/storm7\|giss_jun/n | 42 | MATCH | direct |
| manuscript:269 | 1.46 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/rr | 1.46 | MATCH | direct |
| manuscript:269 | 1.20 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/0 | 1.20 | MATCH | direct |
| manuscript:269 | 1.79 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/1 | 1.79 | MATCH | direct |
| manuscript:269 | 42 | new_york/letter_v3.json#/decomposition/surge7\|giss_jun + level/n | 42 | MATCH | direct |
| manuscript:270 | 1.65 | new_york/letter_v3.json#/decomposition/surge6\|giss_jun/rr | 1.65 | MATCH | direct |
| manuscript:270 | 1.31 | new_york/letter_v3.json#/decomposition/surge6\|giss_jun/ci/0 | 1.31 | MATCH | direct |
| manuscript:270 | 2.07 | new_york/letter_v3.json#/decomposition/surge6\|giss_jun/ci/1 | 2.07 | MATCH | direct |
| manuscript:270 | 43 | new_york/letter_v3.json#/decomposition/surge6\|giss_jun/n | 43 | MATCH | direct |
| manuscript:271 | 1.61 | new_york/letter_v3.json#/decomposition/surge7\|ersst_jun/rr | 1.61 | MATCH | direct |
| manuscript:271 | 1.28 | new_york/letter_v3.json#/decomposition/surge7\|ersst_jun/ci/0 | 1.28 | MATCH | direct |
| manuscript:271 | 2.02 | new_york/letter_v3.json#/decomposition/surge7\|ersst_jun/ci/1 | 2.02 | MATCH | direct |
| manuscript:272 | 1.52 | new_york/letter_v3.json#/decomposition/surge7\|oni_jas/rr | 1.52 | MATCH | direct |
| manuscript:272 | 1.25 | new_york/letter_v3.json#/decomposition/surge7\|oni_jas/ci/0 | 1.25 | MATCH | direct |
| manuscript:272 | 1.86 | new_york/letter_v3.json#/decomposition/surge7\|oni_jas/ci/1 | 1.86 | MATCH | direct |
| manuscript:273 | 0.250 | new_york/letter_v3b.json#/thresholds/0/thr_m | 0.250 | MATCH | direct |
| manuscript:273 | 1.35 | new_york/letter_v3b.json#/thresholds/0/rr | 1.35 | MATCH | direct |
| manuscript:273 | 1.13 | new_york/letter_v3b.json#/thresholds/0/ci/0 | 1.13 | MATCH | direct |
| manuscript:273 | 1.61 | new_york/letter_v3b.json#/thresholds/0/ci/1 | 1.61 | MATCH | direct |
| manuscript:273 | 15.8 | new_york/letter_v3b.json#/thresholds/0/mean | 15.8 | MATCH | direct |
| manuscript:273 | +0.19 | new_york/letter_v3b.json#/thresholds/0/loo_skill | 0.19 | MATCH | direct |
| manuscript:274 | 0.350 | new_york/letter_v3b.json#/thresholds/2/thr_m | 0.350 | MATCH | direct |
| manuscript:274 | 1.68 | new_york/letter_v3b.json#/thresholds/2/rr | 1.68 | MATCH | direct |
| manuscript:274 | 1.29 | new_york/letter_v3b.json#/thresholds/2/ci/0 | 1.29 | MATCH | direct |
| manuscript:274 | 2.19 | new_york/letter_v3b.json#/thresholds/2/ci/1 | 2.19 | MATCH | direct |
| manuscript:274 | 6.8 | new_york/letter_v3b.json#/thresholds/2/mean | 6.8 | MATCH | direct |
| manuscript:274 | +0.26 | new_york/letter_v3b.json#/thresholds/2/loo_skill | 0.26 | MATCH | direct |
| manuscript:275 | 0.400 | new_york/letter_v3b.json#/thresholds/3/thr_m | 0.400 | MATCH | direct |
| manuscript:275 | 1.74 | new_york/letter_v3b.json#/thresholds/3/rr | 1.74 | MATCH | direct |
| manuscript:275 | 1.32 | new_york/letter_v3b.json#/thresholds/3/ci/0 | 1.32 | MATCH | direct |
| manuscript:275 | 2.29 | new_york/letter_v3b.json#/thresholds/3/ci/1 | 2.29 | MATCH | direct |
| manuscript:275 | 4.3 | new_york/letter_v3b.json#/thresholds/3/mean | 4.3 | MATCH | direct |
| manuscript:275 | +0.28 | new_york/letter_v3b.json#/thresholds/3/loo_skill | 0.28 | MATCH | direct |
| manuscript:276 | 1.76 | new_york/letter_v4.json#/causal/rr | 1.76 | MATCH | direct |
| manuscript:276 | 1.28 | new_york/letter_v4.json#/causal/ci/0 | 1.28 | MATCH | direct |
| manuscript:276 | 2.44 | new_york/letter_v4.json#/causal/ci/1 | 2.44 | MATCH | direct |
| manuscript:276 | 43 | new_york/letter_v4.json#/causal/n | 43 | MATCH | direct |
| manuscript:276 | +0.20 | new_york/letter_v4.json#/causal/loo_skill | 0.20 | MATCH | direct |
| manuscript:277 | 1 | design_metadata.json#/1179/value | 1 | MATCH | source declaration |
| manuscript:277 | 1982 | design_metadata.json#/1180/value | 1982 | MATCH | source declaration |
| manuscript:277 | 1987 | design_metadata.json#/1181/value | 1987 | MATCH | source declaration |
| manuscript:277 | 1.72 | new_york/letter_v3b.json#/drop_strong_el_nino/rr | 1.72 | MATCH | direct |
| manuscript:277 | 1.34 | new_york/letter_v3b.json#/drop_strong_el_nino/ci/0 | 1.34 | MATCH | direct |
| manuscript:277 | 2.23 | new_york/letter_v3b.json#/drop_strong_el_nino/ci/1 | 2.23 | MATCH | direct |
| manuscript:277 | 40 | new_york/letter_v3b.json#/drop_strong_el_nino/n | 40 | MATCH | direct |
| manuscript:278 | -1 | design_metadata.json#/1186/value | -1 | MATCH | source declaration |
| manuscript:278 | 1.79 | new_york/letter_v3b.json#/drop_strong_la_nina/rr | 1.79 | MATCH | direct |
| manuscript:278 | 1.36 | new_york/letter_v3b.json#/drop_strong_la_nina/ci/0 | 1.36 | MATCH | direct |
| manuscript:278 | 2.36 | new_york/letter_v3b.json#/drop_strong_la_nina/ci/1 | 2.36 | MATCH | direct |
| manuscript:278 | 39 | new_york/letter_v3b.json#/drop_strong_la_nina/n | 39 | MATCH | direct |
| manuscript:279 | 1.63 | new_york/letter_v3b.json#/drop_one_rr_range/0 | 1.63 | MATCH | direct |
| manuscript:279 | 1.76 | new_york/letter_v3b.json#/drop_one_rr_range/1 | 1.76 | MATCH | direct |
| manuscript:280 | 1.61 | new_york/letter_v3b.json#/drop_episode/0/rr | 1.61 | MATCH | direct |
| manuscript:280 | 1.74 | new_york/letter_v3b.json#/drop_episode/1/rr | 1.74 | MATCH | direct |
| manuscript:280 | 1982 | new_york/letter_v3b.json#/drop_episode/0/episode | 1982 | MATCH | direct |
| manuscript:280 | 1987 | new_york/letter_v3b.json#/drop_episode/1/episode | 1987 | MATCH | direct |
| manuscript:281 | +0.30 | new_york/letter_v3b.json#/loo_fixed_june/skill | 0.30 | MATCH | direct |
| manuscript:281 | 3.90 | new_york/letter_v3b.json#/loo_fixed_june/mae | 3.90 | MATCH | direct |
| manuscript:281 | 4.69 | new_york/letter_v3b.json#/loo_fixed_june/mae_trend | 4.69 | MATCH | direct |
| manuscript:282 | +0.25 | new_york/letter_v3b.json#/nested_apr_oct/skill | 0.25 | MATCH | direct |
| manuscript:282 | 41 | new_york/letter_v3b.json#/nested_apr_oct/chosen/6 | 41 | MATCH | direct |
| manuscript:282 | 1 | new_york/letter_v3b.json#/nested_apr_oct/chosen/7 | 1 | MATCH | direct |
| manuscript:283 | +0.30 | new_york/letter_v3b.json#/nested_apr_jun/skill | 0.30 | MATCH | direct |
| manuscript:283 | 3.90 | new_york/letter_v3b.json#/nested_apr_jun/mae | 3.90 | MATCH | direct |
| manuscript:283 | 4.69 | new_york/letter_v3b.json#/nested_apr_jun/mae_trend | 4.69 | MATCH | direct |
| manuscript:284 | 1.68 | new_york/letter_v3.json#/nb_surge7_giss_jun/rr | 1.68 | MATCH | direct |
| manuscript:284 | 0.09 | new_york/letter_v3.json#/nb_surge7_giss_jun/alpha | 0.09 | MATCH | direct |
| manuscript:284 | 80 | design_metadata.json#/1208/value | 80 | MATCH | source declaration |
| manuscript:284 | 81 | paper_derived.json#/ny_loo_coverage_percent | 81 | MATCH | direct |
| manuscript:285 | 2024 | design_metadata.json#/1210/value | 2024 | MATCH | source declaration |
| manuscript:285 | 1.57 | new_york/letter_v5.json#/two_factor/coef/x/rr | 1.57 | MATCH | direct |
| manuscript:285 | 1.44 | new_york/letter_v5.json#/two_factor/coef/m/rr | 1.44 | MATCH | direct |
| manuscript:285 | 0.03 | new_york/letter_v5.json#/two_factor/alpha | 0.03 | MATCH | direct |
| manuscript:285 | 80 | design_metadata.json#/1214/value | 80 | MATCH | source declaration |
| manuscript:285 | 83 | paper_derived.json#/ny_twofactor_coverage_percent | 83 | MATCH | direct |
| manuscript:285 | 2026 | design_metadata.json#/1216/value | 2026 | MATCH | source declaration |
| manuscript:285 | 27 | design_metadata.json#/1217/value | 27 | MATCH | source declaration |
| manuscript:285 | 15 | new_york/letter_v5.json#/two_factor/pred_median | 15 | MATCH | direct |
| manuscript:285 | 9 | new_york/letter_v5.json#/two_factor/pi80/0 | 9 | MATCH | direct |
| manuscript:285 | 23 | new_york/letter_v5.json#/two_factor/pi80/1 | 23 | MATCH | direct |
| manuscript:286 | 1.41 | new_york/letter_v4.json#/mediation/plus_atm/rr | 1.41 | MATCH | direct |
| manuscript:286 | 1.15 | new_york/letter_v4.json#/mediation/plus_atm/ci/0 | 1.15 | MATCH | direct |
| manuscript:286 | 1.72 | new_york/letter_v4.json#/mediation/plus_atm/ci/1 | 1.72 | MATCH | direct |
| manuscript:286 | 41 | new_york/letter_v4.json#/mediation/plus_atm/n | 41 | MATCH | direct |
| manuscript:286 | 1.67 | new_york/letter_v4.json#/mediation/base/rr | 1.67 | MATCH | direct |
| manuscript:287 | 1.37 | new_york/letter_v4.json#/mediation/plus_atm_level/rr | 1.37 | MATCH | direct |
| manuscript:287 | 1.13 | new_york/letter_v4.json#/mediation/plus_atm_level/ci/0 | 1.13 | MATCH | direct |
| manuscript:287 | 1.68 | new_york/letter_v4.json#/mediation/plus_atm_level/ci/1 | 1.68 | MATCH | direct |
| manuscript:288 | 0.95 | new_york/letter_v6_degaetano.json#/gulf_jun/rr | 0.95 | MATCH | direct |
| manuscript:288 | 0.79 | new_york/letter_v6_degaetano.json#/gulf_jun/ci/0 | 0.79 | MATCH | direct |
| manuscript:288 | 1.14 | new_york/letter_v6_degaetano.json#/gulf_jun/ci/1 | 1.14 | MATCH | direct |
| manuscript:288 | 1.67 | new_york/letter_v6_degaetano.json#/gulf_jun/joint_rr_nino | 1.67 | MATCH | direct |
| manuscript:288 | -0.04 | new_york/letter_v6_degaetano.json#/gulf_jun/loo_skill | -0.04 | MATCH | direct |
| manuscript:288 | +0.29 | new_york/letter_v6_degaetano.json#/gulf_jun/joint_loo_skill | 0.29 | MATCH | direct |
| manuscript:289 | 1.06 | new_york/letter_v6_degaetano.json#/gulf_jja/rr | 1.06 | MATCH | direct |
| manuscript:289 | 0.89 | new_york/letter_v6_degaetano.json#/gulf_jja/ci/0 | 0.89 | MATCH | direct |
| manuscript:289 | 1.25 | new_york/letter_v6_degaetano.json#/gulf_jja/ci/1 | 1.25 | MATCH | direct |
| manuscript:289 | 1.67 | new_york/letter_v6_degaetano.json#/gulf_jja/joint_rr_nino | 1.67 | MATCH | direct |
| manuscript:289 | -0.04 | new_york/letter_v6_degaetano.json#/gulf_jja/loo_skill | -0.04 | MATCH | direct |
| manuscript:289 | +0.27 | new_york/letter_v6_degaetano.json#/gulf_jja/joint_loo_skill | 0.27 | MATCH | direct |
| manuscript:290 | 1.15 | new_york/letter_v6_degaetano.json#/gulf_jfm/rr | 1.15 | MATCH | direct |
| manuscript:290 | 0.97 | new_york/letter_v6_degaetano.json#/gulf_jfm/ci/0 | 0.97 | MATCH | direct |
| manuscript:290 | 1.35 | new_york/letter_v6_degaetano.json#/gulf_jfm/ci/1 | 1.35 | MATCH | direct |
| manuscript:290 | 1.64 | new_york/letter_v6_degaetano.json#/gulf_jfm/joint_rr_nino | 1.64 | MATCH | direct |
| manuscript:290 | +0.02 | new_york/letter_v6_degaetano.json#/gulf_jfm/loo_skill | 0.02 | MATCH | direct |
| manuscript:290 | +0.31 | new_york/letter_v6_degaetano.json#/gulf_jfm/joint_loo_skill | 0.31 | MATCH | direct |
| manuscript:291 | 0.79 | new_york/letter_v6_degaetano.json#/se_coast_jun/rr | 0.79 | MATCH | direct |
| manuscript:291 | 0.66 | new_york/letter_v6_degaetano.json#/se_coast_jun/ci/0 | 0.66 | MATCH | direct |
| manuscript:291 | 0.96 | new_york/letter_v6_degaetano.json#/se_coast_jun/ci/1 | 0.96 | MATCH | direct |
| manuscript:291 | 1.63 | new_york/letter_v6_degaetano.json#/se_coast_jun/joint_rr_nino | 1.63 | MATCH | direct |
| manuscript:291 | +0.10 | new_york/letter_v6_degaetano.json#/se_coast_jun/loo_skill | 0.10 | MATCH | direct |
| manuscript:291 | +0.37 | new_york/letter_v6_degaetano.json#/se_coast_jun/joint_loo_skill | 0.37 | MATCH | direct |
| manuscript:292 | 0.91 | new_york/letter_v6_degaetano.json#/se_coast_jja/rr | 0.91 | MATCH | direct |
| manuscript:292 | 0.75 | new_york/letter_v6_degaetano.json#/se_coast_jja/ci/0 | 0.75 | MATCH | direct |
| manuscript:292 | 1.10 | new_york/letter_v6_degaetano.json#/se_coast_jja/ci/1 | 1.10 | MATCH | direct |
| manuscript:292 | 1.68 | new_york/letter_v6_degaetano.json#/se_coast_jja/joint_rr_nino | 1.68 | MATCH | direct |
| manuscript:292 | -0.02 | new_york/letter_v6_degaetano.json#/se_coast_jja/loo_skill | -0.02 | MATCH | direct |
| manuscript:292 | +0.29 | new_york/letter_v6_degaetano.json#/se_coast_jja/joint_loo_skill | 0.29 | MATCH | direct |
| manuscript:293 | 1.07 | new_york/letter_v6_degaetano.json#/se_coast_jfm/rr | 1.07 | MATCH | direct |
| manuscript:293 | 0.92 | new_york/letter_v6_degaetano.json#/se_coast_jfm/ci/0 | 0.92 | MATCH | direct |
| manuscript:293 | 1.24 | new_york/letter_v6_degaetano.json#/se_coast_jfm/ci/1 | 1.24 | MATCH | direct |
| manuscript:293 | 1.67 | new_york/letter_v6_degaetano.json#/se_coast_jfm/joint_rr_nino | 1.67 | MATCH | direct |
| manuscript:293 | -0.03 | new_york/letter_v6_degaetano.json#/se_coast_jfm/loo_skill | -0.03 | MATCH | direct |
| manuscript:293 | +0.28 | new_york/letter_v6_degaetano.json#/se_coast_jfm/joint_loo_skill | 0.28 | MATCH | direct |
| manuscript:294 | 3.88 | letter_v7_review.json#/new_york/A/all/vs_trend/mae | 3.88 | MATCH | direct |
| manuscript:294 | 0.76 | letter_v7_review.json#/new_york/A/all/vs_trend/gain | 0.76 | MATCH | direct |
| manuscript:294 | -0.61 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/0 | -0.61 | MATCH | direct |
| manuscript:294 | 2.11 | letter_v7_review.json#/new_york/A/all/vs_trend/ci/1 | 2.11 | MATCH | direct |
| manuscript:294 | +0.20 | letter_v7_review.json#/new_york/A/all/vs_trend/skill | 0.20 | MATCH | direct |
| manuscript:296 | 3.63 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/rr | 3.63 | MATCH | direct |
| manuscript:296 | 2.17 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/ci/0 | 2.17 | MATCH | direct |
| manuscript:296 | 6.10 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/ci/1 | 6.10 | MATCH | direct |
| manuscript:296 | 46 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun/n | 46 | MATCH | direct |
| manuscript:297 | 2.91 | los_angeles/letter_v3.json#/decomposition/event7\|giss_jun/rr | 2.91 | MATCH | direct |
| manuscript:297 | 1.94 | los_angeles/letter_v3.json#/decomposition/event7\|giss_jun/ci/0 | 1.94 | MATCH | direct |
| manuscript:297 | 4.36 | los_angeles/letter_v3.json#/decomposition/event7\|giss_jun/ci/1 | 4.36 | MATCH | direct |
| manuscript:297 | 46 | los_angeles/letter_v3.json#/decomposition/event7\|giss_jun/n | 46 | MATCH | direct |
| manuscript:298 | 1.72 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/rr | 1.72 | MATCH | direct |
| manuscript:298 | 1.32 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/ci/0 | 1.32 | MATCH | direct |
| manuscript:298 | 2.24 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/ci/1 | 2.24 | MATCH | direct |
| manuscript:298 | 46 | los_angeles/letter_v3.json#/decomposition/storm7\|giss_jun/n | 46 | MATCH | direct |
| manuscript:299 | 1.19 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/rr | 1.19 | MATCH | direct |
| manuscript:299 | 0.58 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/0 | 0.58 | MATCH | direct |
| manuscript:299 | 2.42 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/ci/1 | 2.42 | MATCH | direct |
| manuscript:299 | 46 | los_angeles/letter_v3.json#/decomposition/surge7\|giss_jun + level/n | 46 | MATCH | direct |
| manuscript:300 | 3.63 | los_angeles/letter_v3.json#/decomposition/surge6\|giss_jun/rr | 3.63 | MATCH | direct |
| manuscript:300 | 2.17 | los_angeles/letter_v3.json#/decomposition/surge6\|giss_jun/ci/0 | 2.17 | MATCH | direct |
| manuscript:300 | 6.10 | los_angeles/letter_v3.json#/decomposition/surge6\|giss_jun/ci/1 | 6.10 | MATCH | direct |
| manuscript:300 | 46 | los_angeles/letter_v3.json#/decomposition/surge6\|giss_jun/n | 46 | MATCH | direct |
| manuscript:301 | 3.26 | los_angeles/letter_v3.json#/decomposition/surge7\|ersst_jun/rr | 3.26 | MATCH | direct |
| manuscript:301 | 1.98 | los_angeles/letter_v3.json#/decomposition/surge7\|ersst_jun/ci/0 | 1.98 | MATCH | direct |
| manuscript:301 | 5.36 | los_angeles/letter_v3.json#/decomposition/surge7\|ersst_jun/ci/1 | 5.36 | MATCH | direct |
| manuscript:302 | 2.82 | los_angeles/letter_v3.json#/decomposition/surge7\|oni_jas/rr | 2.82 | MATCH | direct |
| manuscript:302 | 1.98 | los_angeles/letter_v3.json#/decomposition/surge7\|oni_jas/ci/0 | 1.98 | MATCH | direct |
| manuscript:302 | 4.02 | los_angeles/letter_v3.json#/decomposition/surge7\|oni_jas/ci/1 | 4.02 | MATCH | direct |
| manuscript:303 | 0.104 | los_angeles/letter_v3b.json#/thresholds/0/thr_m | 0.104 | MATCH | direct |
| manuscript:303 | 3.19 | los_angeles/letter_v3b.json#/thresholds/0/rr | 3.19 | MATCH | direct |
| manuscript:303 | 2.05 | los_angeles/letter_v3b.json#/thresholds/0/ci/0 | 2.05 | MATCH | direct |
| manuscript:303 | 4.96 | los_angeles/letter_v3b.json#/thresholds/0/ci/1 | 4.96 | MATCH | direct |
| manuscript:303 | 7.3 | los_angeles/letter_v3b.json#/thresholds/0/mean | 7.3 | MATCH | direct |
| manuscript:303 | +0.36 | los_angeles/letter_v3b.json#/thresholds/0/loo_skill | 0.36 | MATCH | direct |
| manuscript:304 | 0.147 | los_angeles/letter_v3b.json#/thresholds/2/thr_m | 0.147 | MATCH | direct |
| manuscript:304 | 5.47 | los_angeles/letter_v3b.json#/thresholds/2/rr | 5.47 | MATCH | direct |
| manuscript:304 | 2.91 | los_angeles/letter_v3b.json#/thresholds/2/ci/0 | 2.91 | MATCH | direct |
| manuscript:304 | 10.28 | los_angeles/letter_v3b.json#/thresholds/2/ci/1 | 10.28 | MATCH | direct |
| manuscript:304 | 2.5 | los_angeles/letter_v3b.json#/thresholds/2/mean | 2.5 | MATCH | direct |
| manuscript:304 | +0.41 | los_angeles/letter_v3b.json#/thresholds/2/loo_skill | 0.41 | MATCH | direct |
| manuscript:305 | 4.40 | los_angeles/letter_v4.json#/causal/rr | 4.40 | MATCH | direct |
| manuscript:305 | 2.35 | los_angeles/letter_v4.json#/causal/ci/0 | 2.35 | MATCH | direct |
| manuscript:305 | 8.24 | los_angeles/letter_v4.json#/causal/ci/1 | 8.24 | MATCH | direct |
| manuscript:305 | 46 | los_angeles/letter_v4.json#/causal/n | 46 | MATCH | direct |
| manuscript:305 | +0.32 | los_angeles/letter_v4.json#/causal/loo_skill | 0.32 | MATCH | direct |
| manuscript:306 | 1 | design_metadata.json#/1313/value | 1 | MATCH | source declaration |
| manuscript:306 | 1982 | design_metadata.json#/1314/value | 1982 | MATCH | source declaration |
| manuscript:306 | 1987 | design_metadata.json#/1315/value | 1987 | MATCH | source declaration |
| manuscript:306 | 1997 | design_metadata.json#/1316/value | 1997 | MATCH | source declaration |
| manuscript:306 | 3.89 | los_angeles/letter_v3b.json#/drop_strong_el_nino/rr | 3.89 | MATCH | direct |
| manuscript:306 | 2.13 | los_angeles/letter_v3b.json#/drop_strong_el_nino/ci/0 | 2.13 | MATCH | direct |
| manuscript:306 | 7.12 | los_angeles/letter_v3b.json#/drop_strong_el_nino/ci/1 | 7.12 | MATCH | direct |
| manuscript:306 | 43 | los_angeles/letter_v3b.json#/drop_strong_el_nino/n | 43 | MATCH | direct |
| manuscript:307 | -1 | design_metadata.json#/1321/value | -1 | MATCH | source declaration |
| manuscript:307 | 3.51 | los_angeles/letter_v3b.json#/drop_strong_la_nina/rr | 3.51 | MATCH | direct |
| manuscript:307 | 2.02 | los_angeles/letter_v3b.json#/drop_strong_la_nina/ci/0 | 2.02 | MATCH | direct |
| manuscript:307 | 6.08 | los_angeles/letter_v3b.json#/drop_strong_la_nina/ci/1 | 6.08 | MATCH | direct |
| manuscript:307 | 43 | los_angeles/letter_v3b.json#/drop_strong_la_nina/n | 43 | MATCH | direct |
| manuscript:308 | 3.46 | los_angeles/letter_v3b.json#/drop_one_rr_range/0 | 3.46 | MATCH | direct |
| manuscript:308 | 4.19 | los_angeles/letter_v3b.json#/drop_one_rr_range/1 | 4.19 | MATCH | direct |
| manuscript:309 | 3.56 | los_angeles/letter_v3b.json#/drop_episode/0/rr | 3.56 | MATCH | direct |
| manuscript:309 | 4.35 | los_angeles/letter_v3b.json#/drop_episode/1/rr | 4.35 | MATCH | direct |
| manuscript:309 | 3.25 | los_angeles/letter_v3b.json#/drop_episode/2/rr | 3.25 | MATCH | direct |
| manuscript:309 | 1982 | los_angeles/letter_v3b.json#/drop_episode/0/episode | 1982 | MATCH | direct |
| manuscript:309 | 1987 | los_angeles/letter_v3b.json#/drop_episode/1/episode | 1987 | MATCH | direct |
| manuscript:309 | 1997 | los_angeles/letter_v3b.json#/drop_episode/2/episode | 1997 | MATCH | direct |
| manuscript:310 | +0.37 | los_angeles/letter_v3b.json#/loo_fixed_june/skill | 0.37 | MATCH | direct |
| manuscript:310 | 4.10 | los_angeles/letter_v3b.json#/loo_fixed_june/mae | 4.10 | MATCH | direct |
| manuscript:310 | 5.41 | los_angeles/letter_v3b.json#/loo_fixed_june/mae_trend | 5.41 | MATCH | direct |
| manuscript:311 | +0.37 | los_angeles/letter_v3b.json#/nested_apr_oct/skill | 0.37 | MATCH | direct |
| manuscript:311 | 44 | los_angeles/letter_v3b.json#/nested_apr_oct/chosen/10 | 44 | MATCH | direct |
| manuscript:311 | 2 | los_angeles/letter_v3b.json#/nested_apr_oct/chosen/7 | 2 | MATCH | direct |
| manuscript:311 | 1982 | letter_v7c_checks.json#/los_angeles/nested/non_october_folds/0/held_out | 1982 | MATCH | direct |
| manuscript:311 | 1987 | letter_v7c_checks.json#/los_angeles/nested/non_october_folds/1/held_out | 1987 | MATCH | direct |
| manuscript:312 | +0.37 | los_angeles/letter_v3b.json#/nested_apr_jun/skill | 0.37 | MATCH | direct |
| manuscript:312 | 4.10 | los_angeles/letter_v3b.json#/nested_apr_jun/mae | 4.10 | MATCH | direct |
| manuscript:312 | 5.41 | los_angeles/letter_v3b.json#/nested_apr_jun/mae_trend | 5.41 | MATCH | direct |
| manuscript:313 | 3.71 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/rr | 3.71 | MATCH | direct |
| manuscript:313 | 0.97 | los_angeles/letter_v3.json#/nb_surge7_giss_jun/alpha | 0.97 | MATCH | direct |
| manuscript:313 | 80 | design_metadata.json#/1347/value | 80 | MATCH | source declaration |
| manuscript:313 | 89 | paper_derived.json#/la_loo_coverage_percent | 89 | MATCH | direct |
| manuscript:314 | 1981 | design_metadata.json#/1349/value | 1981 | MATCH | source declaration |
| manuscript:314 | 1994 | design_metadata.json#/1350/value | 1994 | MATCH | source declaration |
| manuscript:314 | 0.126 | letter_v7_review.json#/los_angeles/D/1981_1994/thr_m | 0.126 | MATCH | direct |
| manuscript:314 | 3.67 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/rr | 3.67 | MATCH | direct |
| manuscript:314 | 2.19 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/ci/0 | 2.19 | MATCH | direct |
| manuscript:314 | 6.13 | letter_v7_review.json#/los_angeles/D/1981_1994/rr/ci/1 | 6.13 | MATCH | direct |
| manuscript:314 | 1.49 | letter_v7_review.json#/los_angeles/D/1981_1994/gain | 1.49 | MATCH | direct |
| manuscript:314 | 0.57 | letter_v7_review.json#/los_angeles/D/1981_1994/ci/0 | 0.57 | MATCH | direct |
| manuscript:314 | 2.47 | letter_v7_review.json#/los_angeles/D/1981_1994/ci/1 | 2.47 | MATCH | direct |
| manuscript:320 | 1981 | design_metadata.json#/1358/value | 1981 | MATCH | source declaration |
| manuscript:320 | 2010 | design_metadata.json#/1359/value | 2010 | MATCH | source declaration |
| manuscript:320 | 0.30 | design_metadata.json#/1360/value | 0.30 | MATCH | source declaration |
| manuscript:320 | 0.30 | design_metadata.json#/1361/value | 0.30 | MATCH | source declaration |
| manuscript:320 | 95 | design_metadata.json#/1362/value | 95 | MATCH | source declaration |
| manuscript:320 | 1997 | design_metadata.json#/1363/value | 1997 | MATCH | source declaration |
| manuscript:320 | 98 | design_metadata.json#/1364/value | 98 | MATCH | source declaration |
| manuscript:320 | 1998 | design_metadata.json#/1365/value | 1998 | MATCH | source declaration |
| manuscript:320 | 15 | design_metadata.json#/1366/value | 15 | MATCH | source declaration |
| manuscript:320 | 2010 | design_metadata.json#/1367/value | 2010 | MATCH | source declaration |
| manuscript:324 | 1997 | design_metadata.json#/1368/value | 1997 | MATCH | source declaration |
| manuscript:324 | 98 | design_metadata.json#/1369/value | 98 | MATCH | source declaration |
| manuscript:326 | 0.300 | robust_gauges_v2.json#/gauges/the_battery/matched/threshold_m | 0.300 | MATCH | direct |
| manuscript:326 | 42 | robust_gauges_v2.json#/gauges/the_battery/matched/n_winters | 42 | MATCH | direct |
| manuscript:326 | 10.4 | robust_gauges_v2.json#/gauges/the_battery/matched/mean_days | 10.4 | MATCH | direct |
| manuscript:326 | 1.67 | robust_gauges_v2.json#/gauges/the_battery/matched/nino34_june/rr | 1.67 | MATCH | direct |
| manuscript:326 | 1.32 | robust_gauges_v2.json#/gauges/the_battery/matched/nino34_june/ci/0 | 1.32 | MATCH | direct |
| manuscript:326 | 2.12 | robust_gauges_v2.json#/gauges/the_battery/matched/nino34_june/ci/1 | 2.12 | MATCH | direct |
| manuscript:326 | +0.30 | robust_gauges_v2.json#/gauges/the_battery/matched/nino34_june/loo_skill | 0.30 | MATCH | direct |
| manuscript:327 | 0.30 | design_metadata.json#/1377/value | 0.30 | MATCH | source declaration |
| manuscript:327 | 0.300 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:327 | 42 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/n_winters | 42 | MATCH | direct |
| manuscript:327 | 10.4 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/mean_days | 10.4 | MATCH | direct |
| manuscript:327 | 1.67 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/nino34_june/rr | 1.67 | MATCH | direct |
| manuscript:327 | 1.32 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/nino34_june/ci/0 | 1.32 | MATCH | direct |
| manuscript:327 | 2.12 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/nino34_june/ci/1 | 2.12 | MATCH | direct |
| manuscript:327 | +0.30 | robust_gauges_v2.json#/gauges/the_battery/fixed_0.30/nino34_june/loo_skill | 0.30 | MATCH | direct |
| manuscript:328 | 0.311 | robust_gauges_v2.json#/gauges/sandy_hook/matched/threshold_m | 0.311 | MATCH | direct |
| manuscript:328 | 39 | robust_gauges_v2.json#/gauges/sandy_hook/matched/n_winters | 39 | MATCH | direct |
| manuscript:328 | 10.4 | robust_gauges_v2.json#/gauges/sandy_hook/matched/mean_days | 10.4 | MATCH | direct |
| manuscript:328 | 1.64 | robust_gauges_v2.json#/gauges/sandy_hook/matched/nino34_june/rr | 1.64 | MATCH | direct |
| manuscript:328 | 1.33 | robust_gauges_v2.json#/gauges/sandy_hook/matched/nino34_june/ci/0 | 1.33 | MATCH | direct |
| manuscript:328 | 2.02 | robust_gauges_v2.json#/gauges/sandy_hook/matched/nino34_june/ci/1 | 2.02 | MATCH | direct |
| manuscript:328 | +0.35 | robust_gauges_v2.json#/gauges/sandy_hook/matched/nino34_june/loo_skill | 0.35 | MATCH | direct |
| manuscript:328 | 24 | robust_gauges_v2.json#/gauges/sandy_hook/matched/w1997 | 24 | MATCH | direct |
| manuscript:329 | 0.30 | design_metadata.json#/1393/value | 0.30 | MATCH | source declaration |
| manuscript:329 | 0.300 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:329 | 39 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/n_winters | 39 | MATCH | direct |
| manuscript:329 | 11.2 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/mean_days | 11.2 | MATCH | direct |
| manuscript:329 | 1.55 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/nino34_june/rr | 1.55 | MATCH | direct |
| manuscript:329 | 1.28 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/nino34_june/ci/0 | 1.28 | MATCH | direct |
| manuscript:329 | 1.88 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/nino34_june/ci/1 | 1.88 | MATCH | direct |
| manuscript:329 | +0.33 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/nino34_june/loo_skill | 0.33 | MATCH | direct |
| manuscript:329 | 24 | robust_gauges_v2.json#/gauges/sandy_hook/fixed_0.30/w1997 | 24 | MATCH | direct |
| manuscript:330 | 0.311 | robust_gauges_v2.json#/gauges/kings_point/matched/threshold_m | 0.311 | MATCH | direct |
| manuscript:330 | 26 | robust_gauges_v2.json#/gauges/kings_point/matched/n_winters | 26 | MATCH | direct |
| manuscript:330 | 10.4 | robust_gauges_v2.json#/gauges/kings_point/matched/mean_days | 10.4 | MATCH | direct |
| manuscript:330 | 1.67 | robust_gauges_v2.json#/gauges/kings_point/matched/nino34_june/rr | 1.67 | MATCH | direct |
| manuscript:330 | 1.15 | robust_gauges_v2.json#/gauges/kings_point/matched/nino34_june/ci/0 | 1.15 | MATCH | direct |
| manuscript:330 | 2.42 | robust_gauges_v2.json#/gauges/kings_point/matched/nino34_june/ci/1 | 2.42 | MATCH | direct |
| manuscript:331 | 0.30 | design_metadata.json#/1408/value | 0.30 | MATCH | source declaration |
| manuscript:331 | 0.300 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:331 | 26 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/n_winters | 26 | MATCH | direct |
| manuscript:331 | 11.5 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/mean_days | 11.5 | MATCH | direct |
| manuscript:331 | 1.58 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/nino34_june/rr | 1.58 | MATCH | direct |
| manuscript:331 | 1.09 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/nino34_june/ci/0 | 1.09 | MATCH | direct |
| manuscript:331 | 2.30 | robust_gauges_v2.json#/gauges/kings_point/fixed_0.30/nino34_june/ci/1 | 2.30 | MATCH | direct |
| manuscript:332 | 0.249 | robust_gauges_v2.json#/gauges/montauk/matched/threshold_m | 0.249 | MATCH | direct |
| manuscript:332 | 31 | robust_gauges_v2.json#/gauges/montauk/matched/n_winters | 31 | MATCH | direct |
| manuscript:332 | 10.3 | robust_gauges_v2.json#/gauges/montauk/matched/mean_days | 10.3 | MATCH | direct |
| manuscript:332 | 1.47 | robust_gauges_v2.json#/gauges/montauk/matched/nino34_june/rr | 1.47 | MATCH | direct |
| manuscript:332 | 1.17 | robust_gauges_v2.json#/gauges/montauk/matched/nino34_june/ci/0 | 1.17 | MATCH | direct |
| manuscript:332 | 1.84 | robust_gauges_v2.json#/gauges/montauk/matched/nino34_june/ci/1 | 1.84 | MATCH | direct |
| manuscript:332 | +0.25 | robust_gauges_v2.json#/gauges/montauk/matched/nino34_june/loo_skill | 0.25 | MATCH | direct |
| manuscript:332 | 19 | robust_gauges_v2.json#/gauges/montauk/matched/w1997 | 19 | MATCH | direct |
| manuscript:333 | 0.30 | design_metadata.json#/1423/value | 0.30 | MATCH | source declaration |
| manuscript:333 | 0.300 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:333 | 31 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/n_winters | 31 | MATCH | direct |
| manuscript:333 | 5.7 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/mean_days | 5.7 | MATCH | direct |
| manuscript:333 | 1.60 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/nino34_june/rr | 1.60 | MATCH | direct |
| manuscript:333 | 1.18 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/nino34_june/ci/0 | 1.18 | MATCH | direct |
| manuscript:333 | 2.16 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/nino34_june/ci/1 | 2.16 | MATCH | direct |
| manuscript:333 | +0.19 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/nino34_june/loo_skill | 0.19 | MATCH | direct |
| manuscript:333 | 11 | robust_gauges_v2.json#/gauges/montauk/fixed_0.30/w1997 | 11 | MATCH | direct |
| manuscript:334 | 0.313 | robust_gauges_v2.json#/gauges/atlantic_city/matched/threshold_m | 0.313 | MATCH | direct |
| manuscript:334 | 42 | robust_gauges_v2.json#/gauges/atlantic_city/matched/n_winters | 42 | MATCH | direct |
| manuscript:334 | 10.9 | robust_gauges_v2.json#/gauges/atlantic_city/matched/mean_days | 10.9 | MATCH | direct |
| manuscript:334 | 1.39 | robust_gauges_v2.json#/gauges/atlantic_city/matched/nino34_june/rr | 1.39 | MATCH | direct |
| manuscript:334 | 1.14 | robust_gauges_v2.json#/gauges/atlantic_city/matched/nino34_june/ci/0 | 1.14 | MATCH | direct |
| manuscript:334 | 1.70 | robust_gauges_v2.json#/gauges/atlantic_city/matched/nino34_june/ci/1 | 1.70 | MATCH | direct |
| manuscript:334 | +0.18 | robust_gauges_v2.json#/gauges/atlantic_city/matched/nino34_june/loo_skill | 0.18 | MATCH | direct |
| manuscript:334 | 21 | robust_gauges_v2.json#/gauges/atlantic_city/matched/w1997 | 21 | MATCH | direct |
| manuscript:335 | 0.30 | design_metadata.json#/1440/value | 0.30 | MATCH | source declaration |
| manuscript:335 | 0.300 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:335 | 42 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/n_winters | 42 | MATCH | direct |
| manuscript:335 | 12.3 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/mean_days | 12.3 | MATCH | direct |
| manuscript:335 | 1.40 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/nino34_june/rr | 1.40 | MATCH | direct |
| manuscript:335 | 1.18 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/nino34_june/ci/0 | 1.18 | MATCH | direct |
| manuscript:335 | 1.67 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/nino34_june/ci/1 | 1.67 | MATCH | direct |
| manuscript:335 | +0.24 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/nino34_june/loo_skill | 0.24 | MATCH | direct |
| manuscript:335 | 23 | robust_gauges_v2.json#/gauges/atlantic_city/fixed_0.30/w1997 | 23 | MATCH | direct |
| manuscript:336 | 0.240 | robust_gauges_v2.json#/gauges/boston/matched/threshold_m | 0.240 | MATCH | direct |
| manuscript:336 | 45 | robust_gauges_v2.json#/gauges/boston/matched/n_winters | 45 | MATCH | direct |
| manuscript:336 | 10.8 | robust_gauges_v2.json#/gauges/boston/matched/mean_days | 10.8 | MATCH | direct |
| manuscript:336 | 1.42 | robust_gauges_v2.json#/gauges/boston/matched/nino34_june/rr | 1.42 | MATCH | direct |
| manuscript:336 | 1.21 | robust_gauges_v2.json#/gauges/boston/matched/nino34_june/ci/0 | 1.21 | MATCH | direct |
| manuscript:336 | 1.67 | robust_gauges_v2.json#/gauges/boston/matched/nino34_june/ci/1 | 1.67 | MATCH | direct |
| manuscript:336 | +0.26 | robust_gauges_v2.json#/gauges/boston/matched/nino34_june/loo_skill | 0.26 | MATCH | direct |
| manuscript:336 | 21 | robust_gauges_v2.json#/gauges/boston/matched/w1997 | 21 | MATCH | direct |
| manuscript:337 | 0.30 | design_metadata.json#/1457/value | 0.30 | MATCH | source declaration |
| manuscript:337 | 0.300 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:337 | 45 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/n_winters | 45 | MATCH | direct |
| manuscript:337 | 5.7 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/mean_days | 5.7 | MATCH | direct |
| manuscript:337 | 1.51 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/nino34_june/rr | 1.51 | MATCH | direct |
| manuscript:337 | 1.18 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/nino34_june/ci/0 | 1.18 | MATCH | direct |
| manuscript:337 | 1.92 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/nino34_june/ci/1 | 1.92 | MATCH | direct |
| manuscript:337 | +0.15 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/nino34_june/loo_skill | 0.15 | MATCH | direct |
| manuscript:337 | 10 | robust_gauges_v2.json#/gauges/boston/fixed_0.30/w1997 | 10 | MATCH | direct |
| manuscript:338 | 0.335 | robust_gauges_v2.json#/gauges/sewells_point/matched/threshold_m | 0.335 | MATCH | direct |
| manuscript:338 | 46 | robust_gauges_v2.json#/gauges/sewells_point/matched/n_winters | 46 | MATCH | direct |
| manuscript:338 | 8.6 | robust_gauges_v2.json#/gauges/sewells_point/matched/mean_days | 8.6 | MATCH | direct |
| manuscript:338 | 1.58 | robust_gauges_v2.json#/gauges/sewells_point/matched/nino34_june/rr | 1.58 | MATCH | direct |
| manuscript:338 | 1.30 | robust_gauges_v2.json#/gauges/sewells_point/matched/nino34_june/ci/0 | 1.30 | MATCH | direct |
| manuscript:338 | 1.93 | robust_gauges_v2.json#/gauges/sewells_point/matched/nino34_june/ci/1 | 1.93 | MATCH | direct |
| manuscript:338 | +0.29 | robust_gauges_v2.json#/gauges/sewells_point/matched/nino34_june/loo_skill | 0.29 | MATCH | direct |
| manuscript:338 | 21 | robust_gauges_v2.json#/gauges/sewells_point/matched/w1997 | 21 | MATCH | direct |
| manuscript:339 | 0.30 | design_metadata.json#/1474/value | 0.30 | MATCH | source declaration |
| manuscript:339 | 0.300 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/threshold_m | 0.300 | MATCH | direct |
| manuscript:339 | 46 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/n_winters | 46 | MATCH | direct |
| manuscript:339 | 11.1 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/mean_days | 11.1 | MATCH | direct |
| manuscript:339 | 1.52 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/nino34_june/rr | 1.52 | MATCH | direct |
| manuscript:339 | 1.25 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/nino34_june/ci/0 | 1.25 | MATCH | direct |
| manuscript:339 | 1.84 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/nino34_june/ci/1 | 1.84 | MATCH | direct |
| manuscript:339 | +0.25 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/nino34_june/loo_skill | 0.25 | MATCH | direct |
| manuscript:339 | 25 | robust_gauges_v2.json#/gauges/sewells_point/fixed_0.30/w1997 | 25 | MATCH | direct |
| supplement:18 | 4 | design_metadata.json#/1483/value | 4 | MATCH | source declaration |
| supplement:21 | 1981 | design_metadata.json#/1484/value | 1981 | MATCH | source declaration |
| supplement:21 | 2009 | design_metadata.json#/1485/value | 2009 | MATCH | source declaration |
| supplement:21 | 10 | design_metadata.json#/1486/value | 10 | MATCH | source declaration |
| supplement:21 | 2010 | design_metadata.json#/1487/value | 2010 | MATCH | source declaration |
| supplement:21 | 2025 | design_metadata.json#/1488/value | 2025 | MATCH | source declaration |
| supplement:21 | 1998 | design_metadata.json#/1489/value | 1998 | MATCH | source declaration |
| supplement:45 | 50 | design_metadata.json#/1490/value | 50 | MATCH | source declaration |
| supplement:48 | 85 | design_metadata.json#/1491/value | 85 | MATCH | source declaration |
| supplement:56 | 50 | design_metadata.json#/1492/value | 50 | MATCH | source declaration |
| supplement:56 | 165 | design_metadata.json#/1493/value | 165 | MATCH | source declaration |
| supplement:64 | 15 | design_metadata.json#/1494/value | 15 | MATCH | source declaration |
| supplement:80 | 50 | design_metadata.json#/1495/value | 50 | MATCH | source declaration |
| supplement:80 | 165 | design_metadata.json#/1496/value | 165 | MATCH | source declaration |
| supplement:90 | 85 | design_metadata.json#/1497/value | 85 | MATCH | source declaration |
| supplement:92 | 50 | design_metadata.json#/1498/value | 50 | MATCH | source declaration |
| manuscript:190 | 8 | new_york/letter_v3.json#/early_season/surge_causal/hist_greater_2026 | 8 | MATCH | direct |
| manuscript:190 | 2 | new_york/letter_v3.json#/early_season/surge_causal/hist_equal_2026 | 2 | MATCH | direct |
| manuscript:83 | 0 | design_metadata.json#/1501/value | 0 | MATCH | source declaration |
| manuscript:83 | 1 | design_metadata.json#/1502/value | 1 | MATCH | source declaration |
| manuscript:83 | 2000 | design_metadata.json#/1503/value | 2000 | MATCH | source declaration |
| manuscript:83 | 2 | design_metadata.json#/1504/value | 2 | MATCH | source declaration |
| manuscript:93 | 2026 | design_metadata.json#/1505/value | 2026 | MATCH | source declaration |
| manuscript:93 | 27 | design_metadata.json#/1506/value | 27 | MATCH | source declaration |
| manuscript:100 | 2000 | design_metadata.json#/1507/value | 2000 | MATCH | source declaration |
| manuscript:100 | 10 | design_metadata.json#/1508/value | 10 | MATCH | source declaration |
| manuscript:100 | -6 | design_metadata.json#/1509/value | -6 | MATCH | source declaration |
| manuscript:100 | 10 | design_metadata.json#/1510/value | 10 | MATCH | source declaration |
| manuscript:100 | -6 | design_metadata.json#/1511/value | -6 | MATCH | source declaration |
| manuscript:151 | 28 | new_york/letter_v3.json#/hindcast_surge7/giss_jun/n | 28 | MATCH | direct |
| manuscript:151 | 31 | los_angeles/letter_v3.json#/hindcast_surge7/giss_jun/n | 31 | MATCH | direct |
| manuscript:187 | 2026 | design_metadata.json#/1514/value | 2026 | MATCH | source declaration |
| manuscript:187 | 27 | design_metadata.json#/1515/value | 27 | MATCH | source declaration |
