# Overrides for 00040000000E5C00

Hand-written C files placed here (`*.c`) replace generated functions of this title when setup
recompiles it (3dsrecomp's overrides, docs/overrides.md in fearkov/3dsrecomp). The generator embeds
them into the titles crate; setup writes them next to the generated C on the device.

None yet. Candidates are smt4-recomp's `widescreen.c`, `multipliers.c` and `recruit.c` (MIT), written
for 3dsrecomp c3f21f9 and still to be checked against 730fbac.
