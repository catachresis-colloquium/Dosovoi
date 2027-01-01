// SPDX-License-Identifier: MPL-2.0

//! Figure packs as data, consent tiers scoped per surface, and the
//! own-language / broader-regional / British English chooser.
//!
//! Consent is a typed input with provenance, parallel to the risk signal:
//! no consent, no figure on that surface. Amber folklore renders in the
//! terminal private preview with its review-pending flag visible, and the
//! sticker and desktop generators refuse it until named reviewers clear a
//! scope. Red figures are threshold-only and are never stickers. Revocation
//! empties the chair: a pack whose state becomes `empty` renders honestly
//! and needs no code release.

use crate::{Mode, ParseValueError, RenderStyle, RiskLevel};
use std::{collections::BTreeMap, fmt, fmt::Write as _, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentTier {
    Green,
    Amber,
    Red,
    Black,
}

impl ConsentTier {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Amber => "amber",
            Self::Red => "red",
            Self::Black => "black",
        }
    }
}

impl FromStr for ConsentTier {
    type Err = ParseValueError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "green" => Ok(Self::Green),
            "amber" => Ok(Self::Amber),
            "red" => Ok(Self::Red),
            "black" => Ok(Self::Black),
            _ => Err(ParseValueError::new("consent tier", value)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FigureState {
    Present,
    Empty,
    Threshold,
    Proposal,
}

impl FigureState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Empty => "empty",
            Self::Threshold => "threshold",
            Self::Proposal => "proposal",
        }
    }
}

impl FromStr for FigureState {
    type Err = ParseValueError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "present" => Ok(Self::Present),
            "empty" => Ok(Self::Empty),
            "threshold" => Ok(Self::Threshold),
            "proposal" => Ok(Self::Proposal),
            _ => Err(ParseValueError::new("figure state", value)),
        }
    }
}

/// A surface a figure might appear on. Consent to one is not consent to
/// another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    TerminalPreview,
    Terminal,
    Sticker,
    DesktopPreview,
    Desktop,
    Embed,
}

impl Surface {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TerminalPreview => "terminal-preview",
            Self::Terminal => "terminal",
            Self::Sticker => "sticker",
            Self::DesktopPreview => "desktop-preview",
            Self::Desktop => "desktop",
            Self::Embed => "embed",
        }
    }
}

/// Which language layers to show: the figure's own language, the broader
/// regional language shipped alongside it, and the British English gloss.
/// The reader chooses beyond the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LanguageChoice {
    #[default]
    LocalRegional,
    LocalOnly,
    RegionalOnly,
    BritishOnly,
}

impl LanguageChoice {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LocalRegional => "local+regional",
            Self::LocalOnly => "local",
            Self::RegionalOnly => "regional",
            Self::BritishOnly => "en-GB",
        }
    }
}

impl fmt::Display for LanguageChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for LanguageChoice {
    type Err = ParseValueError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "local+regional" | "own+regional" => Ok(Self::LocalRegional),
            "local" | "own" => Ok(Self::LocalOnly),
            "regional" => Ok(Self::RegionalOnly),
            "en-gb" | "en" | "british" => Ok(Self::BritishOnly),
            _ => Err(ParseValueError::new("language choice", value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FigurePack {
    pub id: String,
    pub name: String,
    pub place: String,
    pub tier: ConsentTier,
    pub state: FigureState,
    pub own_language: String,
    pub regional_language: String,
    pub review_status: String,
    pub reviewers: Vec<String>,
    pub scopes: Vec<String>,
    pub caps: Vec<String>,
    pub signature_own: String,
    pub signature_regional: String,
    pub signature_en: String,
    pub boundary_own: String,
    pub boundary_regional: String,
    pub boundary_en: String,
    pub alt: String,
    pub source: String,
    art_ascii: BTreeMap<&'static str, String>,
    art_unicode: BTreeMap<&'static str, String>,
}

impl FigurePack {
    /// Parses the deliberately small `key = "value"` pack format. Unknown
    /// keys fail visibly instead of being silently ignored.
    ///
    /// # Errors
    ///
    /// Returns [`ParseValueError`] for a malformed line, an unknown or
    /// duplicate key, an unknown tier or state, or a missing id, name or
    /// boundary line. The
    /// boundary line is required in British English for every pack: a pack
    /// without it does not ship.
    pub fn parse(input: &str) -> Result<Self, ParseValueError> {
        let mut fields: BTreeMap<String, String> = BTreeMap::new();
        for raw_line in input.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| ParseValueError::new("figure pack line", line))?;
            let key = key.trim().to_owned();
            let value = unquote(value.trim())?;
            if !known_key(&key) {
                return Err(ParseValueError::new("figure pack key", key));
            }
            // A duplicated key must not silently override the tier,
            // reviewers, or consent scopes recorded above it.
            if fields.insert(key.clone(), value).is_some() {
                return Err(ParseValueError::new("figure pack duplicate key", key));
            }
        }
        let take = |fields: &mut BTreeMap<String, String>, key: &str| {
            fields.remove(key).unwrap_or_default()
        };
        let id = take(&mut fields, "id");
        let name = take(&mut fields, "name");
        let boundary_en = take(&mut fields, "boundary_en");
        if id.is_empty() || name.is_empty() || boundary_en.is_empty() {
            return Err(ParseValueError::new(
                "figure pack",
                "id, name and boundary_en are required",
            ));
        }
        let tier: ConsentTier = take(&mut fields, "tier").parse()?;
        let state: FigureState = take(&mut fields, "state").parse()?;
        let mut art_ascii = BTreeMap::new();
        let mut art_unicode = BTreeMap::new();
        for &mode in Mode::ALL {
            art_ascii.insert(
                mode.as_str(),
                take(&mut fields, &format!("art_ascii_{}", mode.as_str())),
            );
            art_unicode.insert(
                mode.as_str(),
                take(&mut fields, &format!("art_unicode_{}", mode.as_str())),
            );
        }
        Ok(Self {
            id,
            name,
            place: take(&mut fields, "place"),
            tier,
            state,
            own_language: take(&mut fields, "own_language"),
            regional_language: take(&mut fields, "regional_language"),
            review_status: take(&mut fields, "review_status"),
            reviewers: split_list(&take(&mut fields, "reviewers")),
            scopes: split_list(&take(&mut fields, "scopes")),
            caps: split_list(&take(&mut fields, "caps")),
            signature_own: take(&mut fields, "signature_own"),
            signature_regional: take(&mut fields, "signature_regional"),
            signature_en: take(&mut fields, "signature_en"),
            boundary_own: take(&mut fields, "boundary_own"),
            boundary_regional: take(&mut fields, "boundary_regional"),
            boundary_en,
            alt: take(&mut fields, "alt"),
            source: take(&mut fields, "source"),
            art_ascii,
            art_unicode,
        })
    }

    #[must_use]
    pub fn art(&self, mode: Mode, style: RenderStyle) -> &str {
        let map = match style {
            RenderStyle::Ascii => &self.art_ascii,
            RenderStyle::Unicode => &self.art_unicode,
            RenderStyle::Plain => return "",
        };
        map.get(mode.as_str()).map_or("", String::as_str)
    }

    fn has_scope(&self, surface: Surface) -> bool {
        self.scopes.iter().any(|scope| scope == surface.as_str())
    }

    /// Whether this pack may appear on a surface, with the refusal reason
    /// when it may not. The generators call this; they do not decide by
    /// vibes.
    ///
    /// # Errors
    ///
    /// Returns [`ConsentError`] naming the tier, state or missing scope
    /// that refuses the surface.
    pub fn check_surface(&self, surface: Surface) -> Result<(), ConsentError> {
        if self.tier == ConsentTier::Black {
            return Err(ConsentError::new(format!(
                "{} is black-tier: listed so omission is a decision, never rendered",
                self.id
            )));
        }
        if self.state == FigureState::Threshold && !matches!(surface, Surface::TerminalPreview) {
            return Err(ConsentError::new(format!(
                "{} is threshold-only: no depiction, no sticker, no desktop figure",
                self.id
            )));
        }
        if self.state == FigureState::Proposal && !matches!(surface, Surface::DesktopPreview) {
            return Err(ConsentError::new(format!(
                "{} is a labelled proposal: desktop private preview only",
                self.id
            )));
        }
        if self.tier == ConsentTier::Amber
            && self.reviewers.is_empty()
            && !matches!(surface, Surface::TerminalPreview | Surface::DesktopPreview)
        {
            return Err(ConsentError::new(format!(
                "{} is amber with no named reviewer yet: {} scope is refused until reviewers clear it",
                self.id,
                surface.as_str()
            )));
        }
        if self.has_scope(surface) {
            Ok(())
        } else {
            Err(ConsentError::new(format!(
                "{} has no {} consent scope (granted: {})",
                self.id,
                surface.as_str(),
                if self.scopes.is_empty() {
                    "none".to_owned()
                } else {
                    self.scopes.join(", ")
                }
            )))
        }
    }

    /// Signature and boundary lines in the chosen language layers. A layer
    /// the pack does not supply is reported as not supplied, never filled
    /// by invention.
    #[must_use]
    pub fn lines(&self, choice: LanguageChoice) -> Vec<String> {
        let mut lines = Vec::new();
        let mut push_layer = |label: &str, signature: &str, boundary: &str| {
            if signature.is_empty() && boundary.is_empty() {
                lines.push(format!("{label}: not supplied for this pack."));
            } else {
                if !signature.is_empty() {
                    lines.push(signature.to_owned());
                }
                if !boundary.is_empty() {
                    lines.push(boundary.to_owned());
                }
            }
        };
        match choice {
            LanguageChoice::LocalRegional => {
                push_layer("Own language", &self.signature_own, &self.boundary_own);
                if !self.signature_regional.is_empty() || !self.boundary_regional.is_empty() {
                    push_layer(
                        "Regional language",
                        &self.signature_regional,
                        &self.boundary_regional,
                    );
                }
                if self.signature_en != self.signature_own || self.boundary_en != self.boundary_own
                {
                    push_layer("British English", &self.signature_en, &self.boundary_en);
                }
            }
            LanguageChoice::LocalOnly => {
                push_layer("Own language", &self.signature_own, &self.boundary_own);
            }
            LanguageChoice::RegionalOnly => {
                push_layer(
                    "Regional language",
                    &self.signature_regional,
                    &self.boundary_regional,
                );
            }
            LanguageChoice::BritishOnly => {
                push_layer("British English", &self.signature_en, &self.boundary_en);
            }
        }
        lines
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentError {
    message: String,
}

impl ConsentError {
    fn new(message: String) -> Self {
        Self { message }
    }
}

impl fmt::Display for ConsentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConsentError {}

fn known_key(key: &str) -> bool {
    matches!(
        key,
        "id" | "name"
            | "place"
            | "tier"
            | "state"
            | "own_language"
            | "regional_language"
            | "review_status"
            | "reviewers"
            | "scopes"
            | "caps"
            | "signature_own"
            | "signature_regional"
            | "signature_en"
            | "boundary_own"
            | "boundary_regional"
            | "boundary_en"
            | "alt"
            | "source"
    ) || Mode::ALL.iter().any(|mode| {
        key == format!("art_ascii_{}", mode.as_str())
            || key == format!("art_unicode_{}", mode.as_str())
    })
}

fn unquote(value: &str) -> Result<String, ParseValueError> {
    let inner = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| ParseValueError::new("figure pack value", value))?;
    Ok(inner
        .replace("\\n", "\n")
        .replace("\\\"", "\"")
        .replace("\\\\", "\\"))
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

const BUILTIN_PACK_SOURCES: &[&str] = &[
    include_str!("../../../figures/hejkal/figure.toml"),
    include_str!("../../../figures/permonik/figure.toml"),
    include_str!("../../../figures/funicular-twins/figure.toml"),
    include_str!("../../../figures/empty-chair/figure.toml"),
    include_str!("../../../figures/rusalka-threshold/figure.toml"),
    include_str!("../../../figures/zizek-proposal/figure.toml"),
];

/// The figure packs built into this private preview, parsed from the data
/// files under `figures/`. A pack that fails to parse is a build-time
/// defect in the shipped data, so this panics rather than silently
/// dropping a figure or its consent record.
///
/// # Panics
///
/// Panics if a built-in pack fails to parse, which is a defect in the
/// shipped data and is covered by tests.
#[must_use]
pub fn builtin_figures() -> Vec<FigurePack> {
    BUILTIN_PACK_SOURCES
        .iter()
        .map(|source| FigurePack::parse(source).expect("built-in figure pack must parse"))
        .collect()
}

#[must_use]
pub fn figure_by_id(id: &str) -> Option<FigurePack> {
    builtin_figures()
        .into_iter()
        .find(|pack| pack.id.eq_ignore_ascii_case(id))
}

/// Balance caps, enforced here so CI enforces them: no China chair and no
/// USA chair in the release set, the depicted Slavic pool is at most two,
/// and every pack carries the British English boundary line. Threshold
/// packs are not depicted and do not count against the depicted pool.
///
/// # Errors
///
/// Returns [`ConsentError`] naming the cap a pack set breaks.
pub fn validate_caps(packs: &[FigurePack]) -> Result<(), ConsentError> {
    let mut slavic_depicted = 0;
    for pack in packs {
        if pack.boundary_en.is_empty() {
            return Err(ConsentError::new(format!(
                "{} has no boundary line and does not ship",
                pack.id
            )));
        }
        for cap in &pack.caps {
            if cap == "china" || cap == "usa" {
                return Err(ConsentError::new(format!(
                    "{} breaks the release cap: China 0, USA 0",
                    pack.id
                )));
            }
        }
        if pack.caps.iter().any(|cap| cap == "slavic-pool") && pack.state == FigureState::Present {
            slavic_depicted += 1;
        }
    }
    if slavic_depicted > 2 {
        return Err(ConsentError::new(format!(
            "depicted Slavic pool is {slavic_depicted}, cap is 2 per release"
        )));
    }
    Ok(())
}

/// Renders a figure for the terminal private preview. High risk suppresses
/// art and keeps descriptive status, exactly as for the prototype mascots.
/// The review status and the careful-translation flag are visible in the
/// output, not buried in a changelog.
#[must_use]
pub fn render_figure(
    pack: &FigurePack,
    mode: Mode,
    style: RenderStyle,
    choice: LanguageChoice,
    risk: RiskLevel,
    care: bool,
) -> String {
    let effective_mode = if care { Mode::Care } else { mode };
    let mut output = String::new();
    if risk == RiskLevel::High {
        output.push_str("Art suppressed: high-risk signal supplied separately.\n");
    } else {
        let art = pack.art(effective_mode, style);
        if !art.is_empty() {
            output.push_str(art);
            output.push('\n');
        }
    }
    let _ = writeln!(output, "Figure: {} ({})", pack.name, pack.place);
    let _ = writeln!(output, "Status: {}", pack.alt);
    for line in pack.lines(choice) {
        output.push_str(&line);
        output.push('\n');
    }
    let _ = writeln!(
        output,
        "Mode: {}; Care: {}; Languages: own {}, regional {}; choice {}",
        effective_mode,
        if care { "on" } else { "off" },
        pack.own_language,
        pack.regional_language,
        choice
    );
    let _ = writeln!(
        output,
        "Consent tier: {}; state: {}; {}",
        pack.tier.as_str(),
        pack.state.as_str(),
        pack.review_status
    );
    output.push_str("Translations: careful, unreviewed until a named reviewer clears them.\n");
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_packs_parse_and_caps_hold() {
        let packs = builtin_figures();
        assert_eq!(packs.len(), 6);
        validate_caps(&packs).unwrap();
        for pack in &packs {
            assert!(!pack.boundary_en.is_empty(), "{}", pack.id);
            assert!(!pack.alt.is_empty(), "{}", pack.id);
        }
    }

    #[test]
    fn amber_and_red_are_refused_stickers_until_reviewed() {
        for id in ["hejkal", "permonik", "rusalka-threshold", "zizek-proposal"] {
            let pack = figure_by_id(id).unwrap();
            assert!(pack.check_surface(Surface::Sticker).is_err(), "{id}");
        }
        for id in ["funicular-twins", "empty-chair"] {
            let pack = figure_by_id(id).unwrap();
            pack.check_surface(Surface::Sticker).unwrap();
        }
    }

    #[test]
    fn threshold_is_terminal_preview_only() {
        let pack = figure_by_id("rusalka-threshold").unwrap();
        pack.check_surface(Surface::TerminalPreview).unwrap();
        for surface in [
            Surface::Terminal,
            Surface::Sticker,
            Surface::Desktop,
            Surface::Embed,
        ] {
            assert!(pack.check_surface(surface).is_err(), "{surface:?}");
        }
        // Care withdraws even the threshold art.
        assert_eq!(pack.art(Mode::Care, RenderStyle::Ascii), "");
    }

    #[test]
    fn language_chooser_reports_missing_layers_honestly() {
        let twins = figure_by_id("funicular-twins").unwrap();
        let regional = twins.lines(LanguageChoice::RegionalOnly);
        assert_eq!(
            regional,
            vec!["Regional language: not supplied for this pack."]
        );
        let hejkal = figure_by_id("hejkal").unwrap();
        let all = hejkal.lines(LanguageChoice::LocalRegional).join("\n");
        assert!(all.contains("Slyšel jsem to."));
        assert!(all.contains("Počul som to."));
        assert!(all.contains("No safety assessment was provided."));
    }

    #[test]
    fn high_risk_suppresses_figure_art_but_keeps_boundary() {
        let pack = figure_by_id("hejkal").unwrap();
        let output = render_figure(
            &pack,
            Mode::Vigilance,
            RenderStyle::Ascii,
            LanguageChoice::BritishOnly,
            RiskLevel::High,
            false,
        );
        assert!(output.starts_with("Art suppressed"));
        assert!(output.contains("No safety assessment was provided."));
        assert!(output.contains("review pending"));
    }

    #[test]
    fn pack_without_boundary_line_is_rejected() {
        let source = "id = \"x\"\nname = \"X\"\ntier = \"green\"\nstate = \"present\"\n";
        assert!(FigurePack::parse(source).is_err());
    }
}
