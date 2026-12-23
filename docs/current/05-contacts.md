# 05 How touching layers drag each other

Layers used to brake against the fixed ground, so snow hung still while the sand under it slid away. Now each layer pushes on its neighbour, and the neighbour pushes back equally. Measured on 23 December 2026 on an RTX 4090.

**In short:** the physics is fixed and tested, and wrong answers are now rare. The usual case and the worst case, every column moving, both took about 1.6 of 2 ms with this solver. Skipping empty layers has since cut that to 1.0 and 1.3 ms ([08](08-storage.md)).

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

1. **Start** from what slipped in the last step, and which way. The old speeds say so, so this needs no memory.
2. **Fold,** top down: work out what each body and its load make the one below feel. Friction always points against the slip, so it also resists a turn of the slip. Counting that is what makes the method fast.
3. **Unfold,** bottom up: decide which contacts stick and get the speeds.
4. If any contact changed its mind, put contacts right one by one and repeat, up to six rounds.
5. If it is still unsettled, weaken all pushes by one common share until no motion energy is gained.

Step 5 keeps pushes equal and opposite, so momentum holds even when the answer is not finished.

### Methods compared

100,000 deliberately hard stacks; share more than 1 mm/s off:

| Method | 4 rounds | 16 rounds |
|---|---|---|
| One contact at a time (usual in physics engines) | 45% | 30% |
| Guess the friction as drag, then refine | 40% | 11% |
| **Folding** | **5%** | – |

Folding alone sometimes gained energy. With steps 4 and 5 it never did in any variant tried.

On 60,000 realistic stacks, share more than 1 cm/s off after two, three and four rounds:

| Fold | 2 rounds | 3 | 4 |
|---|---|---|---|
| Direction of slip held fixed (first version; 20,000 stacks) | 1.76% | 1.00% | 0.84% |
| **Slip free to turn (now)** | 0.37% | 0.007% | 0.000% |
 The weakness of the one-at-a-time method with very unequal masses is known ([ADMM paper, 2021](https://air.unipr.it/retrieve/e177fbc7-51f0-50b0-e053-d805fe0adaee/IJNME_admm_2021.pdf)).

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

**GPU against the reference**, share more than 1 cm/s off: none of 100,000 realistic stacks, 0.22% of hard ones. The first version had 0.51% and 1.67%. Hard stacks put 0.1 kg beside 10 tonnes, where the light body can be far off (worst 34 m/s). The reference obeys the law to 0.00001 m/s, but did not fully settle on 52 of 50,000 hard stacks.

## Cost

Median milliseconds per step on a quiet GPU. "Before" braked every layer against the ground. "First" is the first coupled solver, commit `f2c7239`.

| World | Friction: before, first, now | Whole step: before, first, now |
|---|---|---|
| 1.0 million columns, all moving | 0.20, 1.11, **0.39** | 1.62, 2.30, **1.57** |
| 16.8 million, 1.1 million awake | 0.25, 0.29, **0.28** | 1.78, 1.61, **1.57** |
| 16.8 million, asleep | 0.004 in all three | 0.26, 0.29, 0.29 |

"Before" was timed on another day with other programs running, so compare it loosely. In the best run, 5% of steps took over 1.8 to 1.9 ms and 1% over 2.1 ms. When another program uses the GPU, steps go well over 2 ms.

**What won the time back.** The solver kept its numbers in slow memory, because its loops hid from the compiler which one was needed. With every place in the stack written out, they stay on the chip, and friction takes a third of the time. The mathematics is unchanged. [07](07-execution.md) has the measurements.

**Then accuracy was cheap.** Six rounds and a stricter finish cost 0.02 ms:

| Setting | Real stacks wrong | Hard stacks wrong | Friction |
|---|---|---|---|
| Four rounds, as before | 0.01% | 0.49% | 0.37 ms |
| **Six rounds, stricter (now)** | **0.00%** | **0.22%** | 0.39 ms |
| Eight rounds, stricter still | 0.00% | 0.14% | 0.42 ms |

- **Memory:** unchanged, 308 bytes per column.
- **Sleep check:** uses the same contact law and costs 0.05 ms, from 0.02.

## Lava depth

Lava heat is now counted from the melting point, not from 0 °C. The limit rose from 51 m to **390 m** at 1150 °C. Lava 1 to 380 m deep matches the exact temperature within 0.001 °C.

The limit is smaller, not gone. Removing it needs 64-bit heat for lava. Heights are safe up to 1600 m above a tile's floor, with floors up to 500 m apart. Both limits are refused at the start and reported if reached later.

## Known faults and limits

- **Lava falling steeply onto mud spreads square. Not solved.** After 8 s with 0.25 m cells it reaches 27 m along the grid and 30 m across it. A skipped test, `a_thin_skin_on_mud_spreads_round_on_coarse_cells`, keeps the fault in view.

  This page used to say that halving the cells halves the error. **That was wrong.** Measured in all directions, as the four-sided part of the edge's reach:

  | Case after 8 s | 0.25 m cells | 0.125 m | 0.0625 m |
  |---|---|---|---|
  | Steep 3 m heap on mud | −1.12 m | −0.94 m | **+0.92 m** |
  | Gentle heap on mud | −0.07 m | −0.08 m | −0.02 m |
  | Steep heap on rock | −0.06 m | 0.00 m | – |

  So the fault needs both a steep collapse and mud. Neither alone shows it. For the steep heap the mean reach does not settle with finer cells either (27.8, 29.8, 26.8 m), so its result there should not be trusted. The gentle heap's reach still grows a little (16.5, 16.6, 16.8 m). The steps were cut along with the cells. The cause is not known, and no correction for lava was added.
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
- [Fast Newton methods for the group fused lasso, Wytock and others 2014](https://proceedings.mlr.press/r12/university14f.html): **the same kind of equation**, from statistics, with a fast Newton method. Summary only. So the mathematics is known. Using it for layers of ground on a GPU may be new; I have not searched enough to say.
- The step for the slip speed is the one Moré and Sorensen use for trust regions. From general knowledge.
