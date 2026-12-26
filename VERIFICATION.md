# Verification checkpoint at 622eb45

On native Windows Cargo 1.100.1 with RUSTC_WRAPPER unset, `cargo test --no-fail-fast` exited 0 with 128 passed checks. The count includes contracts and historical fixtures. See the [intake audit](ledger/test-audit.md) and [ownership checks](ledger/consolidation.md).

`cargo run --release --example hydro` exited 0. Each case has 1,000 kg of water initially at rest in a one cubic metre region, a free surface, slip walls and eight seconds of motion. Gravity is 9.81 m/s squared along the negative named axis. Temporal and spatial refinements are compared at equal duration.

| Records | h (m) | dt (ms) | Steps | Axis | Elapsed including diagnostics (s) |
|---|---:|---:|---:|---|---:|
| [PASS](runs/hydro-2-8000-2/verdict.json) | 0.5 | 1 | 8000 | Z | 0.194 |
| [PASS](runs/hydro-4-8000-2/verdict.json) | 0.25 | 1 | 8000 | Z | 1.085 |
| [PASS](runs/hydro-4-16000-2/verdict.json) | 0.25 | 0.5 | 16000 | Z | 2.088 |
| [PASS](runs/hydro-4-8000-0/verdict.json) | 0.25 | 1 | 8000 | X | 1.038 |
| [PASS](runs/hydro-4-8000-1/verdict.json) | 0.25 | 1 | 8000 | Y | 1.043 |

Across all 48,000 steps the largest RMS speed was 1.57e-18 m/s or less. Peak speed was below 1.74e-18 m/s, post-projection face divergence below 6.94e-18 /s and momentum magnitude below 1.52e-15 kg m/s. Computed pressure error, force density residual, algebraic residual, position drift, mass, cell density, occupied volume and mechanical and sensible energy changes were zero at recorded precision. This aligned linear solution does not establish an order of convergence. No curved boundary, oblique surface or dynamic free-surface validation is implied.

Each manifest records dirty=true because the examples directory also contained concurrent work. The tracked production source, hydro example and Cargo.toml matched 622eb45. See [equations, residuals and limits](ledger/pressure.md). The sealed test checks the pressure difference and gauge, the stratified test checks 19620 and 4905 Pa, and cycle checks unconfined fall separately.
