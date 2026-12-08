//! Timing check (S7), in the manner of dudect (Reparaz, Balasch, Verbauwhede 2017): two input
//! classes, fixed and random, measured in random interleaving; Welch's t statistic over the
//! durations, after dropping the slowest 5 percent of each class. |t| above 4.5 suggests that the
//! duration depends on the input class. It is an indication on a busy desktop, not a proof.

use std::time::Instant;

pub struct TimingResult {
    pub name: String,
    pub samples: usize,
    pub t: f64,
}

fn welch(a: &[f64], b: &[f64]) -> f64 {
    let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
    let var =
        |x: &[f64], m: f64| x.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (x.len() - 1) as f64;
    let (ma, mb) = (mean(a), mean(b));
    let (va, vb) = (var(a, ma), var(b, mb));
    (ma - mb) / (va / a.len() as f64 + vb / b.len() as f64).sqrt()
}

fn crop(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let keep = v.len() * 95 / 100;
    v.truncate(keep);
    v
}

/// Runs `op(class)` `samples` times per class (0 = fixed, 1 = random), interleaved at random.
pub fn measure(
    name: &str,
    samples: usize,
    mut prepare: impl FnMut(u8) -> Box<dyn FnMut()>,
) -> TimingResult {
    let mut a = Vec::with_capacity(samples);
    let mut b = Vec::with_capacity(samples);
    // Every input is prepared before the first measurement, so the measured loop does the same
    // work for both classes (no random-number call or allocation right before one class only).
    let mut ops: Vec<(u8, Box<dyn FnMut()>)> = (0..samples * 2)
        .map(|_| {
            let c = crate::random::<1>()[0] & 1;
            (c, prepare(c))
        })
        .collect();
    for (c, op) in ops.iter_mut() {
        let t0 = Instant::now();
        op();
        let d = t0.elapsed().as_nanos() as f64;
        if *c == 0 { a.push(d) } else { b.push(d) }
    }
    let (a, b) = (crop(a), crop(b));
    TimingResult {
        name: name.to_string(),
        samples: a.len() + b.len(),
        t: welch(&a, &b),
    }
}
