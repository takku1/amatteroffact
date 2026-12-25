# Independent oracle (CPU, no GPU, not the volumetric backend)

Ports the verified parts of `src/matter/src/contact.rs` (the `stack`/`wrong` solver
checked against `tests/contacts.rs::the_reference_obeys_the_laws`) as standalone
reference code. Runs without wgpu; checks the same Signorini-Coulomb equations
the volumetric contact must satisfy. A disagreement is a real finding, not a
re-definition.

Source: `Z:\gamematerialtest\src\matter\src\contact.rs` (verbatim logic, 2D [x,y] here).
Status: contact-sheet verified in source (0.51%→0% in 100k stacks); re-verified here
via `tests/oracle_check.rs` momentum + energy checks.
