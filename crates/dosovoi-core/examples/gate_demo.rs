// SPDX-License-Identifier: MPL-2.0

//! Squabbler-kinship gate demo: a build gate renders a figure beside a
//! warning it already knows about, with provenance. On high risk the art
//! suppresses and only the descriptive warning remains, so the face can
//! never be mistaken for a green tick.
//!
//! Run: `cargo run -p dosovoi-core --example gate_demo`

use dosovoi_core::{
    figure_by_id, render_figure, LanguageChoice, Mode, RenderStyle, RiskLevel, RiskSignal, Surface,
};

fn main() {
    let pack = figure_by_id("funicular-twins").expect("built-in pack");
    pack.check_surface(Surface::Embed)
        .expect("green pack grants embed scope");

    // The gate knows this from its own checks. Dosovoi does not inspect
    // anything; the signal arrives explicitly, with a reason.
    let signal = RiskSignal::new(
        RiskLevel::High,
        Some("gate: required check CI / gate is red on this head".into()),
    )
    .expect("reasoned signal");
    println!(
        "WARNING [HIGH RISK]: {}",
        signal.reason.as_deref().unwrap_or_default()
    );
    println!("Signal source: explicit user input");
    print!(
        "{}",
        render_figure(
            &pack,
            Mode::Vigilance,
            RenderStyle::Ascii,
            LanguageChoice::LocalRegional,
            signal.level,
            false,
        )
    );

    // An amber pack without named reviewers refuses the embed surface.
    let hejkal = figure_by_id("hejkal").expect("built-in pack");
    match hejkal.check_surface(Surface::Embed) {
        Ok(()) => println!("hejkal embed: granted"),
        Err(error) => println!("hejkal embed refused: {error}"),
    }
}
