//! Quadrature and the search for a greatest value.

use alloc::vec::Vec;

/// Positive nodes and weights of the 16-point Gauss-Legendre rule on [-1, 1].
const GAUSS_16: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
    (0.281_603_550_779_258_9, 0.182_603_415_044_923_6),
    (0.458_016_777_657_227_4, 0.169_156_519_395_002_54),
    (0.617_876_244_402_643_7, 0.149_595_988_816_576_73),
    (0.755_404_408_355_003, 0.124_628_971_255_533_87),
    (0.865_631_202_387_831_7, 0.095_158_511_682_492_78),
    (0.944_575_023_073_232_6, 0.062_253_523_938_647_89),
    (0.989_400_934_991_649_9, 0.027_152_459_411_754_095),
];

/// Integral of `f` over `[from, to]` with one 16-point Gauss-Legendre panel.
pub(crate) fn gauss_panel(f: &impl Fn(f64) -> f64, from: f64, to: f64) -> f64 {
    let (middle, half) = (0.5 * (from + to), 0.5 * (to - from));
    let sum: f64 = GAUSS_16
        .iter()
        .map(|&(x, w)| w * (f(middle - half * x) + f(middle + half * x)))
        .sum();
    sum * half
}

/// A place and the value of a function there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Extreme {
    pub at: f64,
    pub value: f64,
}

/// The greatest value of `f`, a sum of functions that are smooth except at `kinks` and vary over the length
/// `scale`. `kinks` must be sorted and not empty. Places further than eight `scale` from every kink are left out:
/// there every term is below e⁻⁸ of its peak.
pub(crate) fn greatest(f: &impl Fn(f64) -> f64, kinks: &[f64], scale: f64) -> Option<Extreme> {
    const REACH: f64 = 8.0;
    const STEPS_PER_SCALE: f64 = 16.0;
    let (first, last) = (*kinks.first()?, *kinks.last()?);
    let reach = REACH * scale;

    // Smooth stretches between kinks, with the far middle of a wide gap cut out.
    let mut stretches: Vec<(f64, f64)> = Vec::new();
    stretches.push((first - reach, first));
    for pair in kinks.windows(2) {
        if let [a, b] = *pair {
            if b - a > 2.0 * reach {
                stretches.push((a, a + reach));
                stretches.push((b - reach, b));
            } else if b > a {
                stretches.push((a, b));
            }
        }
    }
    stretches.push((last, last + reach));

    let mut best = Extreme {
        at: first,
        value: f(first),
    };
    // The search for a peak ends some 1e-9 beside it, where rounding can make the last bits greater than at the peak
    // itself. Only a real gain moves the place.
    const GAIN: f64 = 1e-12;
    let mut offer = |at: f64, value: f64| {
        if value - best.value > GAIN * best.value.abs() {
            best = Extreme { at, value };
        }
    };
    for (from, to) in stretches {
        let steps = libm::ceil((to - from) / scale * STEPS_PER_SCALE).max(4.0);
        let step = (to - from) / steps;
        let place = |i: f64| if i >= steps { to } else { from + i * step };
        let (mut before, mut here) = (f(place(0.0)), f(place(1.0)));
        offer(place(0.0), before);
        let mut i = 1.0;
        while i < steps {
            let after = f(place(i + 1.0));
            offer(place(i), here);
            if here >= before && here >= after {
                let peak = golden_section(f, place(i - 1.0), place(i + 1.0));
                offer(peak.at, peak.value);
            }
            (before, here) = (here, after);
            i += 1.0;
        }
        offer(to, here);
        // A peak close to a kink has no lower sample between itself and the kink, so the loop above cannot bracket it.
        for end in [0.0, steps - 1.0] {
            let peak = golden_section(f, place(end), place(end + 1.0));
            offer(peak.at, peak.value);
        }
    }
    Some(best)
}

/// Golden-section search for the peak of `f` inside a bracket that holds one.
fn golden_section(f: &impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> Extreme {
    const RATIO: f64 = 0.618_033_988_749_894_9;
    let (mut a, mut b) = (high - RATIO * (high - low), low + RATIO * (high - low));
    let (mut fa, mut fb) = (f(a), f(b));
    // 0.618^60 is 3e-13, below what the value of a smooth peak can show in f64.
    for _ in 0..60 {
        if fa >= fb {
            high = b;
            (b, fb) = (a, fa);
            a = high - RATIO * (high - low);
            fa = f(a);
        } else {
            low = a;
            (a, fa) = (b, fb);
            b = low + RATIO * (high - low);
            fb = f(b);
        }
    }
    if fa >= fb {
        Extreme { at: a, value: fa }
    } else {
        Extreme { at: b, value: fb }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule_is_exact_for_polynomials_up_to_degree_31() {
        for degree in 0..=31 {
            let exact = 1.0 / f64::from(degree + 1);
            let found = gauss_panel(&|x| libm::pow(x, f64::from(degree)), 0.0, 1.0);
            assert!(
                (found - exact).abs() < 1e-15,
                "degree {degree}: {found} instead of {exact}"
            );
        }
    }

    #[test]
    fn a_peak_between_two_kinks_is_found() {
        // Two smooth humps, the greater one at 3.3.
        let f = |x: f64| libm::exp(-(x - 1.0) * (x - 1.0)) + 1.5 * libm::exp(-(x - 3.3) * (x - 3.3) * 4.0);
        let peak = greatest(&f, &[0.0, 5.0], 1.0).unwrap();
        assert!((peak.at - 3.299).abs() < 2e-3);
        assert!(peak.value >= f(3.299) && peak.value >= f(3.3));
    }

    #[test]
    fn a_peak_at_a_kink_is_given_exactly_there() {
        for at in [0.0, 1.0, 10.0, -7.3] {
            let f = |x: f64| {
                let xi = (x - at).abs() / 0.7;
                libm::exp(-xi) * (libm::cos(xi) + libm::sin(xi))
            };
            assert_eq!(greatest(&f, &[at], 0.7), Some(Extreme { at, value: 1.0 }));
        }
    }

    #[test]
    fn a_peak_right_beside_a_kink_is_found() {
        for at in [0.01, 0.03, 0.06, 1.95, 1.99] {
            let f = |x: f64| 1.0 - (x - at) * (x - at);
            let peak = greatest(&f, &[0.0, 2.0], 1.0).unwrap();
            assert!((peak.at - at).abs() < 1e-7, "{} instead of {at}", peak.at);
        }
    }
}
