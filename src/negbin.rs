//! NB2 maximum likelihood and predictive distributions with parameter uncertainty.
use anyhow::{bail, Result};
use nalgebra::{DMatrix, DVector};
use rand_distr::{Distribution, Gamma, Poisson, StandardNormal};
use rand_pcg::Pcg64;
use serde_json::{json, Value};
use statrs::{
    distribution::{ContinuousCDF, Normal},
    function::gamma::{digamma, ln_gamma},
};
/// Dispersion below this value uses Poisson coefficient uncertainty and fixed count dispersion.
pub const ALPHA_MIN: f64 = 1e-6;

fn probabilities(mu: f64, alpha: f64) -> Result<impl Iterator<Item = f64>> {
    anyhow::ensure!(
        mu.is_finite() && mu >= 0. && alpha.is_finite(),
        "invalid NB parameters"
    );
    let alpha = alpha.max(ALPHA_MIN);
    anyhow::ensure!(
        (alpha * mu).is_finite(),
        "NB mean times dispersion overflows"
    );
    let r = 1. / alpha;
    let log_den = (alpha * mu).ln_1p();
    let log_mu = if mu > 0. { mu.ln() } else { 0. };
    let mut log_rising = 0.;
    Ok((0_u64..).map(move |k| {
        if mu == 0. {
            return f64::from(k == 0);
        }
        let k = k as f64;
        // log Γ(r+k) − log Γ(r) − k log r = sum(j=0..k−1) log1p(j/r).
        // Avoid subtracting two large log-gamma values when r is near one million.
        let log_pmf = log_rising - ln_gamma(k + 1.) + k * log_mu - (r + k) * log_den;
        log_rising += (alpha * k).ln_1p();
        log_pmf.exp()
    }))
}

fn add_probability(sum: &mut f64, correction: &mut f64, probability: f64) {
    let increment = probability - *correction;
    let next = *sum + increment;
    *correction = (next - *sum) - increment;
    *sum = next;
}

/// Sum the NB2 PMF through k, with mean mu and alpha clipped to 10⁻⁶.
/// Log-gamma factorials, a stable rising-factorial ratio, and compensated summation form F(k).
pub fn cdf(k: usize, mu: f64, alpha: f64) -> Result<f64> {
    let (mut sum, mut correction) = (0., 0.);
    for probability in probabilities(mu, alpha)?.take(k.saturating_add(1)) {
        add_probability(&mut sum, &mut correction, probability);
    }
    Ok(sum.clamp(0., 1.))
}

/// Return the smallest integer counts with NB2 CDF at least 1/3 and 2/3.
/// These plug-in distribution bounds use no coefficient or count draws.
pub fn tercile_bounds(mu: f64, alpha: f64) -> Result<[usize; 2]> {
    let (mut sum, mut correction) = (0., 0.);
    let mut bounds = [0; 2];
    let mut next = 0;
    for (k, probability) in probabilities(mu, alpha)?.enumerate() {
        add_probability(&mut sum, &mut correction, probability);
        while next < 2 && sum >= (next + 1) as f64 / 3. {
            bounds[next] = k;
            next += 1;
        }
        if next == 2 {
            return Ok(bounds);
        }
    }
    bail!("NB tercile exceeds representable count range")
}

/// Count prediction fits once, excluding repeated draws used to estimate Monte Carlo error.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PredictionFits {
    pub fits: usize,
    pub boundary_fits: usize,
    pub plug_in_fallbacks: usize,
}
impl PredictionFits {
    /// Record whether a fitted predictive model uses the Poisson limit or a plug-in fallback.
    pub fn record(&mut self, fit: &NbFit) {
        self.fits += 1;
        self.boundary_fits += usize::from(fit.is_boundary());
        self.plug_in_fallbacks += usize::from(fit.uses_plugin());
    }
}
/// NB2 estimates: β and alpha, with covariance in the untransformed alpha parameterization.
#[derive(Clone, Debug)]
pub struct NbFit {
    pub beta: Vec<f64>,
    pub alpha: f64,
    pub cov: Option<DMatrix<f64>>,
    pub log_likelihood: f64,
    pub n: usize,
    pub converged: bool,
    pub iterations: usize,
    pub min_eig_neg_hessian: f64,
    pub min_eig_stable: f64,
    poisson_limit: crate::glm::Fit,
}
fn ll(y: &[f64], mu: &[f64], a: f64) -> f64 {
    y.iter()
        .zip(mu)
        .map(|(&y, &m)| {
            let sum = (0..y.round() as usize)
                .map(|j| (a * j as f64).ln_1p())
                .sum::<f64>();
            sum - ln_gamma(y + 1.) + y * m.ln() - (y + 1. / a) * (a * m).ln_1p()
        })
        .sum()
}
fn profile(
    x: &[Vec<f64>],
    y: &[f64],
    a: f64,
    start: &DVector<f64>,
) -> Result<(f64, DVector<f64>, Vec<f64>)> {
    let n = y.len();
    let p = x[0].len();
    let mut b = start.clone();
    let mut last = f64::NEG_INFINITY;
    for _ in 0..150 {
        let eta: Vec<_> = x
            .iter()
            .map(|r| r.iter().zip(b.iter()).map(|(x, b)| x * b).sum::<f64>())
            .collect();
        let mu: Vec<_> = eta.iter().map(|v| v.exp()).collect();
        let f = ll(y, &mu, a);
        let mut h = DMatrix::<f64>::zeros(p, p);
        let mut g = DVector::<f64>::zeros(p);
        for i in 0..n {
            let w = mu[i] / (1. + a * mu[i]);
            for j in 0..p {
                g[j] += x[i][j] * (y[i] - mu[i]) / (1. + a * mu[i]);
                for k in 0..p {
                    h[(j, k)] += w * x[i][j] * x[i][k];
                }
            }
        }
        let step = h
            .lu()
            .solve(&g)
            .ok_or_else(|| anyhow::anyhow!("NB singular design"))?;
        if step.amax() < 1e-10 {
            return Ok((f, b, mu));
        }
        let mut scale = 1.;
        let mut accepted = false;
        for _ in 0..35 {
            let nb: DVector<f64> = &b + scale * &step;
            let m: Vec<_> = x
                .iter()
                .map(|r| {
                    r.iter()
                        .zip(nb.iter())
                        .map(|(x, b)| x * b)
                        .sum::<f64>()
                        .exp()
                })
                .collect();
            if ll(y, &m, a) >= f - 1e-10 {
                b = nb;
                accepted = true;
                break;
            }
            scale *= 0.5;
        }
        if !accepted || (f - last).abs() < 1e-12 {
            break;
        }
        last = f;
    }
    let mu: Vec<_> = x
        .iter()
        .map(|r| {
            r.iter()
                .zip(b.iter())
                .map(|(x, b)| x * b)
                .sum::<f64>()
                .exp()
        })
        .collect();
    Ok((ll(y, &mu, a), b, mu))
}
fn stable_information(x: &[Vec<f64>], y: &[f64], mu: &[f64], a: f64) -> DMatrix<f64> {
    let p = x[0].len();
    let mut info = DMatrix::<f64>::zeros(p + 1, p + 1);
    for (i, &y) in y.iter().enumerate() {
        let m = mu[i];
        let den = 1. + a * m;
        for j in 0..p {
            for k in 0..p {
                info[(j, k)] += m * (1. + a * y) / den.powi(2) * x[i][j] * x[i][k];
            }
            let cross = (y - m) * m / den.powi(2) * x[i][j];
            info[(j, p)] += cross;
            info[(p, j)] += cross;
        }
        let s = (0..y.round() as usize)
            .map(|j| {
                let j = j as f64;
                j * j / (1. + a * j).powi(2)
            })
            .sum::<f64>();
        let aa = if a * m < 0.001 {
            let mut term = 0.;
            for k in 1..=8 {
                let kf = k as f64;
                term +=
                    (-1_f64).powi(k) * kf * (kf + 1.) / (kf + 2.) * m.powi(k + 2) * a.powi(k - 1);
            }
            s - y * m * m / den.powi(2) - term
        } else {
            s + 2. * (a * m).ln_1p() / a.powi(3)
                - 2. * m / (a * a * den)
                - (y + 1. / a) * m * m / den.powi(2)
        };
        info[(p, p)] += aa;
    }
    info
}
/// Fit NB2 using statsmodels' BFGS convention and natural-parameter covariance rule.
pub fn fit(x: &[Vec<f64>], y: &[f64]) -> Result<NbFit> {
    fit_bfgs(x, y)
}
/// Maximize the NB2 likelihood Var(Y)=μ+alpha μ² by profiling alpha and solving β.
/// The observed Hessian supplies covariance when positive definite; prediction handles the Poisson limit separately.
pub fn fit_profile(x: &[Vec<f64>], y: &[f64]) -> Result<NbFit> {
    if x.is_empty() {
        bail!("empty NB design")
    };
    let poisson_limit = crate::glm::poisson(x, y, false, None)?;
    let init = poisson_limit.beta.clone();
    let (mut left, mut right) = (-18., 5.);
    let g = (5_f64.sqrt() - 1.) / 2.;
    let mut c = right - g * (right - left);
    let mut d = left + g * (right - left);
    let mut fc = profile(x, y, f64::exp(c), &init)?.0;
    let mut fd = profile(x, y, f64::exp(d), &init)?.0;
    for _ in 0..85 {
        if right - left < 1e-7 {
            break;
        }
        if fc > fd {
            right = d;
            d = c;
            fd = fc;
            c = right - g * (right - left);
            fc = profile(x, y, c.exp(), &init)?.0
        } else {
            left = c;
            c = d;
            fc = fd;
            d = left + g * (right - left);
            fd = profile(x, y, d.exp(), &init)?.0
        }
    }
    let a = ((left + right) / 2.).exp();
    let (lik, b, mu) = profile(x, y, a, &init)?;
    let info = stable_information(x, y, &mu, a);
    let min_eig = info.clone().symmetric_eigen().eigenvalues.min();
    let cov = if min_eig > 0. && info.iter().all(|v| v.is_finite()) {
        info.try_inverse().filter(|c| {
            c.iter().all(|v| v.is_finite())
                && c.clone()
                    .symmetric_eigen()
                    .eigenvalues
                    .iter()
                    .all(|v| *v > -1e-10)
        })
    } else {
        None
    };
    Ok(NbFit {
        beta: b.iter().copied().collect(),
        alpha: a,
        cov,
        log_likelihood: lik,
        n: y.len(),
        converged: true,
        iterations: 0,
        min_eig_neg_hessian: min_eig,
        min_eig_stable: min_eig,
        poisson_limit,
    })
}
// Hurwitz zeta(2,x), the Euler–Maclaurin evaluation used for scipy.special.polygamma.
fn trigamma(x: f64) -> f64 {
    let mut a = x;
    let mut sum = x.powf(-2.);
    let mut b = sum;
    for _ in 0..9 {
        a += 1.;
        b = a.powf(-2.);
        sum += b;
        if (b / sum).abs() < f64::EPSILON / 2. {
            return sum;
        }
    }
    while a <= 9. {
        a += 1.;
        b = a.powf(-2.);
        sum += b;
    }
    sum += b * a;
    sum -= 0.5 * b;
    let mut factor = 1.;
    let mut k = 0.;
    for coefficient in [
        12.,
        -720.,
        30240.,
        -1209600.,
        47900160.,
        -1892437580.318379,
        74724249600.,
        -2950130727918.164,
        116467828143500.67,
        -4597978722407473.,
        1.8152105401943546e17,
        -7.166165256175667e18,
    ] {
        factor *= 2. + k;
        b /= a;
        let term = factor * b / coefficient;
        sum += term;
        if (term / sum).abs() < f64::EPSILON / 2. {
            break;
        }
        k += 1.;
        factor *= 2. + k;
        b /= a;
        k += 1.;
    }
    sum
}
/// Evaluate the natural-parameter negative Hessian using the unsimplified NB2 special-function formula.
/// Positive definiteness is tested on this matrix before any covariance inversion.
pub fn natural_information(x: &[Vec<f64>], y: &[f64], beta: &[f64], alpha: f64) -> DMatrix<f64> {
    let p = beta.len();
    let mut h = DMatrix::zeros(p + 1, p + 1);
    let size = 1. / alpha;
    for (row, &count) in x.iter().zip(y) {
        let mu = row.iter().zip(beta).map(|(x, b)| x * b).sum::<f64>().exp();
        let den = 1. + alpha * mu;
        for j in 0..p {
            for k in 0..p {
                h[(j, k)] += mu * (1. + alpha * count) / den.powi(2) * row[j] * row[k];
            }
            let cross = (count - mu) * mu / den.powi(2) * row[j];
            h[(j, p)] += cross;
            h[(p, j)] += cross;
        }
        let u = digamma(count + size) - digamma(size) + (size / (size + mu)).ln()
            - (count - mu) / (size + mu);
        let du = trigamma(count + size) - trigamma(size) + 1. / size - 1. / (size + mu)
            + (count - mu) / (size + mu).powi(2);
        let da1 = -alpha.powi(-2);
        let da2 = 2. * alpha.powi(-3);
        let dalpha = da1 * u;
        h[(p, p)] -= da2 * dalpha / da1 + da1.powi(2) * du;
    }
    h
}
/// Fit NB2 by BFGS in (beta, log alpha), then apply the natural-Hessian covariance rule.
/// A cancellation-resistant Hessian at the same optimum is retained as a diagnostic.
pub fn fit_bfgs(x: &[Vec<f64>], y: &[f64]) -> Result<NbFit> {
    let poisson_limit = crate::glm::poisson(x, y, false, None)?;
    let initial = &poisson_limit.beta;
    let p = initial.len();
    let n = y.len() as f64;
    let mut start = DVector::zeros(p + 1);
    for j in 0..p {
        start[j] = initial[j];
    }
    // statsmodels appends this moment estimate directly to its transformed start vector.
    let moment = x
        .iter()
        .zip(y)
        .map(|(r, &count)| {
            let mu = r
                .iter()
                .zip(initial.iter())
                .map(|(x, b)| x * b)
                .sum::<f64>()
                .exp();
            (((count - mu).powi(2) / mu - 1.) / mu) / (n - p as f64)
        })
        .sum::<f64>();
    start[p] = moment.max(0.05);
    let evaluate = |z: &DVector<f64>| {
        let alpha = z[p].exp();
        let size = 1. / alpha;
        let mut loglike = 0.;
        let mut score = DVector::<f64>::zeros(p + 1);
        for (r, &count) in x.iter().zip(y) {
            let eta = r.iter().zip(z.iter()).map(|(x, b)| x * b).sum::<f64>();
            let mu = eta.exp();
            let prob = size / (size + mu);
            loglike += ln_gamma(size + count) - ln_gamma(count + 1.) - ln_gamma(size)
                + size * prob.ln()
                + count * (1. - prob).ln();
            for j in 0..p {
                score[j] += r[j] * size * (count - mu) / (mu + size);
            }
            score[p] += digamma(count + size) - digamma(size) + size.ln()
                - (size + mu).ln()
                - (count - mu) / (size + mu);
        }
        score[p] *= -alpha.powi(-2) * alpha;
        (-loglike / n, -score / n)
    };
    let (parameters, converged, iterations) = crate::optimizer::bfgs(start, evaluate);
    let alpha = parameters[p].exp();
    let beta = parameters.iter().take(p).copied().collect::<Vec<_>>();
    let h = natural_information(x, y, &beta, alpha);
    let min_eig = if h.iter().all(|v| v.is_finite()) {
        h.clone().symmetric_eigen().eigenvalues.min()
    } else {
        f64::NAN
    };
    let cov = if min_eig > 0. { h.try_inverse() } else { None };
    let mu = x
        .iter()
        .map(|r| r.iter().zip(&beta).map(|(x, b)| x * b).sum::<f64>().exp())
        .collect::<Vec<_>>();
    let stable = stable_information(x, y, &mu, alpha)
        .symmetric_eigen()
        .eigenvalues
        .min();
    Ok(NbFit {
        beta,
        alpha,
        cov,
        log_likelihood: ll(y, &mu, alpha),
        n: y.len(),
        converged,
        iterations,
        min_eig_neg_hessian: min_eig,
        min_eig_stable: stable,
        poisson_limit,
    })
}
impl NbFit {
    /// Classify the fitted dispersion using the shared strict alpha < 10⁻⁶ rule.
    pub fn is_boundary(&self) -> bool {
        self.alpha < ALPHA_MIN
    }
    fn prediction_covariance(&self) -> Option<&DMatrix<f64>> {
        if self.is_boundary() {
            return Some(&self.poisson_limit.cov);
        }
        self.cov.as_ref().filter(|cov| {
            cov.iter().all(|v| v.is_finite())
                && ((*cov + cov.transpose()) * 0.5)
                    .symmetric_eigen()
                    .eigenvalues
                    .min()
                    > -1e-10
        })
    }
    /// Identify unusable NB covariance away from the Poisson boundary.
    pub fn uses_plugin(&self) -> bool {
        self.prediction_covariance().is_none()
    }
    /// NB2 coefficient rate ratio, normal Wald interval and p-value.
    pub fn coefficient(&self, j: usize) -> Value {
        let b = self.beta[j];
        if let Some(cov) = &self.cov {
            let se = cov[(j, j)].sqrt();
            json!({"rr":b.exp(),"p":2.*Normal::new(0.,1.).unwrap().sf((b/se).abs()),"ci":[(b-1.959963984540054*se).exp(),(b+1.959963984540054*se).exp()]})
        } else {
            json!({"rr":b.exp(),"p":null,"ci":[null,null]})
        }
    }
    /// Draw asymptotic-normal parameters and Gamma–Poisson counts.
    /// At alpha < 10⁻⁶, use the same rows' Poisson beta and covariance, fixing alpha at 10⁻⁶.
    /// Otherwise draw joint NB parameters; unusable covariance alone triggers plug-in draws.
    pub fn draws(
        &self,
        rng: &mut Pcg64,
        row: &[f64],
        n: usize,
        cap: Option<f64>,
    ) -> (Vec<f64>, Vec<f64>, bool) {
        let p = self.beta.len();
        let boundary = self.is_boundary();
        let beta = if boundary {
            self.poisson_limit.beta.as_slice()
        } else {
            &self.beta
        };
        let transform = self.prediction_covariance().map(|c| {
            let e = c.clone().symmetric_eigen();
            let s = DMatrix::from_diagonal(&e.eigenvalues.map(|v| v.max(0.).sqrt()));
            e.eigenvectors * s
        });
        let mut counts = Vec::with_capacity(n);
        let mut means = Vec::with_capacity(n);
        for _ in 0..n {
            let noise = transform.as_ref().map(|m| {
                let z = DVector::from_fn(m.ncols(), |_, _| StandardNormal.sample(rng));
                m * z
            });
            let mut eta = beta.iter().zip(row).map(|(b, x)| b * x).sum::<f64>();
            let mut a = if boundary { ALPHA_MIN } else { self.alpha };
            if let Some(z) = noise {
                eta += z.iter().take(p).zip(row).map(|(b, x)| b * x).sum::<f64>();
                if !boundary {
                    a += z[p];
                }
            }
            a = a.max(ALPHA_MIN);
            if let Some(max) = cap {
                eta = eta.clamp(-20., max.ln())
            }
            let mu = eta.exp();
            let lambda = Gamma::new(1. / a, mu * a).unwrap().sample(rng);
            let count = if lambda > 0. {
                Poisson::new(lambda).unwrap().sample(rng)
            } else {
                0.
            };
            counts.push(count);
            means.push(mu);
        }
        (counts, means, transform.is_none())
    }
}
