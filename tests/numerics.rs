//! Regression fixtures copied from the archived Python analysis, plus independent toy cases.
use approx::assert_relative_eq;
use rand::SeedableRng;
use seasonal_surge::{bootstrap, glm, maps, multiple_testing, negbin, rps, stats};
fn fixture() -> (Vec<Vec<f64>>, Vec<f64>) {
    let mut csv = csv::Reader::from_reader(include_bytes!("fixtures/ny_main.csv").as_slice());
    let mut x = vec![];
    let mut y = vec![];
    for r in csv.records() {
        let r = r.unwrap();
        y.push(r[1].parse().unwrap());
        x.push(vec![1., r[2].parse().unwrap(), r[3].parse().unwrap()]);
    }
    (x, y)
}
#[test]
fn poisson_and_quasi_against_python() {
    let (x, y) = fixture();
    let q = glm::poisson(&x, &y, true, None).unwrap();
    let p = glm::poisson(&x, &y, false, None).unwrap();
    assert_relative_eq!(q.beta[2].exp(), 1.67262745704648, max_relative = 1e-8);
    assert_relative_eq!(q.dispersion, 2.1402643806642754, max_relative = 1e-8);
    let (_, pv, ci) = q.coefficient(2);
    assert_relative_eq!(ci[0].exp(), 1.318704558283647, max_relative = 1e-8);
    assert_relative_eq!(ci[1].exp(), 2.121538590650725, max_relative = 1e-8);
    assert_relative_eq!(pv, 2.2287298813209326e-5, max_relative = 1e-7);
    for j in 0..3 {
        assert_relative_eq!(q.beta[j], p.beta[j], epsilon = 1e-10);
        assert_relative_eq!(q.cov[(j, j)], q.dispersion * p.cov[(j, j)], epsilon = 1e-10);
    }
}
#[test]
fn nb2_against_python() {
    let (x, y) = fixture();
    let f = negbin::fit(&x, &y).unwrap();
    assert_relative_eq!(f.beta[2].exp(), 1.6761794677268083, max_relative = 5e-6);
    assert_relative_eq!(f.alpha, 0.09443128305158774, max_relative = 2e-5);
    assert!(f.cov.is_some());
}
#[test]
fn nb_cdf_and_fixed_terciles_against_scipy() {
    // scipy.stats.nbinom.ppf/cdf at r=1/alpha, p=r/(r+mu), including r=1,000,000.
    for (mu, alpha, bounds, upper_cdf) in [
        (0.1, 1e-6, [0, 0], 0.9048374226005418),
        (10., 1e-6, [9, 11], 0.6967755776325468),
        (1000., 1e-6, [986, 1013], 0.6667678982116404),
        (10., 0.1, [8, 11], 0.6681880950927734),
        (3., 1., [1, 3], 0.68359375),
        (30., 0.5, [17, 34], 0.66699951392912),
    ] {
        assert_eq!(negbin::tercile_bounds(mu, alpha).unwrap(), bounds);
        assert_relative_eq!(
            negbin::cdf(bounds[1], mu, alpha).unwrap(),
            upper_cdf,
            epsilon = 1e-10
        );
        for (k, probability) in bounds.into_iter().zip([1. / 3., 2. / 3.]) {
            assert!(negbin::cdf(k, mu, alpha).unwrap() >= probability);
            if k > 0 {
                assert!(negbin::cdf(k - 1, mu, alpha).unwrap() < probability);
            }
        }
    }
    assert_eq!(negbin::tercile_bounds(0., 0.).unwrap(), [0, 0]);
    assert_eq!(negbin::tercile_bounds(10., 1e-12).unwrap(), [9, 11]);
}
#[test]
fn boundary_draws_use_poisson_uncertainty_independent_of_nb_hessian() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/nb_natural_hessian.json")).unwrap();
    let case = &fixture["cases"][0];
    let x: Vec<Vec<f64>> = serde_json::from_value(case["x"].clone()).unwrap();
    let y: Vec<f64> = serde_json::from_value(case["y"].clone()).unwrap();
    let fit = negbin::fit(&x, &y).unwrap();
    let poisson = glm::poisson(&x, &y, false, None).unwrap();
    assert!(fit.is_boundary());
    assert!(!fit.uses_plugin());
    let row = &x[0];
    let mut rng = rand_pcg::Pcg64::seed_from_u64(20261214);
    let (counts, means, plugin) = fit.draws(&mut rng, row, 20_000, None);
    assert!(!plugin);

    // A different tiny NB alpha and unusable NB covariance must produce identical draws.
    let mut changed = fit.clone();
    changed.alpha *= 0.5;
    changed.beta.fill(100.);
    changed.cov = None;
    let mut rng = rand_pcg::Pcg64::seed_from_u64(20261214);
    let (other_counts, other_means, plugin) = changed.draws(&mut rng, row, 20_000, None);
    assert!(!plugin);
    assert_eq!(counts, other_counts);
    assert_eq!(means, other_means);

    // Log means must retain the Poisson coefficient variance, rather than a point estimate.
    let log_means: Vec<_> = means.iter().map(|v| v.ln()).collect();
    let row = nalgebra::DVector::from_column_slice(row);
    let expected_mean = row.dot(&poisson.beta);
    let expected_variance = (row.transpose() * &poisson.cov * &row)[(0, 0)];
    let se = (expected_variance / log_means.len() as f64).sqrt();
    assert!((stats::mean(&log_means) - expected_mean).abs() < 6. * se);
    assert_relative_eq!(
        stats::sd(&log_means).powi(2),
        expected_variance,
        max_relative = 0.06
    );

    // Equality at the threshold is interior; only then can bad NB covariance cause fallback.
    changed.alpha = negbin::ALPHA_MIN;
    assert!(!changed.is_boundary());
    assert!(changed.uses_plugin());
    changed.alpha = negbin::ALPHA_MIN * (1. - f64::EPSILON);
    assert!(changed.is_boundary());
    assert!(!changed.uses_plugin());
}
#[test]
fn rolling_even_center_nan_edges() {
    // pandas Series([1,2,NaN,4,5,6]).rolling(4,center=True,min_periods=2).mean()
    let x = [1., 2., f64::NAN, 4., 5., 6.];
    let expected = [1.5, 1.5, 7. / 3., 11. / 3., 5., 5.];
    for (a, b) in stats::rolling(&x, 4, 2, true).iter().zip(expected) {
        assert_relative_eq!(*a, b, epsilon = 1e-14);
    }
    assert!(stats::rolling(&x, 4, 3, true)[0].is_nan());
    let tail = stats::rolling(&x, 3, 2, false);
    assert_relative_eq!(tail[4], 4.5, epsilon = 1e-14);
}
#[test]
fn rolling_reference_daily_means() {
    // First four Battery daily means from ntr_hourly.csv (1980-01-01 onward).
    let x = [
        0.09591666666666666,
        0.10958333333333332,
        0.05354166666666666,
        -0.06704166666666668,
    ];
    let r = stats::rolling(&x, 2, 1, true);
    assert_relative_eq!(r[0], 0.09591666666666666, epsilon = 1e-14);
    assert_relative_eq!(r[1], 0.10275, epsilon = 1e-14);
    assert_relative_eq!(r[2], 0.0815625, epsilon = 1e-14);
}
#[test]
fn bh_step_up() {
    assert_eq!(
        multiple_testing::bh(&[0.001, 0.02, 0.04, 0.9], 0.05),
        vec![true, true, false, false]
    );
    assert_eq!(
        multiple_testing::bh(&[0.04, 0.03, 0.02], 0.05),
        vec![true, true, true]
    );
    assert!(multiple_testing::bh(&[], 0.05).is_empty());
}
#[test]
fn rps_toy() {
    assert_relative_eq!(rps::unit(&[0., 1., 2., 3.], 2.), 0.375, epsilon = 1e-14);
    assert_relative_eq!(
        rps::tercile(&[0., 1., 2., 3.], [1, 2], 2.),
        0.3125,
        epsilon = 1e-14
    );
    assert_eq!(rps::unit(&[3.; 4], 3.), 0.);
}
#[test]
fn circular_blocks_wrap_and_repeat() {
    let mut a = rand_pcg::Pcg64::seed_from_u64(20261214);
    let mut b = a.clone();
    let x = bootstrap::circular_indices(&mut a, 17, 3);
    assert_eq!(x, bootstrap::circular_indices(&mut b, 17, 3));
    for block in x.chunks(3) {
        for pair in block.windows(2) {
            assert_eq!(pair[1], (pair[0] + 1) % 17);
        }
    }
    let mut wrapped = false;
    for _ in 0..30 {
        let v = bootstrap::circular_indices(&mut a, 3, 3);
        wrapped |= v.windows(2).any(|p| p == [2, 0]);
    }
    assert!(wrapped);
}
#[test]
fn marching_squares_linear_field() {
    let s = maps::contours(&[0., 1.], &[0., 1.], &[0., 1., 0., 1.], 0.5);
    assert_eq!(s.len(), 1);
    assert_relative_eq!(s[0].0 .0, 0.5);
    assert_relative_eq!(s[0].1 .0, 0.5);
}

#[test]
fn packed_grid_cosine_matches_numpy_float32() {
    // Float32 weights copied from np.cos(np.deg2rad(lat)) on the archived GISTEMP grid.
    for (latitude, expected) in [
        (17_f32, 0.9563047_f32),
        (39., 0.777146),
        (47., 0.6819983),
        (51., 0.6293204),
        (53., 0.601815),
        (67., 0.39073122),
    ] {
        assert_eq!(
            seasonal_surge::predictors::numpy_latitude_weight(latitude),
            expected
        );
        assert_eq!(
            seasonal_surge::predictors::numpy_latitude_weight(-latitude),
            expected
        );
    }
}

#[test]
fn natural_nb_hessian_against_independent_python_evaluation() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/nb_natural_hessian.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let x: Vec<Vec<f64>> = serde_json::from_value(case["x"].clone()).unwrap();
        let y: Vec<f64> = serde_json::from_value(case["y"].clone()).unwrap();
        let beta: Vec<f64> = serde_json::from_value(case["beta"].clone()).unwrap();
        let h = negbin::natural_information(&x, &y, &beta, case["alpha"].as_f64().unwrap());
        for i in 0..h.nrows() {
            for j in 0..h.ncols() {
                let expected = case["python_information"][i][j].as_f64().unwrap();
                if i == h.nrows() - 1 && j == i {
                    // This entry amplifies scalar rounding by alpha^-4; its sign and
                    // the resulting minimum eigenvalue reproduce the historical diagnostics.
                    assert_eq!(h[(i, j)] > 0., expected > 0.);
                } else {
                    assert_relative_eq!(h[(i, j)], expected, max_relative = 1e-6, epsilon = 1e-7);
                }
            }
        }
        let eigenvalue = h.symmetric_eigen().eigenvalues.min();
        assert_relative_eq!(
            eigenvalue,
            case["python_min_eigenvalue"].as_f64().unwrap(),
            max_relative = 1e-6,
            epsilon = 1e-7
        );
        assert_eq!(
            eigenvalue > 0.,
            case["python_covariance_available"].as_bool().unwrap()
        );
    }
}

#[test]
fn frozen_live_requests_match_access_log() {
    let entries = seasonal_surge::fetch::manifest();
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(include_bytes!("../data/raw/live/ACCESS_LOG.tsv").as_slice());
    for row in reader.records() {
        let row = row.unwrap();
        let entry = entries
            .iter()
            .find(|e| e.path == format!("live/{}", &row[0]))
            .unwrap();
        assert_eq!(entry.url, row[2]);
    }
}

#[test]
fn downloaded_ersst_uses_pooled_baseline() {
    let path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/data/raw/live/ersst5.nino.mth.91-20.ascii"
    ));
    let monthly = seasonal_surge::predictors::ersst_pooled(path).unwrap();
    // Archived June values from letter_v3_seasons.csv; monthly-climatology scaling differs.
    for (year, expected) in [
        (1980, 0.2962404451395637),
        (1982, 0.6493382131693387),
        (1997, 1.2672593072214449),
        (2025, -0.0127201018864893),
    ] {
        assert_relative_eq!(monthly[&(year * 12 + 5)], expected, epsilon = 1e-14);
    }
}
