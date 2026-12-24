# Review guide

Every PR is reviewed before it is merged (rule in `RULES.md`, procedure in the skill
`pr-review`): by a new Claude agent of the type `reviewer`. The reviewer knows nothing of the
session that wrote the change: it gets the PR's intent, its diff and the repository, and this
file. The owner does not read code; this review is the second reader.

## What failure looks like here

Klappe Companion is a phone app on set. Its first module, the VFX data sheet
(`planung/vfx-LASTENHEFT.md`), feeds the VFX pipeline. A bug that matters is one that loses
data on set, exports wrong data or slows the user between two takes:

- **Loses data:** an input not saved at once (NF-02), a document that does not load again as
  saved, a crash or kill leaving a half-written file, an import that drops or duplicates
  entities, a format change without `schema` and reading of the older one once a release
  exists (NF-09).
- **Exports wrong:** `take.yaml` not exactly the schema of section 6.1 (keys, order, `null`,
  numbers with a point), a wrong ZIP tree (LF-60), a value not carried to the next take (LF-11).
- **Misses something:** a missing reminder or required field not listed as open (LF-50,
  LF-51), a splat-light warning missed or raised wrongly (LF-32), a field of the template
  not asked or not exported (LF-40 to LF-43).
- **Breaks the layers:** a block calling past its neighbour below (`ARCHITECTURE.md`), a rule
  in QML, a file touched outside `crates/store` (except `klappe-store` reading the Klappe project
  copy, and writing it only to convert its format), a network call outside `klappe-remote`, a Klappe file written on the server, a secret
  outside the system's keystore or in a file, backup, export or log, the clock read in the
  data sheet crate, `unsafe`
  outside the cxx-qt bridge, `unwrap`/`expect` outside tests, a new `pub` not named in the PR.
- **Looks broken or is hard to use on set:** own colours or sizes instead of Kante, an edit
  in the copied `app/qml/Kante`, touch targets under 48 dp, bright surfaces in the dark
  design (NF-03, NF-04), a tap slower than 300 ms on a Pixel 4 (NF-08), a text in code or QML instead of a catalogue key (de and en).
- **Brings in what it must not:** a dependency without a reason in the PR or under a licence
  `agent.md` forbids.
- **Lies:** `planung/`, README, `agent.md`, `ARCHITECTURE.md` or comments that the change made wrong.

## What to check in particular

- New behaviour has a test; rules (next take, completeness, warnings, merge) with cases
  worked out by hand.
- Bug fixes: does the fix remove the cause, with a test that failed before?
- `RULES.md` code rules: braces always, early return, enums not bools, short function
  names, constants instead of magic numbers.

## What the owner confirms here

"What is published" (rule in `RULES.md`) means here: a release (tag, release notes, APK,
store listing, landing page).

## Skip

- `app/qml/Kante/` (copied by `scripts/sync-kante.sh`; check only that it is unchanged),
  `Cargo.lock`, screenshots and icons.

## How to report

- Every finding names file and line and the concrete input or state that goes wrong. No
  guess without evidence; if unsure, say so.
- Each finding gets one label: **Wichtig** (a bug from the list above, must be fixed or
  answered before the merge), **Kleinigkeit** (optional, at most five) or **Bestand** (the
  bug was there before this PR; not blocking).
- The report starts with the count, e.g. "2 Wichtig, 1 Kleinigkeit" (the session puts the
  heading above it). The count of **Wichtig** holds every one still open, also from an
  earlier round. Only when none is open it says plainly: "Nichts zu beheben."
- In a later round: say for each open **Wichtig** of the last round whether it is fixed, or
  whether its answer is accepted, with the reason.
- Findings in German, code names as they are.
