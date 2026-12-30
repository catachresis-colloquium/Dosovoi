// SPDX-License-Identifier: MPL-2.0

//! Deterministic state, configuration, mascot definitions, figure packs,
//! consent-scoped shells, and view models. This crate performs no model
//! inference, networking, command execution, or terminal inspection.
//!
//! Embedders use the same boundary as the CLI: a warning appears only from
//! an explicit [`RiskSignal`] with a reason and provenance, high risk
//! suppresses art, and a figure appears on a surface only where its pack
//! grants that consent scope. See `docs/embed.md` and the `gate_demo`
//! example.

mod config;
mod figure;
mod mascot;
mod shells;
mod state;
mod types;
mod view;

pub use config::{CarePreferences, Config, ConfigError};
pub use figure::{
    builtin_figures, figure_by_id, render_figure, validate_caps, ConsentError, ConsentTier,
    FigurePack, FigureState, LanguageChoice, Surface,
};
pub use mascot::{mascot_frame, MascotFrame};
pub use shells::{desktop_html, high_risk_card, sticker_animated_svg, sticker_svg};
pub use state::{AppState, Event, StateError};
pub use types::{Mascot, Mode, ParseValueError, RenderStyle, RiskLevel, RiskSignal, SignalSource};
pub use view::{build_view, render_text, PresentationOptions, ViewModel, WarningView};
