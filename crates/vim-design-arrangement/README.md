# vim-design-arrangement

TERRA's arrangement record (format 0.1) and its checks, ported from TERRA's C# engine.

An arrangement says what a house is meant to be, in names, order, target sizes and relations, with no
coordinate anywhere. Its tests (`area >= 14 m²`, `walk <= 10 m`, `reachable`, ...) are answered against a
small geometry model with stable codes such as `width.missed`.

- `src/record.rs`: the record, read from JSON with serde.
- `src/house.rs`: a conformance house: an arrangement, its geometry and the expected diagnostics.
- `src/check.rs`: the checks (`diagnostics`, `run_tests`, `structure`, `stair_sides`).
- `src/geometry.rs`: integer plane geometry (mm).
- `conformance/terra/`: the houses, copied unchanged from TERRA (`ORIGIN.md` names the commit). Their
  `README.md` holds the agreement rule and the measured conventions.

```sh
cargo test -p vim-design-arrangement
```

Units here are TERRA's: integer millimetres, x east, y north. The crate does not touch the document,
the kernel or the command system.
