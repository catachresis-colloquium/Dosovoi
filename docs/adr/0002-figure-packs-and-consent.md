<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# ADR 0002: Figure packs as data, consent scoped per surface

Status: accepted for the v0.5 private preview, 30/12/2026.

## Decision

Figures are data packs under `figures/<id>/` (`figure.toml`,
`backstory.md`, `CONSENT.md`), parsed by `dosovoi-core`. Shells depend on
the core; the core depends on nothing cultural. A community can withdraw
a figure without a code release: empty the chair, ship a data update.

Consent is a typed input with provenance, exactly parallel to the risk
signal in ADR 0001. It is scoped per surface (terminal preview, terminal,
sticker, desktop preview, desktop, embed) and tiered green, amber, red,
black. The generators check the scope and refuse; they do not soften.

Language layers are own language first, broader regional language shipped
alongside unless contraindicated in the pack, British English gloss
underneath. The reader chooses local+regional, local only, regional only
or British English only. A layer a pack does not supply is reported as
not supplied, never invented. Translations are flagged careful and
unreviewed in-product until a named reviewer clears them.

## Consequences

Amber folklore is visible in the private preview with its review-pending
flag, and cannot become a sticker or desktop figure by accident. Red
threshold figures cannot be depicted by any generator. Balance caps
(China 0, USA 0, depicted Slavic pool at most 2) are enforced by tests
CI already runs. The cost is a small hand-written pack parser instead of
a TOML dependency; that keeps the core dependency-free and offline, and
the format can grow a real parser when packs leave the repository.
