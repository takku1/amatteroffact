# From Dust's engine (Galileo) vs matterbaby — a technical comparison

**Dec 24, 2026 · Question asked:** does the engine behind *From Dust* (Ubisoft Montpellier, 2011; designed by Éric Chahi, simulator lead Ronan Bel) contain math matterbaby should steal, where is matterbaby already ahead, and which of From Dust's dead ends are warnings?

**Source-quality note, up front.** From Dust's simulator — named **Galileo** — was presented exactly twice in technical venues: GDC 2010 ("Creating a High-Performance Simulation: An Interactive Dynamic Natural World to Play With," Bel & Chahi) and SIGGRAPH 2011 ("Developing the interactive dynamic natural world of 'From Dust'," Bel & Vimont). The GDC recording/slides are members-only; the SIGGRAPH publication is a one-page talk abstract. **No equations, grid dimensions, or cell sizes were ever published.** So below, every From Dust claim is labelled: **[D]** documented by a developer/primary source, **[B]** documented behaviour (gameplay, press demos, post-release reverse engineering), **[I]** inference from behaviour — labelled as inference, never dressed as fact. Anyone who quotes you Galileo's cell size is making it up.

**Matterbaby claims** cite the Dec 23 forced-list audit (`forced-list.md`, items A1–A10, B1–B6, C1–C10, D1–D7) and the Dec 24 review (`review-2026-12-24.md`) against current source.

---

## What Galileo actually was, as documented

- A **dedicated simulator layered on Ubisoft's LyN engine**: "a 'From Dust' specific simulation dedicated to terrain, water, vegetation and their interactions with one another" (Brunier, producer) **[D]**. The GDC abstract names its subsystems exactly: "flowing water, lava, erosion, sedimentation and vegetation" **[D]**.
- **CPU, not GPU.** "Natively implemented in SIMD 128 bits and fully multithreaded (entirely with SPU on PS3)" **[D]**. A contemporary account of the architecture: fluids simulated on CPU, geometry/textures built on the fly and uploaded to the GPU for rendering **[B]**.
- **Fixed-rate world: 30 steps/second**, decoupled from rendering; at higher frame rates terrain/water heights are interpolated between world steps (the original PC build is capped at 30 fps; post-release recompilation projects document the fixed 30 steps/s world explicitly) **[B]**.
- **Layered single-surface columns**: rock, soil/sand, water, lava, vegetation as interacting layers over a heightfield **[B]**. Internal layout unpublished.
- **Small worlds.** Islands, not continents; "a compact simulation grid rather than a vast open world" is the secondary literature's summary, and no developer source contradicts it **[B]**. Grid resolution: **never published**.
- **Two years of iterative tuning** before it converged, with values that "would take days to find" for a single behaviour (Chahi) **[D]**. The method, in Chahi's own words: "We can't do special cases in the simulation. It is very simple rules… You create the situation, you let the simulation run, and you just observe how it evolves. If it looks wrong…" **[D]** — judged by eye, against no experiment.

That last quote matters: Galileo's *philosophy* is the same as matterbaby's ("very simple rules," "no special cases," emergence over scripting). The difference is everything they built underneath the philosophy — and everything they didn't have to.

---

## 1. State representation

Both engines are, at bottom, **one surface per (x, y) column, with materials stacked in layers**. From Dust: rock base, soil, water, lava, vegetation **[B]**. Matterbaby: `Column { rock, h: [i32; 6] }` — rock plus six fixed-order loose slots, plus goods planes (soak/brine/cement) owned by the grain slots (forced-list A1/A2/B1; Dec 24: porosity is now per-material data, plane ownership is still slot structure).

What follows from the shared shape:

- **Neither can represent an overhang, a cave, or a second surface.** This is matterbaby's B1, its sequenced-last structural forcing, and the gate for gaia's caves. It was *never From Dust's problem*: its fiction is islands in an ocean — a world with no undersides, no interiors, nothing under anything. From Dust is the existence proof that the single-surface limit only bites when the fiction demands interiors. Gaia's does; From Dust's didn't. That is the whole reason B1 is a research programme in one project and a non-issue in the other.
- **Layer order.** From Dust's stack order is implicit in its fiction (rock < soil < water, lava becomes rock) and, as far as any source shows, never had to be questioned **[I]**. Matterbaby's A1 — the six-slot order *is* the stacking law, layers can never trade places — is the same decision made explicit and therefore auditable. From Dust almost certainly has the equivalent forcing; it simply never had to confess it, because nobody was auditing and its material set never produced a visible wrong answer (mud thrown on lava is a gaia problem; in From Dust, lava on anything just wins, which reads as correct).
- **Where they differ:** matterbaby's state is *sparse and exact* — page-pool storage charges 69 B/column for typical resting ground vs 318 dense (doc 08), and every quantity is an integer micrometre with a mass/heat ledger. Galileo's state was dense arrays on a small grid, floats, with no conservation accounting anyone ever claimed. At From Dust's scale, dense-and-float is free. At 16.8M columns it is not an option. This is not a criticism of Galileo; it is the observation that the two engines' state designs are answers to different scale questions.

## 2. Fluid model & flow math

**Galileo's scheme was never published.** What the behaviour establishes **[B]**: water carries momentum — it sloshes, builds waves, and a tsunami arrives with the shoreline *drawdown* first ("it sucks the shoreline away long before it reaches land" — Gamereactor's eyewitness description of the shipped effect), which a pure equalisation/pipe model does not produce. The honest inference **[I]** is a velocity-carrying heightfield solver in the shallow-water family, not a flux-only pipe model. The tsunami itself is best understood as a **boundary forcing** — sea level driven at the map edge, run through the same solver, "no cheating" per the same report **[B]**.

Matterbaby: face fluxes with per-face speeds, an explicit scheme under a hard `COURANT = 0.5` half-cell cap (C1) — the cap is a CFL necessity, and its visible price (tall water piling into spikes, STATUS #9) is documented, not hidden. Mass is conserved to the integer.

Comparison, plainly:

- From Dust's water *looks* more like water at island scale — momentum and wave behaviour are the visible difference, and they come from carrying velocity as state, which matterbaby also does (face speeds). The gap is not the formulation family; it is that Galileo's tuning budget was spent making waves *read*, over two years, by eye.
- Matterbaby's water is *accountable*: every micrometre is somewhere in the ledger. Galileo's water can be evaporated by a god power and frozen in place by another — designed sinks and clamps that a bookkeeping engine cannot admit. Neither is wrong; they are different products. But note the direction of envy: gaia needs tsunamis, and From Dust proves a boundary-forced heightfield solver produces a convincing one. It does not prove matterbaby's solver will — matterbaby's wave behaviour at coarse cells is exactly where its documented artefacts live (square spreads, spikes). **The steal here is not a formula; it is a test case: a boundary-forced tsunami belongs in the atlas**, because it is the scenario where momentum-carrying either shows up or doesn't.

## 3. Erosion & sediment transport

Galileo names **erosion and sedimentation as separate subsystems** in its own abstract **[D]** — sediment is a transported quantity with its own bookkeeping, not a side effect of the water pass. The documented behaviour: flowing water erodes soil and deposits it elsewhere; rivers *emerge* ("flowing water and moving soil result in the emergence of rivers") **[D]**; sediment accumulates in lakes **[D]**.

And then the one genuinely elegant piece of math in the whole engine, documented twice:

> "Lakes at the base of a volcano accumulate sediment, which increases their viscosity" **[D]** — and at GDC Europe: mud was not a material they built; "they used the concept of mud to come up with a cheap solution. Mud is created by combining the viscosity of water with sediment (soil in water). When they adjusted only the parameters of water and soil, it allowed them to create mud." **[D]**

**The carrier's rheology is a function of its sediment load.** One flow law; water, silty flow, and mud are points on a concentration curve. No mud slot, no mud branch, no per-name code.

Matterbaby today (A4, Dec 24 state): the entrainment threshold is now physics — Manning bed shear vs the carried species' `lift_pa` from the materials file — but it is still **water only, CARRIED slot only, with carrying capacity a fitted 30% of water depth**, instant dump when the carrier vanishes, and STATUS #4 admits erosion has still never been compared against an experiment.

**This is the comparison's clearest verdict.** Matterbaby has the better threshold (a stress, from data, vs Galileo's unpublished and certainly tuned one) and the worse capacity law (a typed fraction of depth). Galileo's mixture rheology is exactly the missing half: make the carrier's effective viscosity / Manning n a function of carried concentration, and capacity stops being a constant — transport chokes as the flow loads up, which *is* the physics of why capacity exists. Where it lands: the `commit`/carry path in `matter.wgsl` (Dec 23 numbering :816-827), reading the CARRIED plane it already maintains, writing into the flow properties it already computes. Marginal cost: a few arithmetic ops inside a pass that already runs — the same near-zero-cost profile that made A4 the forced list's #1 fix. It also generalises the pair for free: a lava flow carrying rubble is the same law with different file numbers, which is the A4 end-state ("any flow over any loose grains") reached by the rheology door instead of the enumeration door.

What not to copy: Galileo's erosion was validated by eye over two years of tuning. Matterbaby's dam-break number (0.22% mean depth error, doc 01) is a standard Galileo never attempted. Steal the law, keep the atlas.

## 4. Thermal / phase change

Documented From Dust behaviour **[B]**: lava cools into rock — in air slowly, on contact with water fast, with steam and an "instant crust" at the contact; cooled lava rock is the one erosion-proof material; lava ignites vegetation; water jellified by a god power is a phase clamp, openly a game device.

Matterbaby's `warm()` (A3) is, per both reviews, now **the largest block of typed outcomes in the engine**: covered-lava cooling at a fitted `1000.0 * temp`, snow sun-melt `0.3 * sun_w + 15.0 * air_c`, a `q[WARM] / 8` siphon, sun-drying in a typed priority order where mud blocks drying by name. The Dec 24 review's next-move #4 is per-species heat curves in `warm()`, which is also the precondition for ground that can insulate and freeze (D2: heat never crosses columns at all today).

What does Galileo offer here? **No formula — its lava cooling was as tuned as matterbaby's, and less honestly labelled.** But it offers the *target behaviour*, sharply: the signature interaction of the entire game is **crust at contact** — phase change localised to where two phases touch, proportional to the contact, immediate. That is a specification for what A3's rewrite must produce emergently: a contact-exchange term (heat flux across a shared face/column boundary ∝ contact area × ΔT × a coefficient from the materials file) feeding the exact heat ledger matterbaby already keeps, with phase change falling out of per-species heat curves. If the rewrite is right, crust-at-contact appears unscripted, the way mud appears in Galileo. If crust has to be special-cased, the rewrite failed. From Dust's contribution to A3 is not math; it is the acceptance test.

One more honest note in the other direction: matterbaby's uncovered-lava branch is already honest Stefan–Boltzmann radiation with emissivity as data (A3 notes this; Dec 24: emissivity is now `mats[LAVA].glow` in the file). Galileo has nothing published that is even that principled. On thermal *rigour*, matterbaby is ahead; on thermal *behaviour coverage* (contact quench), it is behind.

## 5. Vegetation / secondary systems

From Dust's vegetation, as documented **[D]/[B]**:

- A per-cell growth state that **propagates across soil** — spread is local, from existing vegetation and from villages; it cannot cross rock, deep water, or scorched ground; desert soil must be wetted first **[B]**.
- **Maturity matters**: "the longer the place will stay without being stressed, the more it will be resistant because there will be more trees" (Chahi) **[D]** — vegetation density/maturity is an accumulated quantity, not a boolean.
- **Fire is a spreading front through the vegetation field** that burns until it reaches water **[D]**; burning resets the field; the green↔fire cycle is a designed rhythm of the game.
- Special plants close loops with the physics: water-storing trees that burst when heated, explosive plants **[B]** — vegetation as stored water/fuel in the matter economy.
- Vegetation feeds back into the ground's behaviour: vegetated soil is the erosion-resistant, fire-carrying surface; bare soil is neither **[B]**.

Matterbaby has **no secondary system at all** — no vegetation, no fire, nothing that lives on top of the matter state. Gaia will eventually need at least vegetation (it is a planet sim with a biosphere-shaped hole).

**Verdict: steal the architecture, not the rules.** Galileo's vegetation is the template for how a secondary system should attach to a matter engine:

1. **One scalar field per column** (density/maturity), page-pool priced like everything else — pay-for-presence, asleep with its tile.
2. **Local propagation rules gated on physics variables the engine already has** — substrate present (a loose slot of the right family), moisture (matterbaby's soak plane and water proximity are already state), temperature (the heat ledger). No new sensors; the field reads the matter, the matter doesn't know the field exists.
3. **Feedback through existing material properties only** — vegetation's physical effect in Galileo is that it changes what the surface *does* (erodibility, flammability). In matterbaby terms: a multiplier on the erosion threshold (`lift_pa` path) and a fuel load for a fire front — properties, not a parallel physics.
4. **Run it on the slow clock.** Matterbaby already integrates heat/minerals/groundwater at `SLOW = 64` (B4). Vegetation growth and fire spread are slow-pass citizens by nature; Galileo ran its whole world at 30 Hz because its world was small — at 16.8M columns, a secondary field on the slow clock inside sleeping tiles is the difference between affordable and absurd.

What not to steal: the *pacing* rules. Fire resistance growing with age, villages as growth sources, coverage as a win percentage — those are game design wearing physics clothes, tuned for a mission rhythm. In gaia, vegetation gated on anything but substrate/moisture/temperature would be a typed outcome with leaves on it.

## 6. Interaction / editing model

From Dust has exactly one verb: **the Breath** — a spherical volume that captures matter (soil, water, lava, vegetation), carries it (capacity-limited), and deposits it **[D]/[B]**. The world editor underneath had add / remove / smooth brushes **[B]**. Every edit is a *relocation of booked matter* — the Breath doesn't create soil, it moves it; the god is inside the conservation law even when the powers (jellify, evaporate) are not.

Matterbaby's interaction surface is different in kind: edit lists into the engine, `ask.rs` queries out (`view()`/`along()`/`at()`/`surface()`/`flows()`, Dec 24), a contact solver for solid **things** that rest on, press into, and — since doc 23 — *displace* matter with the displacement booked as load. Play3d already does "dig with booked mass" and found, in its first day, the cost datum that matters: whole-world readback per frame is 4–5 ms.

Comparison:

- **The Breath is the right edit contract, and matterbaby is already converging on it**: edits as booked mass transfers (capture volume → carry → deposit), never set-height calls. Worth stating in the gaia-facing library contract explicitly, because the alternative (a `set_terrain` API) is how engines quietly break their own ledger. From Dust is the shipped proof that a single relocation verb is a complete interaction vocabulary for a matter world.
- **Where matterbaby is strictly ahead:** From Dust has no bodies. Villagers are agents walking on the surface; nothing rigid presses, floats, displaces, or bears in Galileo's matter. Matterbaby's things — contact solver with measured wrong-answer rates (0.51% → 0 in 100k stacks, doc 05), buoyancy against known values (draft errors at the third decimal, doc 23) — are an entire interaction category Galileo never attempted. The Dec 24 bearing-capacity faults (STATUS #18/#19) are what attempting it honestly looks like.
- **The smoothing brush** is the one editor primitive matterbaby lacks an analogue for: relax-toward-repose as an edit. Cheap, occasionally exactly what a game (or a test scene) wants, and expressible as booked local transfers. Minor, but real.

## 7. Determinism & exactness

Galileo: multithreaded, SIMD floats, no published determinism claim of any kind, and no evidence anyone on the team ever wanted one. The marketing line ran the other way — "no two playthroughs of a map look the same" was a *feature* **[B]**. Evaporation deletes water by design; jellify clamps it by design. Conservation was never the pitch; *liveliness* was.

Matterbaby: integer micrometres, an exact mass/heat ledger, deterministic `whole()` rounding chosen *because* random rounding random-walks (C9), a `World::limits()` that counts every time a numerical limit acts (doc 12), and a determinism gate (STATUS #7) that has consumed serious forensic effort — 450 states, ~21,000 replays isolating a last-digit parting to GPU submission packing, "the GPU runs that line in two ways that round differently" (Dec 24 review, gate ①).

What the ledger bought matterbaby: verifiability. The atlas can convict a scene ("incorrect") because there is a fact of the matter about where the mass went; doc 19's partition work could *find* a self-load bug because renaming a material changed results measurably (14.7% → 3.2%). Galileo could never have run that experiment — in a float, tuned-by-eye engine, a 3% discrepancy is Tuesday.

What it cost: the entire integer/page-pool/limits apparatus, a determinism gate that is *still open* and now suspected to live below the API, and the standing temptation (named in the Dec 24 review) to promise bit-exactness the hardware won't keep. From Dust is the control case for the opposite trade: it shipped, beloved, with none of this — because a 20-minute mission on a small island never has to answer "where did the water go?" across a save file, a network, or a decade of planet time. **Gaia does have to answer that question. The ledger is not gold-plating; it is the product.** But From Dust sets the ceiling on how much exactness is *visible*: players perceived Galileo's water as miraculous with floats and sinks. Exactness beyond the ledger's needs (bit-exact things-scenes) buys nothing anyone can see — which is the Dec 24 review's recommendation #6 arriving from the other direction: publish the guarantee that's actually on offer.

## 8. Scale & performance approach

Galileo's performance story **[D]**: native SIMD 128-bit, fully multithreaded, SPUs on PS3, fixed 30 steps/s — and a *small world*. Every one of those choices is "make the dense problem fit the machine." It worked: a fully dynamic island at 30 Hz on 2011 console CPUs is a real achievement, and the CPU→GPU geometry/texture rebuild per frame was the accepted tax **[B]**.

Matterbaby's story is the opposite shape: GPU compute (WGSL), and the cost attacked *sparsely* — tile sleep by law (16.8M asleep = 0.23 ms vs ~1.6 ms awake, C3), page-pool storage (69 vs 318 B/col), build-time codegen of the sinking pairs and solver stack (C6/C7, measured +50% and +14–40% if done generally at runtime), slow physics on a 1/64 clock (B4). Its budget failures are documented in the same style (single steps to 5.2 ms in 6 of 73 scenes, STATUS #16, cause unknown).

The honest comparison:

- **From Dust bought richness by shrinking the world. Matterbaby is buying world size by shrinking the work per column.** These are the only two strategies anyone has; Galileo is what strategy one looks like executed perfectly, and its ceiling (islands) is the strategy's ceiling, not the team's failure.
- **The per-frame readback tax is the same tax in both engines, fifteen years apart.** Galileo rebuilt geometry/textures on CPU and uploaded; matterbaby's play3d measured whole-state readback at 4–5 ms/frame and `ask.rs`'s `view()` is documented "not for every step of a large world." The lesson transfers directly: the query surface, not the solver, is where a library version of this engine will bleed — and Galileo's answer (the sim *is* the render source, rebuilt wholesale each frame because the world is small) is precisely the answer that does not scale to a planet patch.
- **Fixed step rate as a product decision**: Galileo's hard 30 steps/s made its cost predictable enough to ship on three consoles. Matterbaby's step is likewise fixed; gaia's contract should say so, with the rate as a versioned parameter — From Dust's post-release history (a PC port capped at 30 fps, fan patches to uncap it, water behaviour changing above ~120 fps in the patched builds **[B]**) is the cautionary tale about letting the render rate and the sim rate drift into each other undocumented.

---

## The steals, ranked by physics per unit compute

1. **Sediment-load rheology (the mud law).** Carrier viscosity / Manning n as a function of carried concentration. Kills A4's fitted 30%-of-depth capacity, generalises entrainment to every flow/species pair, lands inside the existing carry pass at near-zero marginal cost. The single best idea in Galileo, and it is *documented*, not inferred. (§3)
2. **The vegetation architecture.** One scalar field, gated on substrate/moisture/temperature the engine already tracks, feeding back only through existing material properties (erodibility, fuel), running on the slow clock inside sleeping tiles. The template for *every* secondary system gaia will ever bolt on — and the discipline (feedback through properties, never a parallel physics) is the part worth stealing, not any specific growth rule. (§5)
3. **Disasters as boundary forcing.** Tsunami = driven sea level at the boundary; eruption = a source term. No disaster code paths. For gaia's contract: weather and events enter as boundary conditions and sources on the matter engine, or they don't enter. Plus its corollary test: a boundary-forced tsunami in the atlas is the sharpest available probe of whether matterbaby's momentum-carrying flow actually carries momentum. (§2, §8)
4. **The Breath as the edit contract.** All edits are booked relocations (capture → carry → deposit); no set-state API. Plus the one missing primitive: a relax-to-repose smoothing edit. Mostly already converged (play3d digs with booked mass) — the steal is making it a *contract rule* before gaia's consumers invent their own editors. (§6)
5. **Crust-at-contact as A3's acceptance test.** Not math — a specification. The `warm()` rewrite (per-species heat curves + contact exchange through the existing heat ledger) is done when lava/water contact crusts emergently, the way mud emerges in Galileo. If it needs a special case, it isn't done. (§4)

## Where matterbaby is already ahead — plainly

- **Conservation.** Exact integer mass/heat ledger vs floats with designed sinks. Not close.
- **Materials as data.** `earth.toml` with named, unit-checked, family-scoped fields vs two years of hand-tuning where single values took days. Galileo's parameter set *was* the engine; matterbaby's is a file with a provenance header that says "assumed, not measured."
- **Validation.** A 73-scene atlas with verdicts recorded against the project, dam-break at 0.22% — vs "create the situation, run it, observe." Chahi's method found the patterns; it could never have found doc 19's self-load bug.
- **Bodies.** A contact solver with measured error rates and displacement booked as load. Galileo has no rigid bodies in the matter at all.
- **Scale machinery.** Sleep-by-law, page pool, limits accounting — an entire discipline Galileo never needed and gaia cannot live without.
- **Radiation.** Matterbaby's uncovered-lava branch is Stefan–Boltzmann with emissivity as data. Galileo publishes nothing comparably principled anywhere in its thermal behaviour.

## Dead ends From Dust hit that matterbaby should heed

1. **Tuning-by-eye does not compound.** Two years of iteration where "every iteration not only provided solutions but also new problems," values taking days each — and at the end, the knowledge lived in the team's heads and died there. Matterbaby's atlas/materials-file/limits apparatus is the alternative, already built. Any future "just tune it until it looks right" pass is a regression to 2009, whatever it fixes this week.
2. **Single-title technology dies with the title.** Chahi, on the record: the technology is Ubisoft's, "we are required to use it for From Dust." Galileo was never reused, never published beyond two talks, and survives only as recompilation fan projects. This is the strongest external validation of matterbaby's Dec 24 end-state decision (versioned library, contract v2) — and the warning that the contract *is* the survival mechanism. A library whose interface is folklore is Galileo in 2013.
3. **Richness bought by shrinking the world is a one-way door.** Galileo's answer to cost was a compact grid. Gaia cannot take that exit; if vegetation/fire/secondary systems arrive with dense per-column costs, they will eat the sleep budget that makes 16.8M columns possible. Every secondary system must be page-pool priced and slow-clocked *on arrival*, or it is a scale regression wearing a feature's clothes.
4. **Sim rate and render rate, undocumented, will be "fixed" by strangers.** The 30 fps PC cap and the fan patches that broke water behaviour above ~120 fps are what an undocumented rate coupling costs. Version the step rate in the contract now.
5. **A game-shaped engine answers game-shaped questions.** Galileo never needed persistence (authored levels, short missions), queries (one player, one screen), or determinism (no saves worth the name, no network). It is not a criticism — it is the reason "From Dust did it" is never, by itself, an argument. The three things matterbaby still owes (save/load, a per-point query surface that isn't a whole-world copy, a published determinism guarantee) are precisely the things its predecessor never had to build. There is no stolen shortcut for the remaining list. That list *is* the work.

---

## Sources

**From Dust / Galileo (primary and developer sources first):**

- GDC Vault, "Creating a High-Performance Simulation: An Interactive Dynamic Natural World" (Bel & Chahi, GDC 2010) — Galileo named; subsystems; SIMD/multithread/SPU. https://gdcvault.com/play/1013667/Creating-a-High-Performance-Simulation
- Bel & Vimont, "Developing the interactive dynamic natural world of 'From Dust'," SIGGRAPH 2011 Talks (abstract). https://history.siggraph.org/learning/developing-the-interactive-dynamic-natural-world-of-from-dust-by-bel-and-vimont/
- Destructoid, "GDCE 10: Chahi and Bel talk about Project DUST" — GDCE 2010 talk report; mud from water+sediment parameters; two years of iteration; multithreading detail. https://www.destructoid.com/gdce-10-chahi-and-bel-talk-about-project-dust/
- Game Developer (Gamasutra), "The Core Of From Dust" (Sheffield/Chahi interview) — "we can't do special cases," simple rules, observe-and-judge method, vegetation maturity/fire resistance, technology ownership. https://www.gamedeveloper.com/design/the-core-of-i-from-dust-i-
- Shacknews, "Chahi's 'Project Dust' Renamed 'From Dust'" — Brunier Q&A; LyN engine + dedicated simulation. https://www.shacknews.com/article/65199/chahis-project-dust-renamed-from
- Wikipedia, "From Dust" — development section (rules system, sediment-viscosity lakes, river emergence), release facts. https://en.wikipedia.org/wiki/From_Dust
- Gamereactor, From Dust preview — tsunami drawdown observed in the shipped simulation. https://www.Gamereactor.Eu/from-dust-preview/
- Hacker News thread on Intel's fluid-simulation series — contemporary account of CPU-side fluid sim with per-frame geometry/texture upload. https://news.ycombinator.com/item?id=2886929
- PCGamingWiki, "From Dust" — 30 fps cap; fan-patch behaviour. https://www.pcgamingwiki.com/wiki/From_Dust
- FromDustRecomp / FromDustDeck (2026 recompilation projects) — fixed 30 steps/s world, height interpolation between steps, `Galileo*.xex` module naming. https://github.com/gtguerreiro-max/FromDustRecomp · https://github.com/gtguerreiro-max/FromDustDeck
- SimGrammar, "From Dust" — mechanics decomposition (hydrology, fire spread, terraforming). https://simgrammar.com/game/from-dust/

**Matterbaby:** `forced-list.md` (Dec 23 audit, items A1–A10/B1–B6/C1–C10/D1–D7), `review.md` (Dec 23), `review-2026-12-24.md` — all in this folder; engine citations therein to `src/matter` (`matter.wgsl`, `lib.rs`, `ask.rs`, `materials/earth.toml`) and docs 01–23 / STATUS of takku1/matterbaby at HEAD `03977cae`.
