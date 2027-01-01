// SPDX-License-Identifier: MPL-2.0

//! Deterministic fuzz-style malformed-input tests for the parsing
//! surfaces: configuration, persisted state, figure packs, and the
//! small string enums those formats embed.
//!
//! No new dependencies: a seeded xorshift generator mutates valid
//! documents and assembles structured key/value lines. The seed is
//! fixed, so every run exercises exactly the same inputs and a
//! failure reproduces byte for byte.
//!
//! Properties asserted:
//! - malformed input never panics (a panic fails the test outright);
//! - parsing is deterministic: the same input gives the same result;
//! - a document that parses satisfies the invariants the rest of the
//!   system relies on, and round-trips through its canonical form;
//! - duplicate or unknown keys always fail, so a malformed document
//!   can never silently override care, risk, or output scope;
//! - valid inputs still parse, including the shipped example.

use std::fmt::Write as _;

use dosovoi_core::{
    AppState, Config, FigurePack, LanguageChoice, Mascot, Mode, RenderStyle, RiskLevel,
};

/// Seeded xorshift64* generator. Deterministic across runs and
/// platforms; not cryptographic and not trying to be.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next_u64() % u64::try_from(bound).expect("bound fits"))
            .expect("remainder fits")
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const MUTATION_ALPHABET: &[char] = &[
    'a', 'b', 'c', 'e', 'f', 'n', 'o', 'r', 's', 't', 'u', 'v', 'y', '=', '#', ' ', '\n', '\t',
    '"', '\\', '-', '+', '.', '0', '1', '\0', 'é', 'ž',
];

/// Applies a few seeded character/line mutations to a valid document.
fn mutate(rng: &mut Rng, document: &str) -> String {
    let mut chars: Vec<char> = document.chars().collect();
    for _ in 0..=rng.below(4) {
        match rng.below(5) {
            0 if !chars.is_empty() => {
                chars.remove(rng.below(chars.len()));
            }
            1 => {
                let at = rng.below(chars.len() + 1);
                chars.insert(at, *rng.pick(MUTATION_ALPHABET));
            }
            2 if !chars.is_empty() => {
                let at = rng.below(chars.len());
                chars[at] = *rng.pick(MUTATION_ALPHABET);
            }
            3 => {
                // Duplicate one line verbatim: the classic silent
                // override attempt in a key = value format.
                let text: String = chars.iter().collect();
                let lines: Vec<&str> = text.lines().collect();
                if !lines.is_empty() {
                    let line = *rng.pick(&lines);
                    chars.extend(format!("\n{line}\n").chars());
                }
            }
            _ if !chars.is_empty() => {
                let keep = rng.below(chars.len());
                chars.truncate(keep);
            }
            _ => {}
        }
    }
    chars.into_iter().collect()
}

fn canonical_config(config: &Config) -> String {
    format!(
        "enabled = {}\nmascot = {}\nrender = {}\ncolor = {}\nmotion = {}\n\
         default_mode = {}\ncare_plain_text = {}\ncare_disable_color = {}\n\
         figure = {}\nlanguage = {}\n",
        config.enabled,
        config.mascot,
        config.render,
        config.color,
        config.motion,
        config.default_mode,
        config.care.plain_text,
        config.care.disable_color,
        config.figure.as_deref().unwrap_or("none"),
        config.language,
    )
}

fn assert_config_invariants(input: &str) {
    let first = Config::parse(input);
    let second = Config::parse(input);
    assert_eq!(
        first.as_ref().map_err(ToString::to_string),
        second.as_ref().map_err(ToString::to_string),
        "config parsing must be deterministic for {input:?}"
    );
    if let Ok(config) = first {
        if let Some(figure) = &config.figure {
            assert!(
                !figure.trim().is_empty(),
                "empty figure id silently accepted from {input:?}"
            );
        }
        let reparsed = Config::parse(&canonical_config(&config))
            .unwrap_or_else(|error| panic!("canonical config must reparse: {error}"));
        assert_eq!(reparsed, config, "config round-trip changed {input:?}");
    }
}

fn assert_state_invariants(input: &str, config: &Config) {
    let first = AppState::parse(input, config);
    let second = AppState::parse(input, config);
    assert_eq!(
        first.as_ref().map_err(ToString::to_string),
        second.as_ref().map_err(ToString::to_string),
        "state parsing must be deterministic for {input:?}"
    );
    if let Ok(state) = first {
        if state.risk.level == RiskLevel::None {
            assert_eq!(
                state.risk.reason, None,
                "cleared risk retained a reason from {input:?}"
            );
            assert_eq!(
                state.risk.source, None,
                "cleared risk retained a source from {input:?}"
            );
        } else {
            let reason = state
                .risk
                .reason
                .as_deref()
                .unwrap_or_else(|| panic!("signalled risk without reason from {input:?}"));
            assert!(
                !reason.trim().is_empty(),
                "signalled risk with blank reason from {input:?}"
            );
            assert!(
                state.risk.source.is_some(),
                "signalled risk without named source from {input:?}"
            );
        }
        let reparsed = AppState::parse(&state.serialize(), config)
            .unwrap_or_else(|error| panic!("serialized state must reparse: {error}"));
        assert_eq!(reparsed, state, "state round-trip changed {input:?}");
    }
}

const VALID_CONFIG: &str = "enabled = true\nmascot = lens\nrender = unicode\ncolor = on\n\
    motion = off\ndefault_mode = vigilance\ncare_plain_text = true\n\
    care_disable_color = false\nfigure = hejkal\nlanguage = local\n";

const VALID_STATE: &str = "enabled = true\nmode = vigilance\ncare = true\nrisk = high\n\
    reason = Review this before running it\nsource = explicit-user-input\n";

const VALID_PACK: &str = "id = \"example\"\nname = \"Example\"\nplace = \"Here\"\n\
    tier = \"amber\"\nstate = \"present\"\nown_language = \"cs\"\n\
    regional_language = \"sk\"\nreview_status = \"review pending\"\nreviewers = \"\"\n\
    scopes = \"terminal-preview\"\ncaps = \"\"\nsignature_own = \"Own.\"\n\
    signature_regional = \"Regional.\"\nsignature_en = \"English.\"\n\
    boundary_own = \"Own boundary.\"\nboundary_regional = \"Regional boundary.\"\n\
    boundary_en = \"No safety assessment was provided.\"\nalt = \"Example figure.\"\n\
    source = \"test fixture\"\n";

#[test]
fn mutated_config_never_panics_and_never_silently_overrides() {
    let mut rng = Rng::new(0x0D05_0001);
    for _ in 0..3_000 {
        assert_config_invariants(&mutate(&mut rng, VALID_CONFIG));
    }
}

#[test]
fn mutated_state_never_panics_and_never_silently_overrides() {
    let config = Config::default();
    let mut rng = Rng::new(0x0D05_0002);
    for _ in 0..3_000 {
        assert_state_invariants(&mutate(&mut rng, VALID_STATE), &config);
    }
}

#[test]
fn mutated_figure_pack_never_panics_and_keeps_boundary() {
    let mut rng = Rng::new(0x0D05_0003);
    for _ in 0..2_000 {
        let input = mutate(&mut rng, VALID_PACK);
        let first = FigurePack::parse(&input);
        let second = FigurePack::parse(&input);
        assert_eq!(
            first.as_ref().map_err(ToString::to_string),
            second.as_ref().map_err(ToString::to_string),
            "pack parsing must be deterministic for {input:?}"
        );
        if let Ok(pack) = first {
            assert!(!pack.id.is_empty(), "pack without id from {input:?}");
            assert!(!pack.name.is_empty(), "pack without name from {input:?}");
            assert!(
                !pack.boundary_en.is_empty(),
                "pack without boundary line from {input:?}"
            );
        }
    }
}

/// Structured generation: random `key = value` lines drawn from pools
/// mixing valid keys, unknown keys, valid values, and junk values.
/// Any duplicate or unknown key in the generated document must make
/// the whole document fail, whatever the values are.
#[test]
fn structured_config_with_duplicate_or_unknown_key_always_fails() {
    const KEYS: &[&str] = &[
        "enabled",
        "mascot",
        "render",
        "color",
        "motion",
        "default_mode",
        "care_plain_text",
        "care_disable_color",
        "figure",
        "language",
        "telemetry",
        "care",
        "risk",
        "",
        "Enabled",
    ];
    const VALUES: &[&str] = &[
        "true",
        "false",
        "on",
        "off",
        "yes",
        "1",
        "bunny",
        "dragon",
        "ascii",
        "serenity",
        "care",
        "hejkal",
        "none",
        "",
        "local",
        "en-GB",
        "true # comment",
        "TRUE",
    ];
    let known = |key: &str| {
        matches!(
            key,
            "enabled"
                | "mascot"
                | "render"
                | "color"
                | "motion"
                | "default_mode"
                | "care_plain_text"
                | "care_disable_color"
                | "figure"
                | "language"
        )
    };
    let mut rng = Rng::new(0x0D05_0004);
    for _ in 0..3_000 {
        let line_count = rng.below(7);
        let mut keys = Vec::new();
        let mut document = String::new();
        for _ in 0..line_count {
            let key = *rng.pick(KEYS);
            keys.push(key);
            let _ = writeln!(document, "{key} = {}", rng.pick(VALUES));
        }
        let has_duplicate = keys
            .iter()
            .enumerate()
            .any(|(index, key)| keys[..index].contains(key));
        let has_unknown = keys.iter().any(|key| !known(key));
        if has_duplicate || has_unknown {
            assert!(
                Config::parse(&document).is_err(),
                "duplicate/unknown key silently accepted: {document:?}"
            );
        }
        assert_config_invariants(&document);
    }
}

#[test]
fn structured_state_with_duplicate_or_unknown_key_always_fails() {
    const KEYS: &[&str] = &[
        "enabled",
        "mode",
        "care",
        "risk",
        "reason",
        "source",
        "telemetry",
        "default_mode",
        "",
        "Care",
    ];
    const VALUES: &[&str] = &[
        "true",
        "false",
        "on",
        "off",
        "serenity",
        "care",
        "clear",
        "caution",
        "high",
        "none",
        "Review this",
        "",
        "explicit-user-input",
        "someone-else",
        "bad\\escape",
        "trailing\\",
    ];
    let known = |key: &str| {
        matches!(
            key,
            "enabled" | "mode" | "care" | "risk" | "reason" | "source"
        )
    };
    let config = Config::default();
    let mut rng = Rng::new(0x0D05_0005);
    for _ in 0..3_000 {
        let line_count = rng.below(7);
        let mut keys = Vec::new();
        let mut document = String::new();
        for _ in 0..line_count {
            let key = *rng.pick(KEYS);
            keys.push(key);
            let _ = writeln!(document, "{key} = {}", rng.pick(VALUES));
        }
        let has_duplicate = keys
            .iter()
            .enumerate()
            .any(|(index, key)| keys[..index].contains(key));
        let has_unknown = keys.iter().any(|key| !known(key));
        if has_duplicate || has_unknown {
            assert!(
                AppState::parse(&document, &config).is_err(),
                "duplicate/unknown key silently accepted: {document:?}"
            );
        }
        assert_state_invariants(&document, &config);
    }
}

#[test]
fn mutated_enum_values_never_panic_and_canonicalise() {
    let mut rng = Rng::new(0x0D05_0006);
    let tokens = [
        "serenity",
        "flow",
        "vigilance",
        "detachment",
        "care",
        "bunny",
        "puff",
        "lens",
        "ascii",
        "unicode",
        "plain",
        "clear",
        "caution",
        "high",
        "local+regional",
        "local",
        "regional",
        "en-GB",
    ];
    for _ in 0..2_000 {
        let base = *rng.pick(&tokens);
        let token = mutate(&mut rng, base);
        if let Ok(mode) = token.parse::<Mode>() {
            assert_eq!(mode.as_str().parse::<Mode>(), Ok(mode));
        }
        if let Ok(mascot) = token.parse::<Mascot>() {
            assert_eq!(mascot.as_str().parse::<Mascot>(), Ok(mascot));
        }
        if let Ok(style) = token.parse::<RenderStyle>() {
            assert_eq!(style.as_str().parse::<RenderStyle>(), Ok(style));
        }
        if let Ok(level) = token.parse::<RiskLevel>() {
            assert_eq!(level.as_str().parse::<RiskLevel>(), Ok(level));
        }
        if let Ok(choice) = token.parse::<LanguageChoice>() {
            assert_eq!(choice.as_str().parse::<LanguageChoice>(), Ok(choice));
        }
    }
}

#[test]
fn malformed_config_documents_fail_closed() {
    let malformed = [
        // Silent-override attempts against care, mode, and scope.
        "care_plain_text = true\ncare_plain_text = false\n",
        "care_disable_color = true\ncare_disable_color = false\n",
        "default_mode = care\ndefault_mode = serenity\n",
        "figure = hejkal\nfigure = none\n",
        "language = local\nlanguage = en-GB\n",
        "enabled = true\nenabled = false\n",
        // Empty figure id is not "none" and must not parse as a scope.
        "figure =\n",
        "figure =   \n",
        // Booleans accept only true/false/on/off.
        "enabled = yes\n",
        "enabled = 1\n",
        "enabled = TRUE\n",
        "color = true # comment\n",
        "motion =\n",
        // Enum values are exact, not prefixes or suffixed.
        "mascot = bunny2\n",
        "mascot = bun\n",
        "render = ascii-art\n",
        "default_mode = serene\n",
        "language = en-US\n",
        "language = local+regional+extra\n",
        // Shape errors.
        "enabled true\n",
        "= true\n",
        "enabled == true\n",
        "unknown_key = true\n",
        "Enabled = true\n",
        "enabled = true\nstray line\n",
    ];
    for document in malformed {
        assert!(
            Config::parse(document).is_err(),
            "malformed config silently accepted: {document:?}"
        );
    }
}

#[test]
fn malformed_state_documents_fail_closed() {
    let config = Config::default();
    let malformed = [
        // Silent-override attempts against care and risk.
        "care = true\ncare = false\n",
        "risk = high\nreason = Review this\nrisk = clear\n",
        "mode = vigilance\nmode = serenity\n",
        "reason = First\nreason = Second\nrisk = high\n",
        "source = explicit-user-input\nsource = explicit-user-input\nrisk = high\nreason = x\n",
        // A reason or source with cleared risk is inconsistent state,
        // not a signal to quietly drop.
        "risk = clear\nreason = Review this\n",
        "risk = clear\nsource = explicit-user-input\n",
        "reason = Review this\n",
        // Signalled risk needs a non-blank reason and a known source.
        "risk = high\n",
        "risk = caution\nreason =\n",
        "risk = caution\nreason =   \n",
        "risk = high\nreason = x\nsource = someone-else\n",
        "risk = none\nreason = x\n",
        "risk = HIGH\nreason = x\nsource = bogus\n",
        // Persisted booleans are true/false only; on/off is CLI/config
        // spelling and must not leak into state.
        "care = on\n",
        "enabled = off\n",
        "care = yes\n",
        // Escape discipline in the reason.
        "risk = high\nreason = bad\\escape\n",
        "risk = high\nreason = trailing\\\n",
        // Shape errors.
        "care true\n",
        "= true\n",
        "unknown_key = true\n",
        "Care = true\n",
        "mode = serene\n",
    ];
    for document in malformed {
        assert!(
            AppState::parse(document, &config).is_err(),
            "malformed state silently accepted: {document:?}"
        );
    }
}

#[test]
fn duplicate_figure_pack_keys_fail_closed() {
    // A duplicated tier or scope line must not silently widen or
    // narrow the consent record.
    for document in [
        format!("{VALID_PACK}tier = \"green\"\n"),
        format!("{VALID_PACK}scopes = \"sticker,desktop\"\n"),
        format!("{VALID_PACK}reviewers = \"Someone\"\n"),
        format!("{VALID_PACK}boundary_en = \"\"\n"),
    ] {
        assert!(
            FigurePack::parse(&document).is_err(),
            "duplicate pack key silently accepted: {document:?}"
        );
    }
}

#[test]
fn valid_documents_still_parse() {
    let example = Config::parse(Config::example()).expect("shipped example parses");
    assert_eq!(example, Config::default());

    let config = Config::parse(VALID_CONFIG).expect("valid config parses");
    assert_eq!(config.mascot, Mascot::Lens);
    assert_eq!(config.default_mode, Mode::Vigilance);
    assert!(config.care.plain_text);
    assert_eq!(config.figure.as_deref(), Some("hejkal"));
    assert_eq!(config.language, LanguageChoice::LocalOnly);

    // Case-insensitive enum spelling is established valid input.
    assert_eq!("BUNNY".parse::<Mascot>(), Ok(Mascot::Bunny));
    assert_eq!("Serenity".parse::<Mode>(), Ok(Mode::Serenity));
    assert_eq!(
        "EN-gb".parse::<LanguageChoice>(),
        Ok(LanguageChoice::BritishOnly)
    );

    // Comments, blank lines, and surrounding whitespace are valid.
    assert!(Config::parse("\n# comment\n  enabled = off  \n\n").is_ok());
    assert!(Config::parse("").is_ok());

    let state = AppState::parse(VALID_STATE, &Config::default()).expect("valid state parses");
    assert!(state.care);
    assert_eq!(state.risk.level, RiskLevel::High);
    assert_eq!(
        AppState::parse(&state.serialize(), &Config::default()).expect("round-trip parses"),
        state
    );

    // Cleared risk with the empty reason/source lines serialize()
    // itself writes remains valid.
    let cleared = "enabled = true\nmode = serenity\ncare = false\nrisk = clear\n\
                   reason = \nsource = \n";
    let state = AppState::parse(cleared, &Config::default()).expect("cleared state parses");
    assert_eq!(state.risk.level, RiskLevel::None);
    assert_eq!(state.risk.reason, None);
    assert_eq!(state.risk.source, None);

    let pack = FigurePack::parse(VALID_PACK).expect("valid pack parses");
    assert_eq!(pack.scopes, vec!["terminal-preview".to_owned()]);
}
