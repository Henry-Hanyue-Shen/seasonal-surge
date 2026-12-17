//! Poisson and quasi-Poisson regression, ordinary least squares, and deviance.
use anyhow::{bail, Result};
use nalgebra::{DMatrix, DVector};
use serde_json::{json, Value};
use statrs::distribution::{ContinuousCDF, Normal, StudentsT};
/// Fitted coefficients, covariance, dispersion, residual sum and fitted values.
#[derive(Clone, Debug)]
pub struct Fit {
    pub beta: DVector<f64>,
    pub cov: DMatrix<f64>,
    pub dispersion: f64,
    pub deviance: f64,
    pub fitted: Vec<f64>,
    pub n: usize,
    pub df: usize,
    pub r2: f64,
    pub student: bool,
}
impl Fit {
    /// Conditional mean at a design row, including its intercept.
    pub fn predict(&self, x: &[f64]) -> f64 {
        let eta = self.beta.iter().zip(x).map(|(a, b)| a * b).sum::<f64>();
        if self.student {
            eta
        } else {
            eta.exp()
        }
    }
    /// Coefficient, two-sided p-value and 95% Wald interval; OLS uses Student t.
    pub fn coefficient(&self, j: usize) -> (f64, f64, [f64; 2]) {
        let b = self.beta[j];
        let se = self.cov[(j, j)].sqrt();
        let (z, p) = if self.student {
            let d = StudentsT::new(0., 1., self.df as f64).unwrap();
            (d.inverse_cdf(0.975), 2. * d.sf((b / se).abs()))
        } else {
            let d = Normal::new(0., 1.).unwrap();
            (1.959963984540054, 2. * d.sf((b / se).abs()))
        };
        (b, p, [b - z * se, b + z * se])
    }
    /// Rate ratio exp(beta), exponentiated 95% interval and Pearson dispersion.
    pub fn rr(&self, j: usize) -> Value {
        let (b, p, ci) = self.coefficient(j);
        json!({"rr":b.exp(),"ci":[ci[0].exp(),ci[1].exp()],"p":p,"n":self.n,"dispersion":self.dispersion})
    }
}
/// Poisson deviance 2 Σ[y log(y/μ) − y + μ], with 0 log 0 = 0.
pub fn deviance(y: &[f64], mu: &[f64]) -> f64 {
    2. * y
        .iter()
        .zip(mu)
        .map(|(&y, &mu)| {
            if y > 0. {
                y * (y / mu).ln() - y + mu
            } else {
                mu
            }
        })
        .sum::<f64>()
}
/// Fit a log-link Poisson GLM by iteratively reweighted least squares.
/// Quasi-Poisson scales (X'WX)⁻¹ by Σ(y−μ)²/μ divided by n−p.
pub fn poisson(x: &[Vec<f64>], y: &[f64], quasi: bool, offset: Option<&[f64]>) -> Result<Fit> {
    if x.is_empty() || x.len() != y.len() {
        bail!("empty or inconsistent design")
    }
    let n = y.len();
    let p = x[0].len();
    if n <= p {
        bail!("not enough observations")
    }
    let a = DMatrix::from_fn(n, p, |i, j| x[i][j]);
    let off = offset.map(|v| v.to_vec()).unwrap_or(vec![0.; n]);
    let avg = crate::stats::mean(y);
    let mut eta = DVector::from_iterator(n, y.iter().map(|v| ((v + avg) / 2.).max(1e-12).ln()));
    let mut b = DVector::zeros(p);
    let mut old = f64::INFINITY;
    for _ in 0..100 {
        let mu = eta.map(|v| v.exp());
        let z = DVector::from_fn(n, |i, _| eta[i] + (y[i] - mu[i]) / mu[i] - off[i]);
        let mut xx = DMatrix::zeros(p, p);
        let mut xy = DVector::zeros(p);
        for i in 0..n {
            for j in 0..p {
                xy[j] += x[i][j] * mu[i] * z[i];
                for k in 0..p {
                    xx[(j, k)] += x[i][j] * mu[i] * x[i][k];
                }
            }
        }
        b = xx
            .clone()
            .lu()
            .solve(&xy)
            .ok_or_else(|| anyhow::anyhow!("singular Poisson design"))?;
        eta = &a * &b + DVector::from_column_slice(&off);
        let fitted: Vec<_> = eta.iter().map(|v| v.exp()).collect();
        let d = deviance(y, &fitted);
        if !d.is_finite() {
            bail!("nonfinite Poisson fit")
        }
        if (old - d).abs() < 1e-11 {
            break;
        }
        old = d;
    }
    let mu: Vec<_> = eta.iter().map(|v| v.exp()).collect();
    let disp = if quasi {
        y.iter()
            .zip(&mu)
            .map(|(y, m)| (y - m).powi(2) / m)
            .sum::<f64>()
            / (n - p) as f64
    } else {
        1.
    };
    let xx = DMatrix::from_fn(p, p, |j, k| (0..n).map(|i| x[i][j] * mu[i] * x[i][k]).sum());
    let cov = xx
        .try_inverse()
        .ok_or_else(|| anyhow::anyhow!("singular Poisson covariance"))?
        * disp;
    Ok(Fit {
        beta: b,
        cov,
        dispersion: disp,
        deviance: deviance(y, &mu),
        fitted: mu,
        n,
        df: n - p,
        r2: f64::NAN,
        student: false,
    })
}
/// Fit ordinary least squares; covariance uses residual variance and Student t inference.
pub fn ols(x: &[Vec<f64>], y: &[f64]) -> Result<Fit> {
    let n = y.len();
    let p = x[0].len();
    let a = DMatrix::from_fn(n, p, |i, j| x[i][j]);
    let yy = DVector::from_column_slice(y);
    let inv = (&a.transpose() * &a)
        .try_inverse()
        .ok_or_else(|| anyhow::anyhow!("singular OLS design"))?;
    let b = &inv * a.transpose() * yy;
    let mu: Vec<_> = (&a * &b).iter().copied().collect();
    let ss = y.iter().zip(&mu).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
    let disp = ss / (n - p) as f64;
    let m = crate::stats::mean(y);
    let r2 = 1. - ss / y.iter().map(|v| (v - m).powi(2)).sum::<f64>();
    Ok(Fit {
        beta: b,
        cov: inv * disp,
        dispersion: disp,
        deviance: ss,
        fitted: mu,
        n,
        df: n - p,
        r2,
        student: true,
    })
}
