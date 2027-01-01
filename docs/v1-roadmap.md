<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Dosovoi v1 roadmap

Jonathan directed 01/01/2027: take Dosovoi to v1 over the next couple of
days as far as it can go, as a stable thing that does what is asked;
improvements after that. Merge and settings remain Jonathan's decision.

## Invariants that do not move for v1

- Opt-in, local-first, one-shot. No daemon, shell hook, telemetry, model,
  network feature or command inspection.
- Risk and decoration are separate subsystems. A warning appears only from
  an explicit signal with a reason and named source; high risk suppresses
  art and keeps descriptive text. Disabling decoration never clears risk.
- `#care on` is an explicit overlay; care never hides or downgrades a
  warning.
- Serenity is visual quietness, never safety. Every unsignalled view says
  no safety assessment was provided.
- Consent tiers scope each surface. Amber and threshold figures stay
  refused on ungranted surfaces until named reviewers clear them.
  Revocation empties the chair.

## v0.5 to v1 gaps, honestly

| Gap | Kind | v1 route |
|---|---|---|
| Czech and Slovak reviewers named; Hejkal, Permonik and Rusalka appraisal | Human review | Fish commentary requested separately, clear Joshua first; no scope opens without named reviewers |
| Slovak localisation checked by a Slovak speaker | Human review | Same route; translations stay flagged careful and unreviewed until then |
| Real tray/widget shell and no-initiation audit on it | Engineering | Desktop preview page is the shell for now; a tray shell must prove never-initiates before it ships |
| GIF raster export | Engineering | Animated SVG carries motion with a rest pose; GIF is not claimed |
| Live gate integration in another repository | Engineering | `gate_demo` example is the embed receipt; a live integration is a separate repository decision |
| Stability hardening | Engineering | Strict parsing and fuzz-style malformed-input slices below; seeded generation in tests, not coverage-guided fuzzing, so this is hardening evidence, not a proof of absence |

## Slices landed towards v1 (01/01/2027, unmerged)

Strict, fail-closed parsing, so a mistyped or duplicated setting cannot
silently override care, risk or output scope:

- Duplicate keys in configuration now fail with the line number.
- Duplicate keys in persisted state now fail with the line number.
- `stickers` and `desktop` reject unknown, positional and duplicate
  options before writing anything.

Tests: 38/38 (10 CLI, 22 core unit, 6 core invariants), up from 35/35.
`cargo fmt --all --check` and
`cargo clippy --workspace --all-targets --locked -- -D warnings` clean.

### Fuzz-style malformed-input tests (01/01/2027, unmerged)

Deterministic, seeded generation in tests only, no new dependencies:
16,000 mutated or structured configuration, persisted-state,
figure-pack and enum inputs, a malformed-argument table for the CLI,
and 160 seeded random argument vectors. Asserted throughout:
malformed input never panics, parsing is deterministic, anything
that parses satisfies the care/risk/scope invariants and
round-trips, duplicate or unknown keys always fail, and valid
inputs (including the shipped example config) still parse.

The tests found silent-accept bugs, fixed in the same slice. No
panics were found.

- An empty `figure =` in configuration parsed as an empty pack id;
  it now fails (a pack id or `none` is required).
- Persisted state with a reason or source alongside cleared risk
  silently dropped the signal record; it now fails closed. The
  empty reason/source lines a cleared signal serializes remain
  valid.
- Duplicate keys in a figure pack silently overrode the tier,
  reviewers, consent scopes or boundary line above them; they now
  fail.
- `preview` accepted duplicate and conflicting options (including
  `--pet` with `--figure`, and two style flags) with the last one
  winning; they now fail. A flag where a value belongs
  (`--out --figure`, `--figure --mode`) is now a missing-value
  error in `preview`, `stickers` and `desktop` instead of becoming
  a path or id. The signal reason stays free text.

Tests: 52/52 (14 CLI, 22 core unit, 6 core invariants, 10
malformed-input), up from 38/38. `cargo test --locked`,
`cargo fmt --all --check` and
`cargo clippy --workspace --all-targets --locked -- -D warnings`
clean. Version stays 0.5.0; the human-review gaps above are
unchanged.

## What v1 will not claim

No cultural consultation until it has happened. No figure cleared beyond
its ledger scopes. No safety assessment from any figure, mode or sticker.
Version stays 0.5.0 until reviewers and Jonathan say v1; stability work
does not by itself earn the number.
