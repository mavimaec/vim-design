# Origin

Copied unchanged from TERRA's engine repository, `Terra-128/terra-engine`, directory
`conformance/arrangement/` (the README and `houses/`):

| Files | terra-engine commit |
|---|---|
| `README.md`, the 13 houses of `houses/` | `d8ee624f5ca46da784f420df133899c7ed6c8d8d` (main, 2026-12-04; the directory last changed in `c9fd0ed1`) |
| `dangling-references-house`, `missed-tests-house`, `split-wrap-name-house`, `unresolved-tests-house`, `unsupported-tests-house` | `0013f6ce` (branch `m2c/745-coverage-houses`, not yet on main: houses that pin every checker code) |

TERRA's C# checker passes the same files (`tests/Terra.Tests/Arrangement/TestHouseTests.cs`,
`The_checker_agrees_with_<house>`). To update: copy the directory again, add a row here, and run
`cargo test -p vim-design-arrangement`. A house is never edited to fit a checker.
