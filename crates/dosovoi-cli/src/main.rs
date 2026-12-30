// SPDX-License-Identifier: MPL-2.0

use dosovoi_core::{
    build_view, builtin_figures, desktop_html, figure_by_id, high_risk_card, render_figure,
    render_text, sticker_animated_svg, sticker_svg, validate_caps, AppState, Config, Event,
    LanguageChoice, Mode, PresentationOptions, RenderStyle, RiskLevel, RiskSignal,
};
use std::{
    env,
    ffi::OsString,
    fmt,
    fmt::Write as _,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

const HELP: &str = "DOSovoi — deterministic, non-agentic terminal mascots

Usage:
  dosovoi [--config PATH] <command>

Commands:
  preview [--pet PET | --figure FIGURE] [--mode MODE] [--lang CHOICE]
          [--ascii|--unicode|--plain] [--no-color]
  figures [show FIGURE]
  stickers --out DIR [--figure FIGURE] [--lang CHOICE]
  desktop --figure FIGURE --out PATH [--mode MODE] [--lang CHOICE]
  mode <serenity|flow|vigilance|detachment|care>
  care <on|off>
  signal <caution|high> --reason TEXT
  signal clear
  status
  enable | disable
  config <path|show|init>
  help

Pets: bunny, puff, lens
Figures: hejkal, permonik, funicular-twins, empty-chair,
         rusalka-threshold, zizek-proposal (desktop preview only)
Language choice: local+regional (default), local, regional, en-GB.
Amber figures are private preview until named reviewers clear a scope;
the sticker and desktop generators refuse scopes that are not granted.

Risk comes only from an explicit signal command. Mascot state is not a safety
assessment. NO_COLOR disables ANSI colour. Every command exits immediately.
";

#[derive(Debug)]
struct CliError(String);

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        Self(error.to_string())
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("dosovoi: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(mut args: Vec<String>) -> Result<(), CliError> {
    if matches!(
        args.first().map(String::as_str),
        None | Some("help" | "--help" | "-h")
    ) {
        print!("{HELP}");
        return Ok(());
    }
    if matches!(args.first().map(String::as_str), Some("--version" | "-V")) {
        println!("dosovoi {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let config_path = take_config_path(&mut args)?.unwrap_or_else(default_config_path);
    let config = load_config(&config_path)?;
    let state_path = state_path(&config_path);
    let mut state = load_state(&state_path, &config)?;
    let command = args
        .first()
        .ok_or_else(|| CliError("missing command; try 'dosovoi help'".into()))?
        .clone();
    args.remove(0);

    match command.as_str() {
        "preview" => preview_command(&args, &config, &mut state)?,
        "figures" => figures_command(&args)?,
        "stickers" => stickers_command(&args, &state)?,
        "desktop" => desktop_command(&args, &state)?,
        "status" => {
            expect_empty(&args, "status")?;
            show(
                &config,
                &state,
                environment_options(PresentationOptions::from_config(&config)),
            );
        }
        "mode" => {
            let mode: Mode = one_value(&args, "mode <MODE>")?
                .parse()
                .map_err(display_error)?;
            if mode == Mode::Care {
                state.apply(Event::SetCare(true));
            } else {
                state.apply(Event::SetMode(mode));
            }
            save_state(&state_path, &state)?;
            show(
                &config,
                &state,
                environment_options(PresentationOptions::from_config(&config)),
            );
        }
        "care" => {
            let enabled = parse_on_off(one_value(&args, "care <on|off>")?)?;
            state.apply(Event::SetCare(enabled));
            save_state(&state_path, &state)?;
            show(
                &config,
                &state,
                environment_options(PresentationOptions::from_config(&config)),
            );
        }
        "signal" => {
            let signal = parse_signal(&args)?;
            state.apply(Event::SetRisk(signal));
            save_state(&state_path, &state)?;
            show(
                &config,
                &state,
                environment_options(PresentationOptions::from_config(&config)),
            );
        }
        "enable" | "disable" => {
            expect_empty(&args, &command)?;
            state.apply(Event::SetEnabled(command == "enable"));
            save_state(&state_path, &state)?;
            show(
                &config,
                &state,
                environment_options(PresentationOptions::from_config(&config)),
            );
        }
        "config" => config_command(&args, &config_path, &config)?,
        _ => {
            return Err(CliError(format!(
                "unknown command {command:?}; try 'dosovoi help'"
            )))
        }
    }
    Ok(())
}

fn take_config_path(args: &mut Vec<String>) -> Result<Option<PathBuf>, CliError> {
    if args.first().map(String::as_str) != Some("--config") {
        return Ok(env::var_os("DOSOVOI_CONFIG").map(PathBuf::from));
    }
    if args.len() < 2 {
        return Err(CliError("--config requires a path".into()));
    }
    let path = PathBuf::from(args.remove(1));
    args.remove(0);
    Ok(Some(path))
}

fn default_config_path() -> PathBuf {
    if let Some(base) = env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(base).join("dosovoi/config");
    }
    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home).join(".config/dosovoi/config");
    }
    PathBuf::from(".dosovoi-config")
}

fn state_path(config_path: &Path) -> PathBuf {
    let mut value: OsString = config_path.as_os_str().to_owned();
    value.push(".state");
    PathBuf::from(value)
}

fn load_config(path: &Path) -> Result<Config, CliError> {
    match fs::read_to_string(path) {
        Ok(contents) => Config::parse(&contents).map_err(display_error),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(CliError(format!("cannot read {}: {error}", path.display()))),
    }
}

fn load_state(path: &Path, config: &Config) -> Result<AppState, CliError> {
    match fs::read_to_string(path) {
        Ok(contents) => AppState::parse(&contents, config).map_err(display_error),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(AppState::from_config(config)),
        Err(error) => Err(CliError(format!("cannot read {}: {error}", path.display()))),
    }
}

fn save_state(path: &Path, state: &AppState) -> Result<(), CliError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".tmp-{}", std::process::id()));
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, state.serialize())?;
    fs::rename(&temporary, path)?;
    Ok(())
}

fn preview_command(args: &[String], config: &Config, state: &mut AppState) -> Result<(), CliError> {
    let preview = preview_options(args, config)?;
    if let Some(mode) = preview.mode {
        if mode == Mode::Care {
            state.apply(Event::SetCare(true));
        } else {
            state.apply(Event::SetMode(mode));
        }
    }
    if let Some(figure_id) = &preview.figure {
        show_figure(state, figure_id, preview.options.style, preview.language)
    } else {
        show(config, state, preview.options);
        Ok(())
    }
}

struct Preview {
    options: PresentationOptions,
    mode: Option<Mode>,
    figure: Option<String>,
    language: LanguageChoice,
}

fn preview_options(args: &[String], config: &Config) -> Result<Preview, CliError> {
    let mut options = PresentationOptions::from_config(config);
    let mut mode = None;
    let mut figure = config.figure.clone();
    let mut language = config.language;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--pet" => {
                index += 1;
                options.mascot = args
                    .get(index)
                    .ok_or_else(|| CliError("--pet requires a value".into()))?
                    .parse()
                    .map_err(display_error)?;
                figure = None;
            }
            "--figure" => {
                index += 1;
                figure = Some(
                    args.get(index)
                        .ok_or_else(|| CliError("--figure requires a value".into()))?
                        .clone(),
                );
            }
            "--lang" => {
                index += 1;
                language = args
                    .get(index)
                    .ok_or_else(|| CliError("--lang requires a value".into()))?
                    .parse()
                    .map_err(display_error)?;
            }
            "--mode" => {
                index += 1;
                mode = Some(
                    args.get(index)
                        .ok_or_else(|| CliError("--mode requires a value".into()))?
                        .parse()
                        .map_err(display_error)?,
                );
            }
            "--ascii" => options.style = RenderStyle::Ascii,
            "--unicode" => options.style = RenderStyle::Unicode,
            "--plain" => options.style = RenderStyle::Plain,
            "--no-color" => options.color = false,
            other => return Err(CliError(format!("unknown preview option {other:?}"))),
        }
        index += 1;
    }
    Ok(Preview {
        options: environment_options(options),
        mode,
        figure,
        language,
    })
}

fn show_figure(
    state: &AppState,
    figure_id: &str,
    style: RenderStyle,
    language: LanguageChoice,
) -> Result<(), CliError> {
    let pack = figure_by_id(figure_id).ok_or_else(|| {
        CliError(format!(
            "unknown figure {figure_id:?}; try 'dosovoi figures'"
        ))
    })?;
    pack.check_surface(dosovoi_core::Surface::TerminalPreview)
        .map_err(display_error)?;
    if state.risk.level == RiskLevel::None {
        println!("Risk signal: none supplied; no safety assessment performed.");
        println!();
    } else {
        println!(
            "WARNING [{}]: {}",
            if state.risk.level == RiskLevel::High {
                "HIGH RISK"
            } else {
                "CAUTION"
            },
            state.risk.reason.as_deref().unwrap_or_default()
        );
        println!("Signal source: explicit user input");
        println!();
    }
    print!(
        "{}",
        render_figure(
            &pack,
            state.mode,
            style,
            language,
            state.risk.level,
            state.care
        )
    );
    Ok(())
}

fn figures_command(args: &[String]) -> Result<(), CliError> {
    let packs = builtin_figures();
    validate_caps(&packs).map_err(display_error)?;
    if args.is_empty() {
        for pack in &packs {
            println!(
                "{}  {}  tier={} state={} scopes={}",
                pack.id,
                pack.name,
                pack.tier.as_str(),
                pack.state.as_str(),
                pack.scopes.join(",")
            );
            println!("    {}", pack.review_status);
        }
        println!("Caps: China 0, USA 0, depicted Slavic pool at most 2. Caps hold.");
        return Ok(());
    }
    if args.len() == 2 && args[0] == "show" {
        let pack = figure_by_id(&args[1])
            .ok_or_else(|| CliError(format!("unknown figure {:?}", args[1])))?;
        println!("{} ({})", pack.name, pack.place);
        println!(
            "Tier: {}; state: {}",
            pack.tier.as_str(),
            pack.state.as_str()
        );
        println!("Own language: {}", pack.own_language);
        println!("Regional language: {}", pack.regional_language);
        println!(
            "Reviewers: {}",
            if pack.reviewers.is_empty() {
                "none named yet".to_owned()
            } else {
                pack.reviewers.join(", ")
            }
        );
        println!("Scopes granted: {}", pack.scopes.join(", "));
        println!("Review status: {}", pack.review_status);
        println!("Source: {}", pack.source);
        println!("Status text: {}", pack.alt);
        return Ok(());
    }
    Err(CliError("expected figures [show FIGURE]".into()))
}

fn option_value<'a>(args: &'a [String], flag: &str) -> Result<Option<&'a str>, CliError> {
    let mut found = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == flag {
            found = Some(
                args.get(index + 1)
                    .ok_or_else(|| CliError(format!("{flag} requires a value")))?
                    .as_str(),
            );
            index += 1;
        }
        index += 1;
    }
    Ok(found)
}

fn stickers_command(args: &[String], state: &AppState) -> Result<(), CliError> {
    let out = option_value(args, "--out")?
        .ok_or_else(|| CliError("stickers requires --out DIR".into()))?;
    let language: LanguageChoice = option_value(args, "--lang")?
        .map(str::parse)
        .transpose()
        .map_err(display_error)?
        .unwrap_or_default();
    let packs = match option_value(args, "--figure")? {
        Some(id) => {
            vec![figure_by_id(id).ok_or_else(|| CliError(format!("unknown figure {id:?}")))?]
        }
        None => builtin_figures(),
    };
    validate_caps(&builtin_figures()).map_err(display_error)?;
    fs::create_dir_all(out)?;
    let mut manifest = String::from(
        "Dosovoi sticker preview. GIF raster export is not in this preview;          animated SVG carries the signature motion with a rest pose.
",
    );
    let mut written = 0;
    for pack in &packs {
        for &mode in Mode::ALL {
            match sticker_svg(pack, mode, language) {
                Ok(svg) => {
                    let name = format!("{}-{}.svg", pack.id, mode.as_str());
                    fs::write(Path::new(out).join(&name), svg)?;
                    let animated =
                        sticker_animated_svg(pack, mode, language).map_err(display_error)?;
                    let animated_name = format!("{}-{}.animated.svg", pack.id, mode.as_str());
                    fs::write(Path::new(out).join(&animated_name), animated)?;
                    let _ = writeln!(manifest, "written {name} {animated_name}");
                    written += 1;
                }
                Err(error) => {
                    let _ = writeln!(manifest, "refused {}-{}: {error}", pack.id, mode);
                    break;
                }
            }
        }
    }
    let reason = state
        .risk
        .reason
        .clone()
        .unwrap_or_else(|| "Example high-risk card; no signal supplied here.".into());
    fs::write(
        Path::new(out).join("high-risk-plain.svg"),
        high_risk_card(&reason),
    )?;
    manifest.push_str(
        "written high-risk-plain.svg
",
    );
    fs::write(Path::new(out).join("manifest.txt"), &manifest)?;
    print!("{manifest}");
    println!("Sticker cards written: {written} figure/mode pairs plus the high-risk card.");
    Ok(())
}

fn desktop_command(args: &[String], state: &AppState) -> Result<(), CliError> {
    let figure_id = option_value(args, "--figure")?
        .ok_or_else(|| CliError("desktop requires --figure FIGURE".into()))?;
    let out = option_value(args, "--out")?
        .ok_or_else(|| CliError("desktop requires --out PATH".into()))?;
    let language: LanguageChoice = option_value(args, "--lang")?
        .map(str::parse)
        .transpose()
        .map_err(display_error)?
        .unwrap_or_default();
    let mode: Mode = option_value(args, "--mode")?
        .map(str::parse)
        .transpose()
        .map_err(display_error)?
        .unwrap_or(state.mode);
    let pack =
        figure_by_id(figure_id).ok_or_else(|| CliError(format!("unknown figure {figure_id:?}")))?;
    let page = desktop_html(
        &pack,
        mode,
        language,
        state.risk.level,
        state.risk.reason.as_deref(),
    )
    .map_err(display_error)?;
    fs::write(out, page)?;
    println!("Wrote desktop preview for {} to {out}", pack.name);
    println!("It never initiates and sends nothing. Open it locally to review.");
    Ok(())
}

fn environment_options(mut options: PresentationOptions) -> PresentationOptions {
    if env::var_os("NO_COLOR").is_some() {
        options.color = false;
    }
    options
}

fn parse_signal(args: &[String]) -> Result<RiskSignal, CliError> {
    let level: RiskLevel = args
        .first()
        .ok_or_else(|| CliError("signal requires caution, high, or clear".into()))?
        .parse()
        .map_err(display_error)?;
    if level == RiskLevel::None {
        if args.len() != 1 {
            return Err(CliError("signal clear takes no reason".into()));
        }
        return Ok(RiskSignal::clear());
    }
    if args.len() != 3 || args.get(1).map(String::as_str) != Some("--reason") {
        return Err(CliError(
            "signal caution/high requires --reason TEXT".into(),
        ));
    }
    RiskSignal::new(level, args.get(2).cloned()).map_err(display_error)
}

fn show(config: &Config, state: &AppState, options: PresentationOptions) {
    print!("{}", render_text(&build_view(config, state, options)));
}

fn config_command(args: &[String], path: &Path, config: &Config) -> Result<(), CliError> {
    match one_value(args, "config <path|show|init>")? {
        "path" => println!("{}", path.display()),
        "show" => print!("{}", serialize_config(config)),
        "init" => {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                fs::create_dir_all(parent)?;
            }
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|error| {
                    CliError(format!(
                        "cannot create {} without overwriting: {error}",
                        path.display()
                    ))
                })?;
            file.write_all(Config::example().as_bytes())?;
            println!("Created {}", path.display());
        }
        value => return Err(CliError(format!("unknown config command {value:?}"))),
    }
    Ok(())
}

fn serialize_config(config: &Config) -> String {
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
        config.language
    )
}

fn one_value<'a>(args: &'a [String], usage: &str) -> Result<&'a str, CliError> {
    if args.len() == 1 {
        Ok(&args[0])
    } else {
        Err(CliError(format!("expected {usage}")))
    }
}

fn expect_empty(args: &[String], usage: &str) -> Result<(), CliError> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(CliError(format!("{usage} takes no arguments")))
    }
}

fn parse_on_off(value: &str) -> Result<bool, CliError> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(CliError(format!("expected on or off, got {value:?}"))),
    }
}

fn display_error(error: impl fmt::Display) -> CliError {
    CliError(error.to_string())
}
