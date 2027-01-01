<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Changelog

## Unreleased, towards v1

- Strict fail-closed parsing: duplicate configuration and state keys fail
  with line numbers; `stickers` and `desktop` reject unknown, positional
  and duplicate options before writing. Tests 38/38. See
  `docs/v1-roadmap.md`. Version remains 0.5.0 until reviewers and Jonathan
  say v1.
- Fuzz-style malformed-input tests (seeded, deterministic, no new
  dependencies) over configuration, persisted state, figure packs and
  CLI arguments. Fixes for the silent accepts they found: empty
  `figure =`, reason/source recorded with cleared risk, duplicate
  figure-pack keys overriding tier/scopes, duplicate or conflicting
  `preview` options, and flag-as-value in `preview`, `stickers` and
  `desktop`. No panics found. Tests 52/52. Version remains 0.5.0.

## 0.5.0 private preview (unreleased, for reviewers)

Fast-track gathering of the 0.2 to 0.5 gates into one reviewable whole.
Not a deployment and not a public release; see
`docs/private-preview.md` for gate status and reviewer questions.

- 0.2: figure packs as data under `figures/` (Hejkal, Permoník,
  Funicular Twins, empty chair, threshold Rusalka, Žižek proposal card),
  own + broader regional + British English language chooser, consent
  tiers scoped per surface, balance caps enforced in tests.
- 0.3: sticker SVG and animated-SVG generator with high-risk plain card
  and empty-chair card; public consent ledger. Amber and threshold packs
  are refused until reviewers clear a scope. GIF raster export is not in
  this preview and is not claimed.
- 0.4: self-contained desktop preview page (never initiates, pause-all,
  reduced motion, high-risk art suppression) and the Žižek labelled
  proposal under living-person constraints. Not a tray application.
- 0.5: documented `dosovoi-core` embed boundary, CI/editor recipes, and
  a gate demo example where art suppresses on high risk.

## 0.1.0

Working vertical-slice prototype: three static mascots, five modes,
explicit typed risk signal, care on/off, immediate disabling,
ASCII/Unicode/plain rendering, local configuration and state, invariant
and CLI tests.
