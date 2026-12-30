<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Dosovoi v0.5 private preview: reviewer packet

30/12/2026. This is a private preview for reviewers, not a deployment and
not a public release. Version 0.5.0 in this branch gathers the 0.2 to 0.5
gates into one reviewable whole so reviewers judge the right thing: one
small honest core, many thin shells, stickers as doorway not house.

## What to run

```sh
cargo test --workspace
cargo run -p dosovoi-cli -- figures
cargo run -p dosovoi-cli -- preview --figure hejkal --mode vigilance
cargo run -p dosovoi-cli -- preview --figure permonik --lang local
cargo run -p dosovoi-cli -- preview --figure funicular-twins --unicode
cargo run -p dosovoi-cli -- preview --figure rusalka-threshold
cargo run -p dosovoi-cli -- preview --figure empty-chair
cargo run -p dosovoi-cli -- stickers --out /tmp/dosovoi-stickers
cargo run -p dosovoi-cli -- desktop --figure zizek-proposal --out /tmp/dosovoi-desktop.html
cargo run -p dosovoi-core --example gate_demo
```

## Gate status, honestly

| Gate | In this preview | Still blocked on |
|---|---|---|
| 0.2 figure packs as data, language chooser | Packs under `figures/`, parsed by core; Hejkal, Permoník, Funicular Twins, empty chair, threshold Rusalka; own + broader regional + British English chooser | Czech and Slovak reviewers named; appraisal of the three proposed figures |
| 0.3 sticker/GIF generator, consent ledger, caps in CI | SVG and animated-SVG generator, high-risk plain card, empty-chair card; public ledger in `docs/consent-ledger.md`; caps enforced by tests CI already runs | Per-pack sticker review; GIF raster export is not in this preview and is not claimed |
| 0.4 desktop widget, Žižek proposal | Self-contained desktop preview page: never initiates, pause-all, reduced motion, high-risk art suppression; Žižek as labelled proposal card, no likeness | A real tray/widget shell; no-initiation audit on that shell |
| 0.5 core embed API, CI/editor recipes, squabbler kinship | Documented embed boundary in `docs/embed.md`; `gate_demo` example where art suppresses on high risk | A live gate integration in another repository |

Amber figures (Hejkal, Permoník) render in the terminal preview with
"review pending" in the output. The sticker and desktop generators refuse
them until named reviewers clear a scope. Rusalka is threshold-only and
can never be a sticker. That refusal is the consent system working, not a
missing feature.

## Questions for reviewers

1. Hejkal (Czech) and Permoník (Slovak): are the forms, lines and
   translations respectful and correct? The boundary line translations are
   flagged careful and unreviewed in-product; please judge them hardest.
2. Rusalka: is inclusion by refusal respectful, or is it still using her?
   If the latter, the pack is deleted, not softened.
3. Funicular Twins: invented originals on attested Vladivostok history,
   labelled invented. Does the counterbalance read clearly?
4. Empty chair: does an honest empty rendering work, or does it read as a
   bug?
5. Žižek proposal card: no likeness, no voice, parody marked, removable
   on request. Are those constraints sufficient for a desktop preview?
6. Stickers: could any generated card be read as "all clear"? That is a
   build failure, checked by a human reviewer per pack.
7. Language layers: own first, broader regional alongside, British English
   gloss underneath, reader chooses. Is Slovak the right regional layer
   for Hejkal and Czech for Permoník?

## What this preview does not claim

No cultural consultation has happened yet. No figure is cleared for public
distribution, stickers, merch or desktop use beyond the scopes in the
ledger. No safety assessment is provided by any figure, mode or sticker.
Serenity is visual quietness, never safety. There is no daemon, telemetry,
model, network access or command inspection, and the desktop page sends
nothing and never initiates.

## After review

Reviewer verdicts land in `docs/consent-ledger.md` and in each pack's
`figure.toml` reviewers and scopes. Only then do amber scopes open, one
surface at a time. Revocation at any point empties the chair in the next
data release and delists generated packs, without argument.
