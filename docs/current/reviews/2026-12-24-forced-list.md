# Matterbaby prescribed-outcomes audit — the forced list

**Dec 23, 2026 · Scope & method:** `src/matter/` (lib.rs, matter.wgsl, contact.rs) read in full at main HEAD (post-rename, 9 commits); docs 01–09 + STATUS + atlas README cross-checked against source; research wing at lower depth. Every doc-09 "named materials" claim was verified in the shader — the table is accurate but **incomplete**: it misses the press() thresholds, the wet_grip anchor, the stands() constant, and the strength() saturation fractions (A5–A9). Headline: unlike gaia's Dec 20 audit, the forcing here is *concentrated at the edges* — contacts, sinking, and flow are genuinely property-driven; phase change, erosion, porosity, and things are where outcomes are still typed in.

---

## (A) FORCED — name-dependent, outcome-typed, or fitted to look right

**A1. The six-slot order itself, plus the one hard-coded swap.** `matter.wgsl:19` (RUBBLE=0…SNOW=5 *is* the stacking order), `lib.rs:13` (LAYERS=6); the swap: `next_up` `matter.wgsl:614`, the height-shuffling in `contact` `:627`, the hold multiplier `:645`, the stack reorder in `touch` `:665-667`. *Outcome forced:* layers can never trade places — mud thrown on lava ends up under it — except snow/water, which swap by name when snow "rests" on too-shallow water. The doc-09 table's own #1 item. **Confidence: certain** (docs admit it). *Scale:* the fix (place-ordered slots, doc 08 step 2) keeps the plane layout, so steady-state traffic is roughly neutral — but the written-out contact stack that bought friction 1.21→0.39 ms must be reworked. Expensive-but-viable; it's also the gaia caves gate, so it has to happen eventually (see B1).

**A2. The `k < MUD` porosity complex.** `gaps()` `matter.wgsl:415` — porosity is a fixed **2/5 of (rubble+sand) depth**, one fitted fraction for both materials, and *only* those two layers can hold soak/brine/cement at all. Same name-test at `:376,:395` (drive: soaked density bonus), `:464-467` (strength: cement + damp terms), `:634,:639` (contact: wet grip + Rankine), `:763-770` (settle: cargo shares). *Outcome forced:* mud can never be porous, lava/snow/water never hold groundwater goods; two materials with different real porosities share 0.40. **Confidence: certain** (doc 09 lists it as "Next"). *Scale:* generalizing = porosity as a material number + goods planes for any layer. The page pool already charges only for what's present (69 vs 318 B/col), so cost is pay-for-presence. **Cheap at scale — do early.**

**A3. `warm()` — phase change is a per-name script, not a law.** `matter.wgsl:1050-1148`. The whole pass is keyed on names: lava cooling (covered rate a flat fitted `1000.0 * temp`, `:1061` — the uncovered branch is honest Stefan–Boltzmann with emissivity as data), snow sun-melt `0.3 * sun_w + 15.0 * air_c` (`:1077`, both coefficients fitted), water↔air exchange with the same fitted `15.0` (`:1094`), a `q[WARM] / 8` siphon from water heat to snowmelt (`:1079` — an arbitrary eighth per slow step), sun-drying in a typed priority order (open water first, ground second, and *mud blocks drying entirely*, `:1099-1105`), dissolution allowed only on bare rock with no loose/mud/lava present (`:1110-1115`) with the solubility limit anchored to `mats[LAVA].rho` standing in for "rock density" (`:1106`), cement→rock conversion triggered at a fitted `0.36 * loose` (`:1130`). *Outcome forced:* melting, freezing, boiling, drying, dissolving exist only for the named species in the named slots, at fitted rates. **Confidence: certain** (doc 09's `warm` rows admit the name-dependence). *Scale:* the generalized form (one heat curve per species, doc 09's plan) costs one heat plane per *present* layer — page-pool affordable. The numbers are honest typical-values data; the forcing is the per-name code paths, and this is the single largest block of it.

**A4. Erosion is one named pair: water picks up sand.** `commit` `matter.wgsl:816-827`. Threshold is `mats[SAND].a`, settling `mats[SAND].b`, carrying capacity a fitted **30% of water depth** (`3 * (h/10)`), and when water drops to ≤ FILM all silt dumps instantly. *Outcome forced:* flowing lava entrains nothing, mud never erodes into a flow, capacity is a typed fraction. **Confidence: certain** (doc 09: "Water and sand — Easy"). *Scale:* **the highest physics-per-compute fix on this list** — generalizing to any flow over any loose grains is property reads inside a pass that already runs; marginal cost ≈ zero.

**A5. `press()` (things) runs on name lists and fitted thresholds.** `matter.wgsl:918` ("keeps its shape" = rubble/sand/snow/ice *by name*), `:921` (bearing cap `3.0 * slab` for mud-class layers — a fitted multiple), `:925` (standing on ice sets `mu = 0.05` outright, overriding data), `:940,:945` (a neighbour **0.6·dx** higher is a *wall*), `:908` (narrow things fall through a grain skin only if `k < MUD`). *Outcome forced:* STATUS problem #6 verbatim — a crate in mud stops dead at a cell edge because soft mud beside it counts as rigid (atlas scene 12, "Incorrect"). **Confidence: certain.** *Scale:* irrelevant to planet cost (≤256 things); the cost of fixing is design work, not compute. The 0.6 rule is the purest fitted threshold in the engine.

**A6. `wet_grip` is sand's curve, applied to everyone.** `matter.wgsl:427-430`: the damp-grip ratio is built from `mats[SAND].rho` specifically, with fitted 0.6/0.4 weights, then applied to rubble as well. *Outcome forced:* every granular material gets sand's wet-strength curve. **Confidence: certain** (missed by doc 09). *Scale:* free — the caller already has the layer's own rho.

**A7. `burden()` exempts WATER by name.** `matter.wgsl:453-456` (plus `stood()` `:334` and the `rests` construction in `walk` `:608`). Water never weighs on what's below it, justified in-comment as "it fills the gaps and lifts as much as it presses." *Outcome forced:* a modeling decision keyed on the name rather than on a property (liquid + connected). Defensible physics, typed implementation — and the whole snow-on-water machinery hangs off it. **Confidence: certain** it's name-keyed. *Scale:* property-basing it is free; touching it is risky, not expensive.

**A8. `strength()` name branches and fitted saturation fractions.** `matter.wgsl:460-470`: LAVA returns 0 by name; WATER's strength is `bond_pa * lock(frozen)` with `lock` locking slush at a fitted **0.4 frozen fraction** (`:442`); the cement term saturates at cement = **0.4 × loose** (`:466`) and the damp term at soak = **0.1 × cap** (`:467`) — three chosen fractions inside the one function every strength decision reads. **Confidence: certain.** *Scale:* zero — moving the fractions into material data costs nothing at runtime.

**A9. `stands()` uses one fitted friction (0.84) for all rock.** `matter.wgsl:433`: Culmann height from `tall(0.84)` regardless of rock kind, though strength itself varies by kind (`rock_pa[4]`), capped at 2000 m. *Outcome forced:* every cliff in the world fails at the same friction angle. **Confidence: certain.** *Scale:* free (one more per-kind number beside rock_pa).

**A10 (minor). The generic `a`/`b` material fields change meaning per material.** SAND.a = erosion threshold (`:822`), LAVA.a = viscosity–temperature coefficient (`:479`), LAVA.b = emissivity (`:1061`), SAND.b = silt settling rate (`:823`). The *schema* is name-keyed even though the values are data: adding a material means editing law code, not just adding a row. **Confidence: certain; reach: small today, grows with every new material.**

---

## (B) STRUCTURAL FORCING — the representation decides before physics runs

**B1. One stack, one top per column.** `lib.rs:129` `Column { rock, h: [i32; 6] }`. No gaps, repeats, caves, or overhangs are *representable* (STATUS #1) — this is A1's root and gaia's openings problem in miniature. *Scale:* interval stacks multiply per-column state; the page-pool discipline is the only thing that makes it affordable at ~16.8M columns, and doc 08's prototype shows the bookkeeping closes. **Expensive-but-viable; the one structural forcing that must eventually go.**

**B2. Four-neighbour stencil.** `matter.wgsl:18` (STEPS), all face passes axis-only. *Outcome:* grid artifacts — steep lava on mud spreads square (STATUS #2; measured *not* cured by refinement, cause unknown), crosses/lobes in slow flows (atlas). Notably, **no compensating fudge was added** — the artifact is reported, not papered over. *Scale:* an 8-neighbour stencil roughly doubles face work in the two hottest passes. At gaia scale that's real money for mostly-cosmetic gain. **Keep deliberately.**

**B3. Integer ceilings.** `matter.wgsl:87-88`: 1600 m above a tile floor, lava heat counting to 390 m at 1150 °C; excess refused at start, booked as STRAINED if built up. A consequence of µm/i32 exactness. *Scale:* the tile-floor trick already bought the headroom; 64-bit heat doubles that plane's traffic. **Keep.**

**B4. Slow physics on a 1-in-64 clock.** `SLOW = 64` (`matter.wgsl:84`): heat, minerals, groundwater integrate with dt×64 while motion runs every step — coupled events see a world up to 0.53 s stale. **Scale-forced, explicitly:** without it the slow passes cost 64× and the 2 ms budget is gone at planet scale. **Keep.**

**B5. Dissolved rock carries no kind.** SALT/BRINE are anonymous scalars (`warm` `:1106-1129`); doc 04 admits the consequence: dissolved rock always re-precipitates as the *local* rock — composition is erased in transport, an outcome typed in by an absent field. *Scale:* one more byte-plane where present. Cheap to fix, low urgency ("fix when a game needs it" is a fair call).

**B6. Thing limits.** ≤256 things, footprint within REACH=16 cells (`matter.wgsl:~865`; doc 06: ≤13 cells wide). API structure, not physics. Irrelevant at planet scale.

---

## (C) NOT FORCING — numerical necessities, honest data, and efficiency wins in disguise

- **C1. The half-cell speed cap** — `COURANT = 0.5` (`:81`), clamped at `:681-690`. CFL stability for the explicit scheme; non-negotiable in this formulation. Its *visible price* is real (tall water piles into spikes, STATUS #9 / atlas 34), but the generalized cure (implicit water) costs multiples of the entire step budget. **Scale-forced. Keep forever.**
- **C2. Contact solver: 6 rounds, then weaken all pushes by one common share** (`slide()` `:573-599`). Guarantees momentum + no energy gain when unconverged; measured 0.00% wrong on 60k realistic stacks. This is what "converged enough, provably safe" looks like. **Keep forever.**
- **C3. Sleep-by-law + its thresholds** — the wake check re-runs the motion law (generalized; the old strength-sum thresholds were *removed* for being fooled, doc 04). Remaining numbers (`lib.rs:114`: 60 quiet steps, 1000 µm/s water / 100 µm/s rest; doze stance deltas 50 µm / 1000 µm, `:1293`) are tolerances, not outcomes. **Scale-forced and the engine's biggest efficiency structure:** 16.8M asleep = 0.23 ms vs ~1.6 ms awake-everything. **Keep forever.**
- **C4. FILM = 50 µm "treated as absent"** (`:80`). A numerical cutoff with dozens of call sites; it doubles as a physical claim (sub-0.05 mm films don't exist). Borderline but honest. Keep, eyes open.
- **C5. Darcy caps** — rate ≤ 0.072/step and ≤ a fifth of free water (`:1181`). Explicit-scheme stability on the slow pass. Keep.
- **C6. Sinking is code-generated, not name-based** — `lib.rs:79-96` derives the pairs from rho/mu at shader-build time and regenerates when numbers change (`:502`). It *looks* like per-pair special-casing; it is the generalized density law, compiled. The runtime pair-loop version was measured at +50% of `drive` again. **Efficiency win in disguise — keep deliberately.** (Its one real limit is B1's: pairs must be stack-adjacent with nothing frictional between.)
- **C7. Written-out solver stack / build-time rule specialization** (STATUS decision; doc 07). Same class as C6: the math is unchanged, the compiler just sees fixed places. 14–40% step cost if done "generally" at runtime. **Keep.**
- **C8. The material table is data** (`lib.rs:104-122`): densities, friction, yield, viscosity, Manning, seepage, bond/snap/heal, rock strengths — literature-typical values (doc 01: "typical values, not fitted"), plus exact constants (latent heats 3.34 / 2257, Stefan–Boltzmann) and *derived* ratios: crack 2 rock → 3 rubble and cement 24/27 → 16 are mass-exact density ratios (2×2700 = 3×1800), not fudges. **Not forcing.**
- **C9. Deterministic `whole()` rounding** — chosen over random rounding because random errors random-walk (doc 04 measured it). Same-bits hygiene. Keep.
- **C10. The `press()` contact spring** (`:959`) — doc 06 states its stiffness is a numerical means only and its sag is subtracted from reported height. A solver device, not a ground property. Keep. (Its *interaction* with the press race is what throws things — that's a fault, D7, not a forcing.)

---

## (D) MISSING LAWS — absences, not forcings

- **D1.** Groundwater head ignores load (`wet_at` `:1205`: head = rock + loose × fullness) → water leaks *up* through mud (STATUS #8).
- **D2.** Heat never crosses columns; only lava/water/snow carry temperature; ground cannot insulate or freeze (STATUS #10; doc 02's next #1).
- **D3.** Erosion and healing read a layer's own speed, not its slip (doc 05).
- **D4.** Things don't rotate, touch each other, or submerge; snow doesn't pack under load (STATUS #11).
- **D5.** Total energy is tested never to rise but never booked (STATUS #4).
- **D6.** Cement strength ignores *where* cement forms, only how much (doc 02).
- **D7.** Things get *thrown* off failing ground (atlas 09/12/46/58) — emergent from the press spring + the known press-pass race (STATUS #6/#7). Nothing types the launch in; listed here so it isn't mistaken for a fudge.

**Research wing (marked research, lower depth):** points solver — the kept-part **fading at 5/s is an admitted chosen number** (doc 09: without it, +5.7% energy drift) and the merge margin is a chosen 5% hysteresis; intervals/order.py is genuinely name-free (passes its own rename test) — its failures (812-layer splintering, +0.9% energy steps, mirror asymmetry) are *missing join/seam laws*, not forcings; tunnel uses a kind-enum with data tables and one global REPOSE=0.7 — state-keyed simplification, and still orphaned with no Cargo.toml; filled-passages uses a chosen drag=0.3.

---

## The min-max read — physics gained per unit compute at gaia scale

**Fix first (highest leverage):**
1. **A4, erosion generalization** — near-zero marginal cost, unlocks entrainment for every material pair everywhere. Best ratio on the list.
2. **A2, porosity as data** — kills five name-branches at once, unlocks groundwater in mud; page pool makes the cost pay-for-presence.
3. **The data-ification bundle: A6 + A9 + A8's fractions** — each is moving an existing constant into Params. Zero runtime cost, pure generality.
4. **A3, per-species heat curves in `warm()`** — the biggest block of typed outcomes; moderate cost (one heat plane per present layer), and it's the precondition for ground freezing (D2) that a planet sim actually needs.
5. **A5, the 0.6·dx wall rule** — zero planet-scale cost (things are few), removes the most visibly wrong behaviour in the whole atlas.

**Keep forever, consciously:** the COURANT cap (C1), the solver's weaken-share finish (C2), sleep-by-law with its thresholds (C3), build-time codegen of pairs and stack (C6/C7), the 4-neighbour stencil (B2), the i32/µm ceilings (B3), and the 1/64 slow-pass cadence (B4). Every one is either a stability guarantee or the difference between 0.23 ms and >2 ms at 16.8M columns; their generalized versions buy little physics per unit compute.

**Sequence last, despite it being #1 in principle:** the fixed slot order (A1/B1). It's the gate for caves and overhangs in gaia, but it's the *only* forcing whose generalized form multiplies per-column state — do it after the page-pool discipline has proven itself inside gaia's patch, or the port carries the cost before the benefit.
