# Arrangement conformance houses

Test houses for the arrangement record (format 0.1, `docs/superpowers/specs/2026-11-20-format-0.1/` in terra-main;
Terra-128/terra-ops#744, ruling H184). A house is one JSON file in `houses/`: an arrangement, a small geometry model
of its own, and the diagnostics a checker must give on it. The C# checker and the Rust port on vim-design's
`terra` branch read the same files. A port copies this directory **unchanged**, reads each file with a stock JSON
parser and compares its own diagnostics with `expected`. Nothing here is TERRA's own state: the geometry is only the
facts the checks read.

## A house file

| Member | Meaning |
|---|---|
| `format` | `"0.1"` |
| `name` | equals the file name without `.json` |
| `description`, `source` | what the house shows; where its `expected` come from (see "Where the expected values come from") |
| `arrangement` | the record: `version`, `site`, `storeys` (split trees), `stairs`, `relations`, `tests`. No coordinate anywhere. Closed sets are lower-case strings; areas are mm² |
| `geometry` | `storeys` (ground first: `name`, `elevation_mm`, `height_mm`, `rooms` with `outline` and, for a room under a flight, `ceiling_mm`, `voids` with `open_below`, `outline` and optional `protected`, `openings`), `stairs`, `beams` |
| `expected` | one entry per test, in the arrangement's test order, then the structural findings, then the stair sides (see the agreement rule) |

Members are snake_case, lengths are integer mm, areas integer mm², points `{ "x", "y" }`. An empty list is left out of
the file. A `void` is an opening in the storey's floor over `open_below`; `protected: true` says its open side carries
a balustrade. An opening is a `door`, a `window` or a `gap` (no leaf); `between` names the rooms it joins
(`outside` for the outside), a window names only its room.

## The agreement rule

A checker agrees with a house when, for every `expected` entry and in the same order (every test, then the structural
findings of the arrangement, then the stair sides):

1. `verdict` is equal (`pass` or `fail`);
2. `code` is equal. A test's code is `<function>.met` or `<function>.missed`, for example `width.missed`; or, on a
   fail only, `<function>.unresolved` (a subject names a room the house does not have; the subjects are the names
   not found) or `<function>.unsupported` (the function is on the format's list but has no check: `fall`, `depth`,
   `distance`; the subjects are the test's, sorted). A structural finding has no test and a code such as
   `test.unresolved` (subjects: the test and the name), `stair.side_unresolved` or `split.too_deep`; a stair side is
   `stair_side.met`, `stair_side.missed` or `stair_side.unresolved`, subject the stair;
3. `subjects` are equal as lists. They are sorted ordinally. On a pass they are the rooms the test measured; on a fail
   the rooms that fell short. `reachable` lists every room on a pass and the rooms not reached on a fail;
4. `measured`, when present, is within `tolerance` (same unit, absent means exact).

`note` and `source` are for readers and are never compared. Codes, subjects and verdicts are exact; only a measured
number has a tolerance.

## Measured conventions

These are the conventions the expected values were derived under. They are decisions, not discoveries, and a port
follows them.

- **The house frame**: x grows east, y grows north, in integer mm. East is the greatest x, north the greatest y,
  south the least y. A port that draws with y down must flip before it compares a side.

- **walk**: the shortest route over opening points (windows excluded) from the opening with id `entrance` to the
  nearest entry opening of the target room, the stair crossed at the house's `walk_mm`. The route is a polyline between
  opening points; distances are Euclidean. Tolerance **500 mm**. Area, width and clear height have tolerance 0.
- **area**: the room outline's area in mm². **width**: the shorter side of the room's bounding box.
- **fits**: the item fits when its two sides fit the room's two bounding-box sides, shorter against shorter.
- **clear_height** of a room under an open void: the upper storey's `elevation_mm + height_mm` less the room's storey
  `elevation_mm`. A room with no void over it has its own storey's `height_mm`.
- **windows_face**: every subject room has a window on it facing the side.
- **supported**: passes unconditionally in 0.1, whatever beams the house lists: the real rule is not decided, so a
  `supported` expected is pass-by-construction until a card decides it, and a checker does not read `beams`.
- **reachable**: every room except a stair well can be reached from the entrance over doors, gaps and stairs.
- **protected_way_out**: an upper room's way out is the shortest route from the entrance to it, read over the rooms of
  that storey the route walks through (the subject included). It is **not protected** when one of those rooms abuts a
  void along a stretch of its outline and the void is not `protected`. The failing subjects are the upper rooms for
  which that holds. A room that touches the void only at a corner, or along a collinear edge that shares no stretch of
  it, does **not** abut it.
- **stair_side**: a stair that states a `side` stands along it when its room (the room of its foot opening whose kind
  is `stair`) reaches the edge of its storey's bounding box on that side. A stair with no side is not asked. `stair_side.unresolved` fires when the house's geometry has no stair of that name, or
  the stair's foot opening joins no room of kind `stair`: the checker cannot find a room to measure. A side token
  outside the vocabulary (`north`, `south`, `east`, `west`) is reported **once**, by the structural check as
  `stair.side_unresolved`; the geometry check does not ask it, so it adds no `stair_side` entry.
- **Under a flight**: a room whose `RoomSpec.UnderFlight` names a declared stair is a room of its own; nothing is open
  below the flight, so the space beneath it is measured like any other, except its **clear height**: it is the
  room's `ceiling_mm`, the height of the flight's underside over the room's lower edge, measured from the storey's own floor (never an absolute height), when the house states one.
  Its outline lies inside the plan of the flight's room (the two share plan area; one is the flight above, one the
  space beneath, at its high end).
- **Drift pairs**: these checks measure on the house's own geometry. TERRA's own validators measure on its state
  and will differ in places; M8's adapter must pick one convention for each: `area` and `RoomBelowTargetValidator`
  (clear floor against the outline), `reachable` and `BuildingWalkerValidator` / `CirculationValidator`,
  `windows_face` and `HabitableRoomWindowValidator`, `width` of a hall or landing and `LandingWidthValidator`,
  `clear_height` and `HeadroomValidator`.

## Where the expected values come from

Format 0.1 gives the arrangements and tests of its three examples and states a result only in a comment. Every `expected` is
therefore derived by hand under the conventions above, and the house says so in its `source` and, for the derived
walk, clear height, supported and protected-way-out entries, in the entry's `note`. The first values were produced by
a scratch Python evaluator (not in the repository); the C# checks (`Terra.Rules/Arrangement/ArrangementChecks.cs`)
confirm them: every house has a test, `The_checker_agrees_with_<house>`, that runs its tests and compares the result
with `expected`. A checker that disagrees with an `expected` value is wrong, or the hand derivation is; the value is
never edited to fit.

## Houses

| House | Shows |
|---|---|
| `family-house` | format 0.1 Example 1, one storey, all tests pass |
| `family-house-east-windows` | the windows test fails (`windows_face.missed`) |
| `family-house-rearranged`, `-rearranged-unflipped` | the mirrored arrangement; and the one where a lost door fails `reachable` |
| `mezzanine-house`, `mezzanine-house-open-stair` | Example 3: a double-height room, a mezzanine, `clear_height` |
| `stepped-house` | Example 2: a stepped upper storey |
| `void-edge-protected-house`, `void-edge-unprotected-house` | the same house with and without a balustrade: `protected_way_out` passes, then fails for both bedrooms |
| `void-edge-route-house` | an unprotected void with a landing that does not touch it: some rooms pass, two fail; a closet that meets the void only at a corner passes; storeys 2700 and 2500 high (`clear_height`); a stair on its east side (`stair_side.met`) |
| `under-flight-house` | a store inside the flight's plan (`under_flight`), clear height under the flight (`clear_height` passes and fails) on a storey raised 450 mm, so `ceiling_mm` is told from an absolute height; one `width.missed`; a stair on its south side (`stair_side.met`) |
| `stair-side-unresolved-house` | a stair with a side whose geometry has no stair of that name: `stair_side.unresolved` |
| `refusals-house` | `fall.unsupported`, `area.unresolved` with its structural `test.unresolved`, and `stair_side.missed` |

## Adding a house

Write the file, keep an empty list out, give it a `source`, add a `The_checker_agrees_with_<house>` test in
`tests/Terra.Tests/Arrangement/TestHouseTests.cs`. The tests load every file here, check
that it round-trips byte-stable through the C# model, that its `expected` follow its tests, and that the arrangement
carries no coordinate.
