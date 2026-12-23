# 03 Sources

**Read** means the relevant passage. **Summary** means only a search result's description, so check it before relying on it. The wider list on games, rendering and particles is in the local archive (not in this repository).

| Source | Used for | How read |
|---|---|---|
| [Cemented sand, Almajed et al. 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6362242) | Strength against cement content | Read; its literature figure was not readable |
| [Damp sand cohesion, 2026](https://reference-global.com/article/10.2478/acee-2026-0018?tab=article) | Damp strength, 2.5 to 7 kPa | Table, through a summary |
| [Sand and water on height fields, Su et al. 2023](https://par.nsf.gov/servlets/purl/10493926) | Closest existing work | Read in part |
| [Two layers losing stability, Castro et al. 2010](https://www.igpm.rwth-aachen.de/Download/reports/pdf/IGPM314.pdf) and [Chertock et al.](https://chertock.wordpress.ncsu.edu/files/2018/05/CKQW.pdf) | Layered flows can become unstable at the smallest scale | Summary |
| [Sandstone compaction, North Slope Alaska, 2011](https://file.scirp.org/Html/6810.html) | Gaps against depth: 0.47 at the surface, 0.29 per km | Summary |
| [Ice growing in rock, 2023](https://tc.copernicus.org/preprints/tc-2023-120/tc-2023-120.pdf) | Frost-cracking temperatures | Summary |
| [Snow-slab release, Guillet et al. 2023](https://www.arxiv.org/abs/2301.06296) | Bonds that break with slip | Summary |
| [Snow fracture, Gaume et al. 2018](https://link.springer.com/10.1038/s41467-018-05181-w) | One model from solid to flowing | Summary |
| [WarpFlow, 2026](https://egusphere.copernicus.org/preprints/2026/egusphere-2026-5446/) | Skipping quiet tiles on large floods | Read in part |
| [Layered shallow water with exchange, Audusse and others](https://arxiv.org/pdf/0901.3887) | Drag between layers solved all at once | Summary |
| [Two-layer avalanche model, Fernández-Nieto et al. 2008](https://www.ipgp.fr/~mangeney/nietosubmarine2008.pdf) | Layered flow with dry friction | Summary |
| [Contact solvers and unequal masses, 2021](https://air.unipr.it/retrieve/e177fbc7-51f0-50b0-e053-d805fe0adaee/IJNME_admm_2021.pdf) | Why one contact at a time converges badly | Summary |
| [Group fused lasso, Wytock et al. 2014](https://proceedings.mlr.press/r12/university14f.html) | Same kind of equation as the contact solver | Summary |
| [Quicksand, Khaldoun et al. 2005](https://www.nature.com/doifinder/10.1038/437635a) | People float at about the waist; force to pull a foot out | Summary |
| [Soft Walks](https://arxiv.org/pdf/2104.10898) and [its follow-up, 2022](https://arxiv.org/pdf/2209.10215) | Characters and footprints on soft ground in real time | Summary |
| [Forces in dry sand, Li et al. 2013](https://li.me.jhu.edu/wp-content/uploads/2013-Science.pdf) | A way to test bearing strength later | Summary |
| [Register spilling, NVIDIA](https://developer.nvidia.com/blog/how-to-improve-cuda-kernel-performance-with-shared-memory-register-spilling/) | Why the first solver was slow | Summary |
| [Megakernels Considered Harmful, 2013](https://research.nvidia.com/publication/2013-07_megakernels-considered-harmful-wavefront-path-tracing-gpus) | Special programs instead of one large one | Summary |
| [Sparse material point framework, 2026](https://arxiv.org/pdf/2605.28525) | Memory only where there is matter | Summary |
| [Layered height maps with gaps, 2024](https://diglib.eg.org/bitstream/handle/10.2312/vmv20241211/vmv20241211.pdf) | Columns with air gaps can form overhangs and arches | Summary |
| [GPU memory managers, survey 2021](https://ppopp21.sigplan.org/details/PPoPP-2021-main-conference/35/Are-Dynamic-Memory-Managers-on-GPUs-Slow-A-Survey-and-Benchmarks) | What makes allocation slow | Summary |
| [Tencent patent application US 2024/0338503](https://patents.justia.com/patent/20240338503) | Closest filed work | Summary; claims not read |
| [Erosion rates, US Bureau of Reclamation](https://www.usbr.gov/damsafety/risk/BestPractices/Chapters/D1-ErosionOfRockAndSoil.pdf) | Wear rates; sand is poorly measured | Rate table |

**From general knowledge, standard textbook forms:** Culmann, Dupuit, Darcy, Kozeny–Carman, Rankine, Mohr–Coulomb, Bingham, the infinite slope, latent heats and ice melting under pressure. Heat capacities, lava stiffening and snow density still need sources.

**Looked for and not found:** a published fix for grid streaks in layered lava models. One paper opened for it turned out to be about a different problem. The two fixes in the engine came from removing one ingredient at a time.

**Is the engine new?** Each law is established. I have not found all of them joined on one grid in real time with exact mass and heat, but the search was short.
