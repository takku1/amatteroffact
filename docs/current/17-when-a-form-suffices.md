# 17 When does a form suffice?

A cheap way of storing matter may be used as long as it can express what the matter does. **How can the engine tell, before anything goes wrong?** This page has the general frame and the first measured test, on ground at rest. Nothing here is in the engine.

## Three contracts

| Contract | Says | Where |
|---|---|---|
| **Matter** | What state must be kept: amounts, momentum, energy, history, contacts | [14](14-programming-model.md), [09](09-representations.md) |
| **Evolution** | How mechanisms move that state on, and what each one needs to know | [05](05-contacts.md), [12](12-time-steps.md) |
| **Representation** | Whether a form can hold and move that state well enough, here and now | This page |

**Each mechanism brings its own test.** It states the state it needs, a sign that can be worked out from the present form, the threshold, and how often the sign is wrong. The form suffices if no active mechanism objects.

| Mechanism | Possible sign | Tested |
|---|---|---|
| Ground: does it stand? | Can slices balance the load within its strength | **Yes, below** |
| Ground: how far does it give? | Error against a finer form | No |
| Water | Upright acceleration against gravity; steepness of the surface | No |
| Heat | Heat that flows inside one layer, against what crosses its faces | No |
| Reactions | Change within one step or one cell against the amount there | No |
| Cracks | Stress at a notch; what is still joined | No |
| Shape | Gaps, overhangs and repeats that the form cannot hold | No |
| Time | Error of a step; share of a stable step | Partly ([12](12-time-steps.md)) |

**Five errors that must not be mixed:** the law itself, the size of cells, the size of steps, unfinished rounds, and the form. The test below has no steps and no rounds, and all forms share one law and one grid. So what differs is the form.

## The test

400 random grounds, 8 m long, up to 2.4 m deep, on rock: slopes, banks, cuts and trenches, up to two loads, sharp or fading, mud to firm sand. Each was looked at in nine states, from a fifth of what it can bear to 1.6 times that: 3,600 states.

- **Truth:** the volume form gives way or not.
- **The simple form:** a column that moves as a block and remembers its sideways stress ([15](15-what-a-column-must-know.md)). It said the opposite of the truth in 814 states, and in 782 of them that the ground stands though it falls.
- **A sign is good** if it catches those, and seldom calls for more where the column is right.

Thresholds were set on one half of the grounds to miss about 1%, and judged on the other:

| Sign | Wrong verdicts missed | Finer form called for needlessly | Work |
|---|---|---|---|
| **Slices find a balance** | 1.3% | **19%** | One solve for the whole ground |
| **Wedge at each face:** does one side need more hold than its neighbour can give? | 1.0% | 47% | **Local:** two neighbours |
| Stress against strength | 1.8% | 70% | Local |
| How steeply the load changes | 1.8% | 77% | Local |
| Push against grip at the foot | 0% | 87% | Local |
| Steepness of the surface | 0% | 100% | Local; says nothing |
| The block's own balance | 0% | 98% | It cannot judge itself |

With the threshold that theory gives, 1, nothing had to be fitted:

| Sign | Missed | Needless |
|---|---|---|
| **Slices find a balance** | **0.2%** | 20% |
| Wedge at each face | 9.8% | 15% |

## What follows

- **A simple form cannot tell its own fault.** Something a little better must look over it.
- **The slice test is the best sign found.** It works at its natural threshold and in all these grounds.
- **It is not quite on the safe side.** I wrote that slices were never too strong. In 2% of the grounds they are more than 5% too strong, at most 14%.
- **The wedge is cheap and local** and could sort out the clear cases: at a threshold of 0.63 it lets half the states pass and misses 1%. The slice test would then judge only the rest. That chain has not been tried.
- Nothing here asks whether something moves, breaks or is near a player.

## What it does not show

- **Standing or falling is not everything.** Slices that find a balance need not have the right stress, give, history or next step. So the test is a sign, **not proof that the form suffices.**
- **The truth is coarse:** cells of 0.2 m. For six grounds it was worked out again with half the cells: 0.96 of it on average, but 0.67 in one.
- The column judged is the one with remembered stress, not the engine's present law.
- One kind of mechanism, two dimensions, made-up grounds. How often such states occur in a real world is unknown.
- **Cost on the GPU is unknown.** Whether the slice test can be done in patches, or carried on from the last step, has not been tried.

## Changing the form, and back

Not built. What must hold, from the [contract of storage](08-storage.md#the-storage-contract) and the agreement with Gaia:

- Amounts exactly; momentum, spin and energy by the account; shape, contacts, remembered stress, lasting strain and damage within stated bounds, or the change is refused.
- **No flicker:** call for more at one threshold, go back only well below it and after some time.
- The finer region reaches some way past where the sign speaks, since stress spreads.
- **Fine cells only where stress is steep.** At the edge of a sharp load 0.1 m gives 20% too little ([16](16-slip-inside-ground.md)); a whole region of millimetres is not needed for that.

## Next

1. The chain of wedge and slices, and the slice test in patches: what is missed, what it costs.
2. The volume form in motion, as truth for how far ground gives, and for unloading and loading again.
3. The same test for a second mechanism, water, to see whether the frame holds for more than ground.

Run: `py -3 admit.py 400` in `research/slip`, 2 min. [Output](../../research/slip/results/admit.txt).
