# Verification (25 Dec 2026)

`cargo test` in `Z:\matterbaby`: 85 passed + 3 RED ignored (F1 EOS, F4 NGF, F5 elastic), 0 failed.

P2G momentum-conserving particle transfer added (`src/particles.rs`, measured |Δp|<1e-9). Full MPM solver (F/stress, ghost-fluid, DP) remains future work; gates stay red honestly.

```
test result: ok. 85 passed; 3 ignored (RED); 0 failed
```
