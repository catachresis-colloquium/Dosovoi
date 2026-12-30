<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Consent ledger

Public record of who consented, to what scope, and how revocation works.
The machine-checked copy is each pack's `figures/<id>/figure.toml`; the
generators enforce it, so this page and the code cannot quietly disagree
about a scope without a test noticing the pack data.

Consent is scoped per surface: terminal preview, terminal, sticker,
desktop preview, desktop, embed. Consent to one is not consent to
another. No consent, no figure on that surface.

| Figure | Tier | State | Reviewers | Scopes granted | Review status |
|---|---|---|---|---|---|
| Hejkal | amber | present | none named yet | terminal-preview | Czech review pending |
| Permoník | amber | present | none named yet | terminal-preview | Slovak review pending |
| Funicular Twins | green | present | invented originals, labelled invented | terminal-preview, terminal, sticker, desktop, embed | local review welcome before 1.0 |
| Empty Chair | green | empty | empty by design | terminal-preview, terminal, sticker, desktop, embed | chair fills only with named figure, reviewers and scope |
| Rusalka (threshold) | red | threshold | none; appraisal pending | terminal-preview | inclusion by refusal under appraisal; delete if still using her |
| Žižek (proposal) | amber | proposal | none; no consent claimed | desktop-preview | labelled proposal, no likeness, removable on request |

Balance caps in the release set: China 0, USA 0, depicted Slavic pool at
most 2, Russia's figures are the Vladivostok originals. Caps are enforced
by `validate_caps` in core tests, which CI runs on every pull request.

Revocation: consent withdrawn empties the chair in the next data release
and delists generated sticker packs. No argument, no sunset clause.
Traditional Knowledge Labels, where they apply, are applied by
communities, never by this project.
