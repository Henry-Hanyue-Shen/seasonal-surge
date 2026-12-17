//! Dense BFGS with the Moré–Thuente strong-Wolfe line search used by SciPy.
//! The safeguarded cubic steps follow MINPACK-2; see THIRD_PARTY_NOTICES.md.
use nalgebra::{DMatrix, DVector};
#[derive(Clone, Copy)]
struct Point {
    step: f64,
    value: f64,
    slope: f64,
}
fn cubic_step(
    x: Point,
    y: Point,
    p: Point,
    bracket: &mut bool,
    lower: f64,
    upper: f64,
) -> (Point, Point, f64) {
    let opposite = p.slope.signum() * x.slope.signum() < 0.;
    let gamma = |theta: f64, a: f64, b: f64| {
        let scale = theta.abs().max(a.abs()).max(b.abs());
        scale
            * ((theta / scale).powi(2) - (a / scale) * (b / scale))
                .max(0.)
                .sqrt()
    };
    let step = if p.value > x.value {
        let theta = 3. * (x.value - p.value) / (p.step - x.step) + x.slope + p.slope;
        let g = gamma(theta, x.slope, p.slope) * if p.step < x.step { -1. } else { 1. };
        let c =
            x.step + ((g - x.slope + theta) / ((g - x.slope) + g + p.slope)) * (p.step - x.step);
        let q = x.step
            + ((x.slope / ((x.value - p.value) / (p.step - x.step) + x.slope)) / 2.)
                * (p.step - x.step);
        *bracket = true;
        if (c - x.step).abs() <= (q - x.step).abs() {
            c
        } else {
            c + (q - c) / 2.
        }
    } else if opposite {
        let theta = 3. * (x.value - p.value) / (p.step - x.step) + x.slope + p.slope;
        let g = gamma(theta, x.slope, p.slope) * if p.step > x.step { -1. } else { 1. };
        let c =
            p.step + ((g - p.slope + theta) / ((g - p.slope) + g + x.slope)) * (x.step - p.step);
        let q = p.step + (p.slope / (p.slope - x.slope)) * (x.step - p.step);
        *bracket = true;
        if (c - p.step).abs() > (q - p.step).abs() {
            c
        } else {
            q
        }
    } else if p.slope.abs() < x.slope.abs() {
        let theta = 3. * (x.value - p.value) / (p.step - x.step) + x.slope + p.slope;
        let g = gamma(theta, x.slope, p.slope) * if p.step > x.step { -1. } else { 1. };
        let r = (g - p.slope + theta) / (g + (x.slope - p.slope) + g);
        let c = if r < 0. && g != 0. {
            p.step + r * (x.step - p.step)
        } else if p.step > x.step {
            upper
        } else {
            lower
        };
        let q = p.step + (p.slope / (p.slope - x.slope)) * (x.step - p.step);
        if *bracket {
            let s = if (c - p.step).abs() < (q - p.step).abs() {
                c
            } else {
                q
            };
            if p.step > x.step {
                s.min(p.step + 0.66 * (y.step - p.step))
            } else {
                s.max(p.step + 0.66 * (y.step - p.step))
            }
        } else {
            let s = if (c - p.step).abs() > (q - p.step).abs() {
                c
            } else {
                q
            };
            s.clamp(lower, upper)
        }
    } else if *bracket {
        let theta = 3. * (p.value - y.value) / (y.step - p.step) + y.slope + p.slope;
        let g = gamma(theta, y.slope, p.slope) * if p.step > y.step { -1. } else { 1. };
        p.step + ((g - p.slope + theta) / ((g - p.slope) + g + y.slope)) * (y.step - p.step)
    } else if p.step > x.step {
        upper
    } else {
        lower
    };
    if p.value > x.value {
        (x, p, step)
    } else {
        (p, if opposite { x } else { y }, step)
    }
}
fn search(
    x: &DVector<f64>,
    direction: &DVector<f64>,
    f: f64,
    g: &DVector<f64>,
    initial: f64,
    evaluate: &impl Fn(&DVector<f64>) -> (f64, DVector<f64>),
) -> Option<(DVector<f64>, f64, DVector<f64>)> {
    let slope = g.dot(direction);
    let test = 1e-4 * slope;
    let mut best = Point {
        step: 0.,
        value: f,
        slope,
    };
    let mut other = best;
    let mut bracket = false;
    let mut stage_one = true;
    let mut lower = 0.;
    let mut upper = initial * 5.;
    let mut width = 1e100;
    let mut old_width = width * 2.;
    let mut step = initial;
    for _ in 0..100 {
        let next = x + step * direction;
        let (value, gradient) = evaluate(&next);
        let derivative = gradient.dot(direction);
        let target = f + step * test;
        if value <= target && derivative.abs() <= -0.9 * slope {
            return Some((next, value, gradient));
        }
        if !value.is_finite() || !derivative.is_finite() {
            return None;
        }
        if bracket && (step <= lower || step >= upper || upper - lower <= 1e-14 * upper) {
            return None;
        }
        if stage_one && value <= target && derivative >= 0. {
            stage_one = false;
        }
        let point = Point {
            step,
            value,
            slope: derivative,
        };
        if stage_one && value <= best.value && value > target {
            let modified = |q: Point| Point {
                value: q.value - q.step * test,
                slope: q.slope - test,
                ..q
            };
            (best, other, step) = cubic_step(
                modified(best),
                modified(other),
                modified(point),
                &mut bracket,
                lower,
                upper,
            );
            best.value += best.step * test;
            best.slope += test;
            other.value += other.step * test;
            other.slope += test;
        } else {
            (best, other, step) = cubic_step(best, other, point, &mut bracket, lower, upper);
        }
        if bracket {
            if (other.step - best.step).abs() >= 0.66 * old_width {
                step = best.step + 0.5 * (other.step - best.step);
            }
            old_width = width;
            width = (other.step - best.step).abs();
            lower = best.step.min(other.step);
            upper = best.step.max(other.step);
        } else {
            lower = step + 1.1 * (step - best.step);
            upper = step + 4. * (step - best.step);
        }
        step = step.clamp(1e-100, 1e100);
        if bracket && (step <= lower || step >= upper || upper - lower <= 1e-14 * upper) {
            step = best.step;
        }
        if !step.is_finite() {
            return None;
        }
    }
    None
}
/// Minimize a mean negative log likelihood by BFGS, stopping at score norm 10⁻⁵ or 300 iterations.
pub fn bfgs(
    mut x: DVector<f64>,
    evaluate: impl Fn(&DVector<f64>) -> (f64, DVector<f64>),
) -> (DVector<f64>, bool, usize) {
    let n = x.len();
    let mut inv = DMatrix::<f64>::identity(n, n);
    let (mut f, mut g) = evaluate(&x);
    let mut old = f + g.norm() / 2.;
    for iteration in 0..300 {
        if g.amax() <= 1e-5 {
            return (x, true, iteration);
        }
        let direction = -&inv * &g;
        let slope = g.dot(&direction);
        let mut step = (1.01 * 2. * (f - old) / slope).min(1.);
        if step <= 0. || !step.is_finite() {
            step = 1.;
        }
        let Some((next, value, gradient)) = search(&x, &direction, f, &g, step, &evaluate) else {
            return (x, false, iteration);
        };
        let displacement = &next - &x;
        let change = &gradient - &g;
        let curvature = change.dot(&displacement);
        let rho = if curvature == 0. {
            1000.
        } else {
            1. / curvature
        };
        let a = DMatrix::identity(n, n) - rho * &displacement * change.transpose();
        inv = &a * inv * a.transpose() + rho * &displacement * displacement.transpose();
        old = f;
        x = next;
        f = value;
        g = gradient;
    }
    (x, false, 300)
}
