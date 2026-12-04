# Arrangement conformance houses

Test houses for the arrangement record (format 0.1): a small description of a house (rooms on storeys, stairs,
relations between rooms, and tests such as "this room is at least 14 m2"). A house is one JSON file in `houses/`:
an arrangement, a small geometry model of its own, and the diagnostics a checker must give on it. Any
implementation of the checks reads the same files. To conform, copy this directory **unchanged**, read each file
with a stock JSON parser and compare your own diagnostics with `expected`.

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
   `distance`; or the test's `op` is outside the five of "Operators" below; the subjects are the test's, sorted). A structural finding has no test and a code such as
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
  `supported` expected is pass-by-construction until the rule is decided, and a checker does not read `beams`. For
  that reason `supported.missed` cannot occur and no house pins it.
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
- **Under a flight**: a room whose `under_flight` names a declared stair is a room of its own; nothing is open
  below the flight, so the space beneath it is measured like any other, except its **clear height**: it is the
  room's `ceiling_mm`, the height of the flight's underside over the room's lower edge, measured from the storey's own floor (never an absolute height), when the house states one.
  Its outline lies inside the plan of the flight's room (the two share plan area; one is the flight above, one the
  space beneath, at its high end).
- **Names that are not rooms**: `entrance` and `all_rooms` stand for the entrance and for every room. Only `reachable`
  (`entrance`, `all_rooms`) and `walk` (`entrance` and a target room) take them. A test of `area`, `width` or
  `clear_height` that names a subject that is not a room has nothing to measure there: it answers
  `<function>.unresolved` whose subjects are only the names that are not rooms, sorted, and measures nothing. It never
  passes and never errors. The structural `test.unresolved` finding counts these two names as resolved and adds no
  entry for them, because the test's own `<function>.unresolved` already answers it. (The other functions are not
  specified for such a name.)
- **Operators**: `op` is one of `<=`, `<`, `>=`, `>`, `==`; a test with no `op` reads as `>=`. Any other `op` makes the
  checker unable to answer: `<function>.unsupported`, subjects as the test lists them, sorted. This is checked after
  the subjects resolve, for every function.
- **Measuring on the house's own geometry**: these checks measure the facts a house lists, and nothing else. A
  system that already measures its own model (clear floor against the outline, circulation, window rules) will differ
  in places and must pick one convention for each check.

## Where the expected values come from

Format 0.1 gives the arrangements and tests of its three examples and states a result only in a comment. Every
`expected` is therefore derived by hand under the conventions above, and the house says so in its `source` and, for the derived
walk, clear height, supported and protected-way-out entries, in the entry's `note`. The first values were produced by
a scratch evaluator (not in the repository); the reference C# checker confirms them: each house is run through it and
its result compared with `expected`. A checker that disagrees with an `expected` value is wrong, or the hand derivation is; the value is never edited
to fit.

## Houses

Every diagnostic code a checker can give is pinned by at least one house below (`supported.missed` cannot occur).

| House | Shows |
|---|---|
| `family-house` | format 0.1 Example 1, one storey, all tests pass |
| `family-house-east-windows` | the windows test fails (`windows_face.missed`) |
| `family-house-rearranged`, `family-house-rearranged-unflipped` | the mirrored arrangement; and the one where a lost door fails `reachable` |
| `mezzanine-house`, `mezzanine-house-open-stair` | Example 3: a double-height room, a mezzanine, `clear_height` |
| `stepped-house` | Example 2: a stepped upper storey |
| `void-edge-protected-house`, `void-edge-unprotected-house` | the same house with and without a balustrade: `protected_way_out` passes, then fails for both bedrooms |
| `void-edge-route-house` | an unprotected void with a landing that does not touch it: some rooms pass, two fail; a closet that meets the void only at a corner passes; storeys 2700 and 2500 high; a stair on its east side (`stair_side.met`) |
| `under-flight-house` | a store inside the flight's plan, clear height under the flight (`clear_height` passes and fails) on a storey raised 450 mm, so `ceiling_mm` is told from an absolute height; one `width.missed`; a stair on its south side (`stair_side.met`) |
| `north-stair-house` | a stair declared on the north side and standing there (`stair_side.met`) |
| `stair-side-unresolved-house` | a stair with a side whose geometry has no stair of that name: `stair_side.unresolved` |
| `refusals-house` | `fall.unsupported`, `area.unresolved` with its structural `test.unresolved`, and `stair_side.missed` |
| `unresolved-tests-house` | eleven functions each tested on a room the house does not have: `<function>.unresolved`, each with a structural `test.unresolved` |
| `measured-non-room-house` | `area`, `width` and `clear_height` that name `entrance` or `all_rooms`: `.unresolved` naming only those, never a pass |
| `unknown-operator-house` | an `op` outside the five (`=>`, `about`, `!=`): `.unsupported`; a test with no `op` still reads as `>=` |
| `missed-tests-house` | `area.missed`, `fits.missed`, `walk.missed` |
| `unsupported-tests-house` | `fall`, `depth` and `distance`: `.unsupported` |
| `unreached-stair-well-house` | `reachable.missed` that names the unreached rooms and leaves out the stair well |
| `split-wrap-name-house` | a storey tree with four levels of split, two wraps and two rooms of one name: `split.too_deep`, `wrap.more_than_one`, `name.duplicate` |
| `dangling-references-house` | names that do not hold together: `stair.unresolved`, `open_below.unresolved`, `stair.side_unresolved`, `stair.missing_in_tree`, `stair.end_unresolved`, `relation.unresolved` |

## Adding a house

Write the file, keep an empty list out, give it a `source`, and derive `expected` by hand from the geometry and the
conventions above. A new diagnostic code ships with a house that pins it. A house file must keep its `name` equal to its
file name, list its `expected` in the order of the agreement rule, and carry no coordinate in its arrangement.
