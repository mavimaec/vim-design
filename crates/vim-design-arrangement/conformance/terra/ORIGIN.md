# Origin

Copied unchanged from TERRA's C# implementation, which keeps the same files in its `conformance/arrangement/`
directory (the README and the 22 houses of `houses/`), at TERRA commit
`620aecc7ac18c30441f28f20a3783bdb7748db15` (2026-12-04).

TERRA's C# checker has one test per house that runs the same agreement rule on the same files. To update:
copy the directory again, change the commit here, and run `cargo test -p vim-design-arrangement`. A house is
never edited to fit a checker.
