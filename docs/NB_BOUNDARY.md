# Negative binomial predictive draws

All predictive analyses use `negbin::NbFit::draws`.

- NB2 is fitted by maximum likelihood (BFGS in beta and log alpha, at most 300 iterations). Its variance is `mu + alpha*mu^2`.
- When the fitted alpha is below `1e-6`, the model has reduced to Poisson. The coefficients are then drawn from the Poisson GLM fitted on the same training rows, with its covariance, and the count dispersion is fixed at `1e-6`.
- Otherwise the coefficients and alpha are drawn jointly from the asymptotic normal distribution of the NB2 estimates, with sampled alpha clipped at `1e-6`.
- Each draw of parameters is followed by a negative binomial count draw.

| Analysis | New York boundary fits / all fits | Los Angeles boundary fits / all fits |
|---|---:|---:|
| Ranked probability score | 6/112 | 0/62 |
| Leave-one-winter-out coverage | 0/169 | 0/92 |
| 2026–27 outlook | 0/6 | 0/2 |

The ranked probability score (RPS) uses 20,000 draws per retrospective forecast. Bootstrap intervals use 4,000 circular block-3 resamples.

The tercile RPS uses fixed bounds from the fitted trend-only NB2 distribution at each issue, with mu = exp(beta0 + beta1*t) and alpha = max(alpha_hat, 1e-6). The bounds are a = min{k : F(k) >= 1/3} and b = min{k : F(k) >= 2/3}, where the CDF sums the probability mass function computed with log-gamma factorials. Each forecast estimates P(X <= a) and P(X <= b) from its own draws.
