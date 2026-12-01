# Document fixtures

Small sample files the format tests read, one folder per format: `pdf/`, `xlsx/`, `docx/`
(`.ai/patterns/documents.md`, the folder picture). None is here yet; each arrives with its
format (DOC2 to DOC4 of `.ai/dev/plans/documents.md`).

Every fixture is listed below with where it came from and its license, in the same change
that adds it. A fixture is either made by this repository's own tests or tools (say which),
or taken from a source whose license allows it here (name the source and the license). Nothing
is downloaded at build or test time.

| File | Source | License |
|---|---|---|

The package tests (`src/package/tests.rs`) build their zips in memory and need no fixture.
