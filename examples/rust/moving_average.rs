//! Causal running mean returning exact (sum, divisor) pairs.
use std::collections::VecDeque;
use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq)]
pub enum Policy {
    Zero,
    Partial,
    Valid,
}

pub struct RunningMean {
    width: usize,
    policy: Policy,
    history: VecDeque<i64>,
    total: i128,
}

impl RunningMean {
    pub fn new(width: usize, policy: Policy) -> Result<Self, &'static str> {
        if width == 0 {
            return Err("expected positive width");
        }
        Ok(Self { width, policy, history: VecDeque::new(), total: 0 })
    }

    pub fn push(&mut self, sample: i64) -> Option<(i128, usize)> {
        // A usize-sized number of i64 values fits in an i128 sum.
        if self.history.len() == self.width {
            self.total -= self.history.pop_front().unwrap() as i128;
        }
        self.history.push_back(sample);
        self.total += sample as i128;
        let count = self.history.len();
        if self.policy == Policy::Valid && count < self.width {
            return None;
        }
        Some((self.total, if self.policy == Policy::Partial { count } else { self.width }))
    }
}

pub fn boxcar_gain(width: usize, cycles: f64) -> Result<f64, &'static str> {
    if width == 0 || !(-0.5..=0.5).contains(&cycles) {
        return Err("expected positive width and cycles/sample in [-0.5, 0.5]");
    }
    if cycles == 0.0 {
        return Ok(1.0);
    }
    let w = PI * cycles;
    Ok(((width as f64 * w).sin() / (width as f64 * w.sin())).abs())
}

fn main() {
    for (name, policy) in [("zero", Policy::Zero), ("partial", Policy::Partial), ("valid", Policy::Valid)] {
        let mut mean = RunningMean::new(3, policy).unwrap();
        let result: Vec<_> = [6, -3, 0, 9].into_iter()
            .filter_map(|x| mean.push(x)).map(|(a, b)| format!("{a}/{b}")).collect();
        println!("{name}: {}", result.join(", "));
    }
    println!("Width-four boxcar gain at 1/4 cycle/sample: {:.6}", boxcar_gain(4, 0.25).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_all_small_windows() {
        assert!(RunningMean::new(0, Policy::Valid).is_err());
        for n in 0usize..=6 {
            for bits in 0..3usize.pow(n as u32) {
                let x: Vec<_> = (0..n).map(|i| (bits / 3usize.pow(i as u32) % 3) as i64 - 1).collect();
                for width in 1usize..=8 {
                    for mode in [Policy::Zero, Policy::Partial, Policy::Valid] {
                        let mut mean = RunningMean::new(width, mode).unwrap();
                        let got: Vec<_> = x.iter().filter_map(|&x| mean.push(x)).collect();
                        let expected: Vec<_> = (1..=n).filter_map(|end| {
                            if mode == Policy::Valid && end < width { return None; }
                            let w = &x[end.saturating_sub(width)..end];
                            Some((w.iter().map(|&v| v as i128).sum(), if mode == Policy::Partial {w.len()} else {width}))
                        }).collect();
                        assert_eq!(got, expected, "width {width}, sequence {x:?}");
                    }
                }
            }
        }
        let mut wide = RunningMean::new(2, Policy::Valid).unwrap();
        assert_eq!(wide.push(i64::MAX), None);
        assert_eq!(wide.push(i64::MAX), Some((2 * i64::MAX as i128, 2)));
        assert_eq!(wide.push(i64::MIN), Some((-1, 2)));
    }

    #[test]
    fn gain_matches_direct_complex_sum() {
        for width in 1..=16 {
            for k in -16..=16 {
                let f = k as f64 / 32.0;
                let (mut re, mut im) = (0.0, 0.0);
                for j in 0..width {
                    let angle = -2.0 * PI * f * j as f64;
                    re += angle.cos();
                    im += angle.sin();
                }
                let expected = re.hypot(im) / width as f64;
                assert!((boxcar_gain(width, f).unwrap() - expected).abs() < 1e-12);
            }
        }
        assert!(boxcar_gain(4, f64::NAN).is_err());
    }
}
