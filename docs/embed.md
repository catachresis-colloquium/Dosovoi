<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Embedding dosovoi-core

`dosovoi-core` is the crate other people embed. It owns typed
deterministic state, figure packs as data, consent checks scoped per
surface, and renderer-neutral views. It performs no model inference,
networking, command execution or terminal inspection.

## The boundary an embedder inherits

- A warning appears only from an explicit `RiskSignal` with a required
  reason and named provenance. No reason, no warning.
- Mascot, mode and care transitions never modify risk. Disable does not
  clear risk.
- High risk suppresses art and keeps descriptive status.
- "No safety assessment was provided" is the default frame on every
  surface, including stickers.
- A figure appears only where its pack grants that consent scope.
  `FigurePack::check_surface` returns the refusal reason; honour it.
- An agent shell may wear a figure only if it also carries the boundary
  line and suppresses art on high risk. A Dosovoi that reassures on
  behalf of a model is a fork, and forks must rename.

## Gate demo (squabbler kinship)

```sh
cargo run -p dosovoi-core --example gate_demo
```

A build gate renders a figure beside a warning it already knows about,
with provenance. On high risk the art suppresses, so the face can never
be mistaken for a green tick. The same example shows an amber pack
refusing the embed surface until named reviewers clear it.

## CI and editor recipes

CI: call the one-shot CLI from a job that already knows its result, and
pass the signal explicitly. Dosovoi never inspects the command it
decorates.

```sh
dosovoi signal caution --reason "CI / gate is red on this head"
dosovoi preview --figure funicular-twins --plain
dosovoi signal clear
```

Editor: render `render_figure` output or the desktop preview page in a
side panel, regenerated only when the user or their tooling supplies a
new signal. Never poll, never initiate, honour reduced motion and
pause-all. Prompt integration is a recipe the user pastes, not a hook
this project installs.
