// SPDX-License-Identifier: MPL-2.0

//! Thin shells generated from figure packs: sticker cards and the desktop
//! preview page. Shells depend on the core; if a shell cannot carry the
//! boundary line and the consent scope, it does not ship. Both generators
//! check the pack's consent scope first and refuse rather than soften.

use crate::{ConsentError, FigurePack, LanguageChoice, Mode, RenderStyle, RiskLevel, Surface};
use std::fmt::Write;

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn html_escape(value: &str) -> String {
    xml_escape(value)
}

/// One sticker card as SVG: the figure, its line in the chosen language
/// layers, and the no-assessment mark in miniature. A sticker that could
/// be read as "all clear" is a build failure; the boundary line is part of
/// the card, not a caption that can be cropped away in the generator.
///
/// # Errors
///
/// Returns [`ConsentError`] when the pack has no sticker scope, which is
/// the case for every amber pack without named reviewers and for every
/// threshold or proposal pack.
pub fn sticker_svg(
    pack: &FigurePack,
    mode: Mode,
    choice: LanguageChoice,
) -> Result<String, ConsentError> {
    pack.check_surface(Surface::Sticker)?;
    let art = pack.art(mode, RenderStyle::Unicode);
    let lines = pack.lines(choice);
    let mut text = String::new();
    let mut y = 150;
    for line in art.lines() {
        let _ = writeln!(
            text,
            "<text x=\"256\" y=\"{y}\" class=\"art\">{}</text>",
            xml_escape(line)
        );
        y += 34;
    }
    y += 16;
    for line in &lines {
        let _ = writeln!(
            text,
            "<text x=\"256\" y=\"{y}\" class=\"line\">{}</text>",
            xml_escape(line)
        );
        y += 30;
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\" \
         viewBox=\"0 0 512 512\" role=\"img\" aria-label=\"{}\">\n\
         <title>{} ({})</title>\n\
         <style>.art{{font:28px monospace;text-anchor:middle;fill:#1a1a1a}}\
         .line{{font:20px sans-serif;text-anchor:middle;fill:#1a1a1a}}\
         .mark{{font:16px sans-serif;text-anchor:middle;fill:#555}}</style>\n\
         <rect width=\"512\" height=\"512\" rx=\"48\" fill=\"#f7f3ea\"/>\n\
         <text x=\"256\" y=\"72\" class=\"line\">{}</text>\n\
         {text}\
         <text x=\"256\" y=\"472\" class=\"mark\">dosovoi: no safety assessment was provided</text>\n\
         </svg>\n",
        xml_escape(&pack.alt),
        xml_escape(&pack.name),
        xml_escape(mode.as_str()),
        xml_escape(&pack.name),
    ))
}

/// The signature motion as an animated SVG with a rest pose and a
/// reduced-motion still (the static [`sticker_svg`]). Tempo is deliberately
/// slow; the figure settles, it does not bounce for engagement. GIF raster
/// export is not in this preview and is not claimed.
///
/// # Errors
///
/// Returns [`ConsentError`] on the same terms as [`sticker_svg`].
pub fn sticker_animated_svg(
    pack: &FigurePack,
    mode: Mode,
    choice: LanguageChoice,
) -> Result<String, ConsentError> {
    let still = sticker_svg(pack, mode, choice)?;
    // Counterbalance for the Twins, a small settle for everything else.
    let (from, to) = if pack.id == "funicular-twins" {
        ("-10 6", "10 -6")
    } else {
        ("0 4", "0 -2")
    };
    let animated = still.replacen(
        "<rect",
        &format!(
            "<g><animateTransform attributeName=\"transform\" type=\"translate\" \
             values=\"{from};{to};{from}\" dur=\"6s\" repeatCount=\"indefinite\"/>\n<rect"
        ),
        1,
    );
    Ok(animated.replacen("</svg>", "</g>\n</svg>", 1))
}

/// The high-risk plain-text card. Art is suppressed; the warning the user
/// supplied is named with its reason, and nothing on the card reassures.
#[must_use]
pub fn high_risk_card(reason: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\" \
         viewBox=\"0 0 512 512\" role=\"img\" aria-label=\"High risk warning, art suppressed\">\n\
         <title>High risk</title>\n\
         <rect width=\"512\" height=\"512\" rx=\"48\" fill=\"#ffffff\"/>\n\
         <text x=\"256\" y=\"200\" font=\"bold 32px sans-serif\" text-anchor=\"middle\">WARNING [HIGH RISK]</text>\n\
         <text x=\"256\" y=\"260\" font=\"20px sans-serif\" text-anchor=\"middle\">{}</text>\n\
         <text x=\"256\" y=\"320\" font=\"16px sans-serif\" text-anchor=\"middle\">Signal source: explicit user input. Art suppressed.</text>\n\
         </svg>\n",
        xml_escape(reason)
    )
}

/// A self-contained desktop preview page: no network, no telemetry, no
/// initiation. It changes only when regenerated with a new signal, honours
/// reduced motion, has a pause-all control, and suppresses art on high
/// risk exactly as the terminal does. This is the preview shell for the
/// desktop gate, not a tray application, and it says so on the page.
///
/// # Errors
///
/// Returns [`ConsentError`] when the pack has no desktop or
/// desktop-preview scope.
pub fn desktop_html(
    pack: &FigurePack,
    mode: Mode,
    choice: LanguageChoice,
    risk: RiskLevel,
    reason: Option<&str>,
) -> Result<String, ConsentError> {
    if pack.check_surface(Surface::Desktop).is_err() {
        pack.check_surface(Surface::DesktopPreview)?;
    }
    let art = if risk == RiskLevel::High {
        "Art suppressed: high-risk signal supplied separately.".to_owned()
    } else {
        pack.art(mode, RenderStyle::Unicode).to_owned()
    };
    let warning = match (risk, reason) {
        (RiskLevel::High, Some(reason)) => {
            format!(
                "<p role=\"alert\"><strong>WARNING [HIGH RISK]:</strong> {}</p>",
                html_escape(reason)
            )
        }
        (RiskLevel::Caution, Some(reason)) => {
            format!(
                "<p role=\"alert\"><strong>WARNING [CAUTION]:</strong> {}</p>",
                html_escape(reason)
            )
        }
        _ => "<p>Risk signal: none supplied; no safety assessment performed.</p>".to_owned(),
    };
    let lines = pack
        .lines(choice)
        .iter()
        .map(|line| format!("<p>{}</p>", html_escape(line)))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!(
        "<!DOCTYPE html>\n<html lang=\"en-GB\">\n<head><meta charset=\"utf-8\">\n\
         <title>Dosovoi desktop preview: {name}</title>\n\
         <style>body{{font-family:sans-serif;background:#f7f3ea;color:#1a1a1a}}\
         pre{{font-size:1.4rem}}@media (prefers-reduced-motion: reduce){{*{{animation:none!important}}}}\
         .figure{{animation:settle 6s ease-in-out infinite}}\
         @keyframes settle{{0%,100%{{transform:translateY(4px)}}50%{{transform:translateY(-2px)}}}}\
         body.paused .figure{{animation:none}}</style></head>\n<body>\n\
         <main>\n{warning}\n\
         <pre class=\"figure\" aria-label=\"{alt}\">{art}</pre>\n\
         <p>{name} ({place}). Mode: {mode}.</p>\n{lines}\n\
         <p>Consent tier: {tier}; state: {state}; {review}</p>\n\
         <p>Translations: careful, unreviewed until a named reviewer clears them.</p>\n\
         <p>This desktop preview never initiates, sends nothing, and is not a tray application.</p>\n\
         <button type=\"button\" onclick=\"document.body.classList.toggle('paused')\">Pause all motion</button>\n\
         </main>\n</body>\n</html>\n",
        name = html_escape(&pack.name),
        alt = html_escape(&pack.alt),
        art = html_escape(&art),
        place = html_escape(&pack.place),
        mode = mode.as_str(),
        tier = pack.tier.as_str(),
        state = pack.state.as_str(),
        review = html_escape(&pack.review_status),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure_by_id;

    #[test]
    fn sticker_carries_boundary_and_refuses_amber() {
        let twins = figure_by_id("funicular-twins").unwrap();
        let svg = sticker_svg(&twins, Mode::Serenity, LanguageChoice::LocalRegional).unwrap();
        assert!(svg.contains("No safety assessment was provided."));
        assert!(svg.contains("Оценка безопасности не предоставлялась."));
        let hejkal = figure_by_id("hejkal").unwrap();
        assert!(sticker_svg(&hejkal, Mode::Serenity, LanguageChoice::LocalRegional).is_err());
        let animated =
            sticker_animated_svg(&twins, Mode::Flow, LanguageChoice::BritishOnly).unwrap();
        assert!(animated.contains("animateTransform"));
    }

    #[test]
    fn desktop_never_initiates_and_suppresses_art_on_high_risk() {
        let proposal = figure_by_id("zizek-proposal").unwrap();
        let page = desktop_html(
            &proposal,
            Mode::Serenity,
            LanguageChoice::LocalRegional,
            RiskLevel::High,
            Some("Named external condition"),
        )
        .unwrap();
        assert!(page.contains("WARNING [HIGH RISK]"));
        assert!(page.contains("Art suppressed"));
        assert!(page.contains("never initiates"));
        assert!(page.contains("prefers-reduced-motion"));
        assert!(!page.contains("http://") && !page.contains("https://"));
        let hejkal = figure_by_id("hejkal").unwrap();
        assert!(desktop_html(
            &hejkal,
            Mode::Serenity,
            LanguageChoice::LocalRegional,
            RiskLevel::None,
            None
        )
        .is_err());
    }

    #[test]
    fn high_risk_card_has_no_art_and_names_reason() {
        let card = high_risk_card("Review <this> input");
        assert!(card.contains("WARNING [HIGH RISK]"));
        assert!(card.contains("Review &lt;this&gt; input"));
    }
}
