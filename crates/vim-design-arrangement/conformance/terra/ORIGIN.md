# Origin

Copied unchanged from TERRA's C# implementation, which keeps the same files in its `conformance/arrangement/`
directory (the README and `houses/`):

| Files | TERRA commit |
|---|---|
| `README.md`, the 13 houses of `houses/` | `d8ee624f5ca46da784f420df133899c7ed6c8d8d` (2026-12-04) |
| `dangling-references-house`, `missed-tests-house`, `split-wrap-name-house`, `unresolved-tests-house`, `unsupported-tests-house` | `0013f6ce` (houses that pin every checker code) |

TERRA's C# checker has one test per house that runs the same agreement rule on the same files. To update:
copy the directory again, add a row here, and run `cargo test -p vim-design-arrangement`. A house is never
edited to fit a checker.
