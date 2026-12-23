# 05 How touching layers drag each other

Layers used to brake against the fixed ground, so snow hung still while the sand under it slid away. Now each layer pushes on its neighbour, and the neighbour pushes back equally. Measured on 23 December 2026 on an RTX 4090.

**In short:** the physics is fixed and tested. The usual case still takes about 2 ms, with no room left. The worst case, every column moving, went from about 1.6 to 2.3–2.8 ms and is over budget.

Code: `slide()` and `contact()` in `src/matter/src/matter.wgsl`. Reference in double precision: `src/matter/src/contact.rs`. Tests: `src/matter/tests/contacts.rs`.

## The rule

At each face between two columns, every layer present is a body with mass `m` (kg/m²) and speed `a` before contact. Each contact has two numbers:

- **hold:** the largest push it passes on without slipping (friction, yield stress, bonds)
- **drag:** extra push per m/s of slip (viscosity, water tumbling over a bed)

With `r` the slip between a body and the one below, the push `s` over one step is:

| State | Push |
|---|---|
| Sticks, `r = 0` | whatever is needed, up to `hold` |
| Slips | `(hold + drag·|r|)`, against the slip |

Newton's second law gives the speeds: `m(u − a) = s_above − s_below`. There is exactly one answer, the one that makes `Σ ½m|u − a|² + Σ (hold·|r| + ½drag·r²)` smallest.

**Where the numbers come from**

- A contact slips where it is weakest: the foot of the upper layer or the top of the lower one.
- Two liquids in contact shear one after the other, so their resistances add like springs in a row.
- What a layer holds inside itself, such as a tall cut or uneven load on grains, is added after.
- A layer thinner than 0.05 mm is treated as absent.
- Snow in water too shallow to float it stands on what is under the water, a little lighter. Without this, a film of meltwater turned every slope into ice.

No rule names a pair of materials. The one special case is the snow and water order above.

## The method

1. **Fold,** top down: work out what each body and its load make the one below feel.
2. **Unfold,** bottom up: decide which contacts stick and get the speeds.
3. If any contact changed its mind, put contacts right one by one and repeat, up to four rounds.
4. If it is still unsettled, weaken all pushes by one common share until no motion energy is gained.

Step 4 keeps pushes equal and opposite, so momentum holds even when the answer is not finished.

### Methods compared

100,000 deliberately hard stacks; share more than 1 mm/s off:

| Method | 4 rounds | 16 rounds |
|---|---|---|
| One contact at a time (usual in physics engines) | 45% | 30% |
| Guess the friction as drag, then refine | 40% | 11% |
| **Folding** | **5%** | – |

Folding alone sometimes gained energy. With steps 3 and 4 it never did in any variant tried. The weakness of the one-at-a-time method with very unequal masses is known ([ADMM paper, 2021](https://air.unipr.it/retrieve/e177fbc7-51f0-50b0-e053-d805fe0adaee/IJNME_admm_2021.pdf)).

## Proof

| Test | Result | Exact |
|---|---|---|
| Snow riding on sliding sand, after 1 s | Both 1.962 m/s | 1.962 |
| Slippery snow on moving sand | Snow 2.4525, sand 1.9252 m/s | The same |
| Snow sliding over still sand | 0.9810 m/s; sand exactly 0 | 0.9810 |
| Lava riding on mud, both thick liquids | 0.2419 and 0.1148 m/s | The same |
| Snow over 1 mm of water, then afloat | 0.0498 and 0.1472 m/s | 0.0499, 0.1472 |
| 0.04 mm of mud between sand and snow | Speeds change by 0.0001 m/s | 0 |
| Snow bonds, of 200 | Riding 200, sliding 0 | – |
| Momentum lost, 100,000 stacks on slippery ground | 0.00002% at worst | 0 |
| Motion energy gained, 200,000 stacks | 0.00001% at worst (rounding) | 0 |
| Sleeping stack starts to move | Same check as never-sleeping, two cases | Same |

**GPU against the reference**, share more than 1 cm/s off: 0.51% of realistic stacks (worst 0.25 m/s), 1.67% of hard ones. Hard stacks put 0.1 kg beside 10 tonnes, where the light body can be far off (worst 70 m/s). The reference obeys the law to 0.00001 m/s, but did not fully settle on 52 of 50,000 hard stacks.

## Cost

Milliseconds per step. Old and new were run in turn, three times each. Other programs shared the GPU, so slow steps are noisy.

| World | Friction, old → new | Whole step, old → new |
|---|---|---|
| 16.8 million columns, 1.1 million awake | 0.25 → 0.28 | 1.78 → **1.85** |
| 1.0 million, all moving | 0.20 → 1.1–1.4 | 1.62 → **2.3–2.8** |
| 16.8 million, asleep | 0.004 → 0.004 | 0.26 → 0.29 |

| New engine, whole step | Median | 95% | 99% | Worst |
|---|---|---|---|---|
| 1.1 million awake | 1.83–1.87 | 2.3–3.1 | 2.5–3.5 | 2.8–3.6 |
| 1.0 million, all moving | 2.3–2.8 | 3.1–3.4 | 3.3–3.6 | 3.7–4.1 |

The old engine's slow steps with 1.1 million awake were similar: 95% at 2.3–2.5 ms, worst 2.6–3.1.

- **Memory:** unchanged, 308 bytes per column.
- **Why the busy case is slow:** neighbouring columns wait for the slowest stack among them. One round alone costs 0.65 ms.
- **Not taken:** three rounds would save about 0.2 ms, but more stacks would be wrong. A shortcut for single layers saved nothing.
- **Sleep check:** uses the same contact law and costs 0.05 ms, from 0.02.

## Lava depth

Lava heat is now counted from the melting point, not from 0 °C. The limit rose from 51 m to **390 m** at 1150 °C. Lava 1 to 380 m deep matches the exact temperature within 0.001 °C.

The limit is smaller, not gone. Removing it needs 64-bit heat for lava. Heights are safe up to 1600 m above a tile's floor, with floors up to 500 m apart. Both limits are refused at the start and reported if reached later.

## Known faults and limits

- **Lava on mud turns square on coarse cells.** After 8 s with 0.25 m cells it reaches 27 m along the grid and 30 m across it. Halving the cells and the step halves the error, so it comes from the grid. The limit was not loosened: the normal test now uses finer cells and stops at half the time, and a skipped test, `a_thin_skin_on_mud_spreads_round_on_coarse_cells`, keeps the original fault.
- **The proof covers contacts only.** Moving matter between columns is a separate step. Total energy is tested never to rise, not proven.
- **Erosion and healing** still use a layer's own speed, not its slip.
- **Water beside floating snow** is simplified: snow either stands or floats.
- **No proven bound** on the total error.

## Toward any shape of matter

The solver sees only bodies, masses and contacts, never layers. Folding needs them in a chain, though. Free regions touch in networks with loops, where folding does not work directly. The contact law, the one-by-one repair and the energy safeguard carry over; the fast part would need replacing. Nothing of this is built.

## Sources

- [Two-layer avalanche model, Fernández-Nieto et al. 2008](https://www.ipgp.fr/~mangeney/nietosubmarine2008.pdf): layered flow with dry friction. Summary only.
- [Layered shallow water, Audusse and others](https://arxiv.org/pdf/0901.3887): drag between layers solved at once. Summary only.
- [Contact solvers and unequal masses, 2021](https://air.unipr.it/retrieve/e177fbc7-51f0-50b0-e053-d805fe0adaee/IJNME_admm_2021.pdf). Summary only.
- The fold with stick and slip was worked out here and checked against its own equations. I did not search for whether it is new.
