//! Comparison of a result with a limit that the user gives.

use crate::units::Quantity;

/// Which side of the limit is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitKind {
    /// The result may not be above the limit.
    Max,
    /// The result may not be below the limit.
    Min,
}

/// The outcome of one comparison.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    /// How much of the limit is used: `value / limit` for a greatest value, `limit / value` for a least one.
    /// `None` where a least value is asked of a result of zero, because the quotient does not exist.
    pub utilisation: Option<f64>,
    /// Whether the limit is kept. Exactly at the limit counts as kept.
    pub passed: bool,
}

/// Compares `value` with `limit`. Both must be finite, `value` not negative and `limit` above zero; anything else
/// gives `None`, so that a damaged number can never pass.
#[must_use]
pub fn compare<Q: Quantity>(value: Q, limit: Q, kind: LimitKind) -> Option<Outcome> {
    let (value, limit) = (value.si(), limit.si());
    if !(value.is_finite() && limit.is_finite() && value >= 0.0 && limit > 0.0) {
        return None;
    }
    let (utilisation, passed) = match kind {
        LimitKind::Max => (value / limit, value <= limit),
        LimitKind::Min => (limit / value, value >= limit),
    };
    Some(Outcome {
        utilisation: utilisation.is_finite().then_some(utilisation),
        passed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::Pressure;

    fn compare_mpa(value: f64, limit: f64, kind: LimitKind) -> Option<Outcome> {
        compare(Pressure::new(value * 1e6), Pressure::new(limit * 1e6), kind)
    }

    #[test]
    fn a_greatest_value() {
        assert_eq!(
            compare_mpa(50.0, 100.0, LimitKind::Max),
            Some(Outcome {
                utilisation: Some(0.5),
                passed: true
            })
        );
        assert!(compare_mpa(100.0, 100.0, LimitKind::Max).unwrap().passed);
        assert!(
            !compare_mpa(100.0_f64.next_up(), 100.0, LimitKind::Max)
                .unwrap()
                .passed
        );
    }

    #[test]
    fn a_least_value() {
        assert_eq!(
            compare_mpa(50.0, 40.0, LimitKind::Min),
            Some(Outcome {
                utilisation: Some(0.8),
                passed: true
            })
        );
        assert!(!compare_mpa(39.9, 40.0, LimitKind::Min).unwrap().passed);
        assert_eq!(
            compare_mpa(0.0, 40.0, LimitKind::Min),
            Some(Outcome {
                utilisation: None,
                passed: false
            })
        );
    }

    #[test]
    fn a_damaged_number_gives_no_outcome() {
        for (value, limit) in [
            (f64::NAN, 1.0),
            (1.0, f64::NAN),
            (f64::INFINITY, 1.0),
            (1.0, 0.0),
            (-1.0, 1.0),
        ] {
            assert_eq!(compare_mpa(value, limit, LimitKind::Max), None);
        }
    }
}
