# 08 Storing only the matter that exists

Every column used to read and write six layers, though most hold two or three. Now a pass touches only the layers that are in or next to its tile. **The results are the same to the last bit, and a step takes 18 to 71% less time.**

**Memory now follows the matter too.** Tiles own pages only for what is in them. A land of one million columns of sand, half of it under mud, needs 69 bytes per column instead of 318.

Measured on 23 December 2026, RTX 4090. Prototypes were scratch work and are not in the repository.

## What is built

- **One plane per number.** All 256 heights of the sand in a tile lie together, then all the heights of the mud, and so on.
- **Notes per tile.** Each tile keeps a bit for every layer and every carried good it holds, renewed each step. A pass reads its tile's notes, with its neighbours', and skips the rest.
- **One rule keeps it safe:** a plane outside the notes holds only zeros.
- **One place in the code.** The laws ask for a column and hand it back. They do not know how it is stored. See "storage" in `src/matter/src/matter.wgsl`.

- **Pages from a pool.** A tile takes a page when something appears and hands it back when it has gone. Working numbers get pages only while a tile runs.

The times below are from before the pool, which is described [after them](#the-page-pool).

| One million moving columns | Before | Now |
|---|---|---|
| All six layers | 1.57 ms | **1.29 ms** |
| Sand, mud, water | 1.44 | **0.76** |
| Sand, water | 1.42 | **0.64** |
| Sand | 1.19 | **0.35** |

| Whole worlds, ms per step | Median | 95% | 99% | Worst |
|---|---|---|---|---|
| 1.0 million, all six moving: before | 1.57 | 1.59–1.81 | 1.83–1.93 | 2.11–2.15 |
| now | **1.27** | 1.29–1.30 | 1.52–1.62 | 1.74–1.77 |
| 16.8 million, 1.1 million awake: before | 1.63 | 1.66–1.86 | 1.97–1.99 | 2.12–2.14 |
| now | **1.00** | 1.01 | 1.24–1.32 | 1.45–1.53 |
| 16.8 million, asleep: before | 0.29 | 0.30 | 0.31–0.32 | 0.53–0.54 |
| now | **0.23** | 0.24 | 0.25–0.26 | 0.25–0.26 |

**Same bits:** every height, carried good and speed was compared in five worlds, and at 1, 20 and 60 seconds on the island. All 51 tests pass, and the island pictures are the same files.

My estimate had been up to 0.5 ms for three layers. Measured, it is 0.68 ms.

## The page pool

| | Before | With the pool |
|---|---|---|
| 1.0 million columns, all six layers moving | 1.27 ms | 1.32 ms |
| 16.8 million, 1.1 million awake | 1.00 | 1.02 |
| 16.8 million, asleep | 0.23 | **0.21** |
| Bytes per column, room for everything | 308 | 318 |
| Bytes per column, 1 million of sand, half under mud, 256 tiles awake | 308 | **69** |

So it costs 2 to 4% when busy and saves 10% at rest. The slowest steps varied too much between runs to compare: 1.8 to 2.3 ms.

**How much room?** `World::new` still sets aside enough for everything. `World::within` takes a `Room`, and `Room::enough` works one out from what is there.

**When room runs out, the whole world pauses.** Before anything moves, a step checks that there is room for all it could ask for. If not, it does nothing. `World::usage` tells you, and `World::grow` lets it go on. A test makes a world run short again and again: it ends in the same bits as one that never did. After growing, edit lists must be made again, and one step must run before the next edit.

**Edits when room is short.** There are two kinds of list, and you choose:

| | If some of it does not fit |
|---|---|
| `World::edits` | **Partly done.** Each column gets all of its edit or none. `Ledger::refused` counts those that got none |
| `World::edits_whole` | **Not done at all.** Nothing changes or is booked, and `refused` rises by the whole list |

A paused world refuses both. Pages fetched for a refused list are handed back in the next step. Until 23 December they stayed with the sleeping tile, so repeated refusals could fill the pool.

**Not built:** something that decides by itself to grow, or to store quiet ground more coarsely. Today the program using the engine must call `grow`.

**What changed in the results.** Five test worlds are the same to the last bit. The island is not, and the reason is two old faults. A tile that woke read the moves of its last run, however long ago. A running tile read old trial speeds from a sleeping neighbour. Both now read as zero. With only those two repairs, the old engine gives the same bits as the pool at every step checked.

## Schemes compared before building it

One workload for all: eight materials that spread to their neighbours, 4.2 million columns, 2 to 5 materials in each. All five ended in the same state with no mass lost.

| Storage | Median | 95% | Worst | Bytes per column |
|---|---|---|---|---|
| Fixed slots, side by side | 0.287 ms | 0.31 | 0.68 | 32.0 |
| Fixed planes with notes (built) | 0.091 | 0.11 | 0.42 | 32.0 |
| **Pool, exactly the planes a tile needs** | **0.093** | 0.11 | 0.44 | **12.3** |
| Pool, room for 1, 2, 4 or 8 | 0.120 | 0.14 | 0.15 | 15.1 |
| Packed columns, each its own length | 0.124 | 0.13 | 0.48 | 11.1 |

Worst cases came with other programs running, so they say little.

- **Exact planes win.** They cost 2 to 3% more time than fixed planes and use 62% less memory. In a world of one million columns that fits the cache, the extra time is about 10%.
- **Size classes lose on both counts.** They waste room, and a column's numbers lie side by side, so empty ones are read as well.
- **Packed columns** save a little more memory but take a third longer.

**Fragmentation is not a problem.** All pieces are the same size, one plane of 1 kB, so any free one will do. With every plane of the speeds and flows at a random address, the real engine was 1% slower at most, with the same results.

**Repeatability.** Which page a tile gets may differ between runs. The results do not, as long as no law ever looks at an address.



## Toward matter in any place

A column is only one way to write matter down. The long-term unit is a **piece**: a material, where its bottom is, how thick it is, and what it carries. Gaps are what no piece covers.

A small prototype on the processor tried this:

| Test | Result |
|---|---|
| 200,000 random digs, inserts, splits, joins and moves | Off by 0 units; pieces never overlap |
| Side contacts between two columns of `a` and `b` pieces | Never more than `a + b − 1` |
| Water in a cavern, poured into one chamber | Finds the same level in both, off by 0 |
| The same with a low tunnel that fills to its roof | **Fails:** water is pushed into the rock. Since solved in a further prototype ([09](09-representations.md#pressure-in-filled-passages)) |

What this shows:

- **Storage and bookkeeping work** with gaps and repeated materials.
- **Full passages need pressure.** A free surface decides its flow locally. A filled tunnel does not: the whole connected body of water must be solved together. No storage scheme avoids that.
- **Contacts form a network, not a chain.** One piece can touch several beside it. The fast solver still works up and down a column. Sideways contact between solid pieces needs a further method.
- **Order must come from place.** Today the engine fixes it by material. Two rules still lean on names: the order of the six, and snow and water changing places. Heavy liquids sinking into light ones no longer does ([09](09-representations.md#named-materials-in-todays-engine)).

### The storage contract

1. A piece owns its mass, heat and goods. Nothing is owned twice.
2. Laws ask for the pieces at a place and for the contacts between them. They never ask for a slot or an address.
3. Slot numbers mean nothing. Order comes from height, and height from the laws.
4. Digging, adding, splitting and joining move whole units. Joining needs the same material, and adds up what is carried.
5. Changing from one form to another, such as column to volume, must give the same totals.

### Steps

1. **Page pool** for planes. Done.
2. **Slots that name their material,** with order from height. Replaces the three rules above by weight and strength.
3. **Gaps,** with pressure for filled passages.
4. **Other forms** where columns do not fit, such as overhangs that lean or matter that rolls over. [09](09-representations.md) has a first experiment.

## Known before

Layered height maps with air gaps have been used to erode terrain into overhangs, arches and some caves ([2024 paper](https://diglib.eg.org/bitstream/handle/10.2312/vmv20241211/vmv20241211.pdf)). Stacks of materials are an old and compact form for terrain ([Beneš, 2001](https://www.cs.purdue.edu/homes/bbenes/papers/Benes01SCCG.pdf)). GPU allocators suffer from threads fighting over shared state ([survey, 2021](https://ppopp21.sigplan.org/details/PPoPP-2021-main-conference/35/Are-Dynamic-Memory-Managers-on-GPUs-Slow-A-Survey-and-Benchmarks), [Ouroboros](https://www.tugraz.at/fileadmin/user_upload/Institute/ICG/Downloads/team_steinberger/Publications/Ouroboros.pdf)). All read as summaries.

## Not measured

- **Memory traffic itself.** No hardware counters were available, so it is inferred from times and record sizes.
- **Bricks of volume cells.** They need other laws of flow, so no fair comparison on the same workload was possible.
