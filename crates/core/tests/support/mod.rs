//! Second, independent ways to the same results. Nothing here uses the formulas of the crate.
#![allow(dead_code)]

/// Fails unless `found` lies within the relative `tolerance` of `expected`.
#[track_caller]
pub fn close(what: &str, found: f64, expected: f64, tolerance: f64) {
    let error = (found - expected).abs() / expected.abs();
    assert!(
        error <= tolerance,
        "{what}: {found} instead of {expected}, off by {error:.2e} (allowed {tolerance:.0e})"
    );
}

/// Composite Simpson rule.
pub fn simpson(f: impl Fn(f64) -> f64, from: f64, to: f64, intervals: usize) -> f64 {
    let n = intervals + intervals % 2;
    let h = (to - from) / n as f64;
    let inner: f64 = (1..n)
        .map(|i| f(from + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (f(from) + inner + f(to)) * h / 3.0
}

/// A symmetric positive definite system with a half bandwidth of `B`, solved by Cholesky's method.
pub struct Banded<const B: usize> {
    /// `rows[i][d]` is the element in row `i + d` and column `i`.
    rows: Vec<[f64; B]>,
}

impl<const B: usize> Banded<B> {
    pub fn new(size: usize) -> Self {
        Self {
            rows: vec![[0.0; B]; size],
        }
    }

    pub fn add(&mut self, i: usize, j: usize, value: f64) {
        if i >= j {
            self.rows[j][i - j] += value;
        }
    }

    pub fn solve(mut self, mut b: Vec<f64>) -> Vec<f64> {
        let n = self.rows.len();
        for j in 0..n {
            let pivot = self.rows[j][0].sqrt();
            assert!(pivot > 0.0, "the system is not positive definite");
            for value in &mut self.rows[j] {
                *value /= pivot;
            }
            for a in 1..B {
                for c in a..B {
                    if j + a < n && j + c < n {
                        let product = self.rows[j][a] * self.rows[j][c];
                        self.rows[j + a][c - a] -= product;
                    }
                }
            }
        }
        for i in 0..n {
            b[i] /= self.rows[i][0];
            for d in 1..B {
                if i + d < n {
                    b[i + d] -= self.rows[i][d] * b[i];
                }
            }
        }
        for i in (0..n).rev() {
            for d in 1..B {
                if i + d < n {
                    b[i] -= self.rows[i][d] * b[i + d];
                }
            }
            b[i] /= self.rows[i][0];
        }
        b
    }
}

/// How the beam of [`beam`] rests.
#[derive(Clone, Copy)]
pub enum Support {
    /// Evenly spread, force per length and deflection.
    Continuous(f64),
    /// Springs on every n-th node, `offset` nodes from the first.
    Springs {
        stiffness: f64,
        every: usize,
        offset: usize,
    },
}

/// Deflections and bending moments at the nodes of a beam.
pub struct BeamResult {
    pub deflection: Vec<f64>,
    pub moment: Vec<f64>,
}

/// Finite elements: a beam of `elements` cubic elements of length `h`, free at both ends, with forces at nodes.
pub fn beam(bending: f64, h: f64, elements: usize, support: Support, forces: &[(usize, f64)]) -> BeamResult {
    let nodes = elements + 1;
    let c = bending / (h * h * h);
    let stiffness = [
        [12.0 * c, 6.0 * h * c, -12.0 * c, 6.0 * h * c],
        [6.0 * h * c, 4.0 * h * h * c, -6.0 * h * c, 2.0 * h * h * c],
        [-12.0 * c, -6.0 * h * c, 12.0 * c, -6.0 * h * c],
        [6.0 * h * c, 2.0 * h * h * c, -6.0 * h * c, 4.0 * h * h * c],
    ];
    let bed = match support {
        Support::Continuous(k) => k * h / 420.0,
        Support::Springs { .. } => 0.0,
    };
    let foundation = [
        [156.0 * bed, 22.0 * h * bed, 54.0 * bed, -13.0 * h * bed],
        [
            22.0 * h * bed,
            4.0 * h * h * bed,
            13.0 * h * bed,
            -3.0 * h * h * bed,
        ],
        [54.0 * bed, 13.0 * h * bed, 156.0 * bed, -22.0 * h * bed],
        [
            -13.0 * h * bed,
            -3.0 * h * h * bed,
            -22.0 * h * bed,
            4.0 * h * h * bed,
        ],
    ];
    let mut system = Banded::<4>::new(2 * nodes);
    for e in 0..elements {
        for i in 0..4 {
            for j in 0..4 {
                system.add(2 * e + i, 2 * e + j, stiffness[i][j] + foundation[i][j]);
            }
        }
    }
    if let Support::Springs {
        stiffness,
        every,
        offset,
    } = support
    {
        for node in (offset..nodes).step_by(every) {
            system.add(2 * node, 2 * node, stiffness);
        }
    }
    let mut load = vec![0.0; 2 * nodes];
    for &(node, force) in forces {
        load[2 * node] += force;
    }
    let u = system.solve(load);
    // The moment at a node is the end force of the element to its right.
    let moment = (0..elements)
        .map(|e| {
            (0..4)
                .map(|j| (stiffness[1][j] + foundation[1][j]) * u[2 * e + j])
                .sum()
        })
        .collect();
    BeamResult {
        deflection: u.iter().step_by(2).copied().collect(),
        moment,
    }
}

/// The rail of length `h · elements` from a free end inwards, released from the force `force`, on springs that
/// yield at the force `resistance · h` and the displacement `yield_at`. Gives the displacements of the nodes.
/// Newton's method on the finite elements of a bar.
pub fn released_rail(
    axial: f64,
    h: f64,
    elements: usize,
    resistance: f64,
    yield_at: f64,
    force: f64,
) -> Vec<f64> {
    let nodes = elements + 1;
    let tributary = |i: usize| if i == 0 || i == elements { h / 2.0 } else { h };
    let mut u = vec![0.0; nodes];
    for _ in 0..10_000 {
        let mut system = Banded::<2>::new(nodes);
        let mut residual = vec![0.0; nodes];
        residual[0] += force;
        for e in 0..elements {
            let k = axial / h;
            system.add(e, e, k);
            system.add(e + 1, e + 1, k);
            system.add(e + 1, e, -k);
            let pull = k * (u[e + 1] - u[e]);
            residual[e] += pull;
            residual[e + 1] -= pull;
        }
        for i in 0..nodes {
            let slope = resistance / yield_at * tributary(i);
            residual[i] -= (slope * u[i]).clamp(-resistance * tributary(i), resistance * tributary(i));
            if u[i].abs() < yield_at {
                system.add(i, i, slope);
            }
        }
        let greatest = residual.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        if greatest < 1e-9 * force {
            return u;
        }
        let step = system.solve(residual);
        for (value, change) in u.iter_mut().zip(step) {
            *value += change;
        }
    }
    panic!("the released rail did not come to rest");
}
