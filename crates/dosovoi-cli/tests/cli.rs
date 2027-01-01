// SPDX-License-Identifier: MPL-2.0

use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn sandbox() -> (PathBuf, PathBuf) {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let directory =
        std::env::temp_dir().join(format!("dosovoi-cli-test-{}-{unique}", std::process::id()));
    fs::create_dir_all(&directory).expect("create test sandbox");
    let config = directory.join("config");
    (directory, config)
}

fn run(config: &PathBuf, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dosovoi"));
    command.arg("--config").arg(config).args(args);
    command.output().expect("run dosovoi")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("UTF-8 output")
}

#[test]
fn help_documents_non_agency_boundary_and_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_dosovoi"))
        .arg("help")
        .output()
        .expect("run help");
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("deterministic, non-agentic"));
    assert!(text.contains("signal <caution|high> --reason TEXT"));
    assert!(text.contains("Mascot state is not a safety"));
}

#[test]
fn representative_commands_persist_warning_across_mode_and_care() {
    let (directory, config) = sandbox();

    let preview = run(
        &config,
        &[
            "preview",
            "--pet",
            "puff",
            "--mode",
            "detachment",
            "--ascii",
        ],
    );
    assert!(preview.status.success());
    assert!(stdout(&preview).contains("Puff mascot in a resting posture"));

    let signal = run(
        &config,
        &[
            "signal",
            "caution",
            "--reason",
            "Review generated command before execution",
        ],
    );
    assert!(signal.status.success());
    assert!(stdout(&signal).starts_with("WARNING [CAUTION]"));
    assert!(stdout(&signal).contains("Signal source: explicit user input"));

    assert!(run(&config, &["mode", "flow"]).status.success());
    let care = run(&config, &["care", "on"]);
    assert!(care.status.success());
    let care_text = stdout(&care);
    assert!(care_text.starts_with("WARNING [CAUTION]"));
    assert!(care_text.contains("Mode: care"));

    let status = run(&config, &["status"]);
    let status_text = stdout(&status);
    assert!(status_text.contains("Review generated command before execution"));
    assert!(status_text.contains("Care: on"));

    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn unsignalled_and_high_risk_outputs_preserve_the_evidence_boundary() {
    let (directory, config) = sandbox();
    let flow = run(&config, &["preview", "--mode", "flow"]);
    assert!(flow.status.success());
    assert!(stdout(&flow)
        .starts_with("Risk signal: none supplied; no safety assessment performed.\n\n"));

    let high = run(
        &config,
        &[
            "signal",
            "high",
            "--reason",
            "Separate system reported a high-risk condition",
        ],
    );
    assert!(high.status.success());
    let high_text = stdout(&high);
    assert!(high_text.starts_with("WARNING [HIGH RISK]"));
    assert!(high_text.contains("Signal source: explicit user input\n\n"));
    assert!(!high_text.contains("(\\_/)"));
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn high_signal_requires_a_reason() {
    let (directory, config) = sandbox();
    let output = run(&config, &["signal", "high"]);
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .expect("UTF-8 error")
        .contains("requires --reason"));
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn no_color_overrides_configuration() {
    let (directory, config) = sandbox();
    fs::write(
        &config,
        "enabled=true\nmascot=lens\nrender=plain\ncolor=true\nmotion=false\n\
         default_mode=serenity\ncare_plain_text=true\ncare_disable_color=true\n",
    )
    .expect("write test config");
    let output = Command::new(env!("CARGO_BIN_EXE_dosovoi"))
        .env("NO_COLOR", "1")
        .arg("--config")
        .arg(&config)
        .args(["signal", "high", "--reason", "Named signal"])
        .output()
        .expect("run dosovoi");
    let text = stdout(&output);
    assert!(text.starts_with("WARNING [HIGH RISK]"));
    assert!(!text.contains('\u{1b}'));
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn disabling_is_immediate_but_does_not_erase_active_warning() {
    let (directory, config) = sandbox();
    assert!(run(
        &config,
        &["signal", "high", "--reason", "Separate system signal"]
    )
    .status
    .success());
    let output = run(&config, &["disable"]);
    let text = stdout(&output);
    assert!(text.starts_with("WARNING [HIGH RISK]"));
    assert!(text.contains("Mascot status: disabled."));
    assert!(!text.to_ascii_lowercase().contains("come back"));
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn figure_preview_shows_layers_review_flag_and_boundary() {
    let (_directory, config) = sandbox();
    let preview = run(
        &config,
        &["preview", "--figure", "hejkal", "--mode", "vigilance"],
    );
    assert!(preview.status.success());
    let text = stdout(&preview);
    assert!(text.contains("Slyšel jsem to. Neodpovídám za tebe."));
    assert!(text.contains("Počul som to."));
    assert!(text.contains("No safety assessment was provided."));
    assert!(text.contains("review pending"));
    assert!(text.contains("Translations: careful, unreviewed"));

    let figures = run(&config, &["figures"]);
    assert!(figures.status.success());
    assert!(stdout(&figures).contains("Caps hold."));
}

#[test]
fn stickers_write_green_and_refuse_amber_and_threshold() {
    let (directory, config) = sandbox();
    let out = directory.join("stickers");
    let output = run(&config, &["stickers", "--out", out.to_str().unwrap()]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("written funicular-twins-serenity.svg"));
    assert!(text.contains("refused hejkal-serenity"));
    assert!(text.contains("refused rusalka-threshold-serenity"));
    assert!(out.join("empty-chair-care.svg").exists());
    assert!(out.join("high-risk-plain.svg").exists());
    assert!(!out.join("hejkal-serenity.svg").exists());
}

#[test]
fn desktop_preview_is_local_and_refuses_ungranted_figure() {
    let (directory, config) = sandbox();
    let page = directory.join("desktop.html");
    let output = run(
        &config,
        &[
            "desktop",
            "--figure",
            "zizek-proposal",
            "--out",
            page.to_str().unwrap(),
        ],
    );
    assert!(output.status.success());
    let html = fs::read_to_string(&page).unwrap();
    assert!(html.contains("never initiates"));
    assert!(html.contains("No safety assessment was provided."));
    assert!(!html.contains("https://"));

    let refused = run(
        &config,
        &[
            "desktop",
            "--figure",
            "hejkal",
            "--out",
            directory.join("no.html").to_str().unwrap(),
        ],
    );
    assert!(!refused.status.success());
}

#[test]
fn option_only_commands_reject_unknown_and_duplicate_flags() {
    let (directory, config) = sandbox();
    let out = directory.join("stickers");
    let unknown = run(
        &config,
        &["stickers", "--out", out.to_str().unwrap(), "--bogus", "x"],
    );
    assert!(!unknown.status.success());
    assert!(!out.exists(), "unknown flag must fail before writing");

    let duplicate = run(
        &config,
        &[
            "desktop",
            "--figure",
            "funicular-twins",
            "--figure",
            "empty-chair",
            "--out",
            directory.join("desktop.html").to_str().unwrap(),
        ],
    );
    assert!(!duplicate.status.success());
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

fn run_in(directory: &PathBuf, config: &PathBuf, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_dosovoi"));
    command
        .current_dir(directory)
        .arg("--config")
        .arg(config)
        .args(args);
    command.output().expect("run dosovoi")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("UTF-8 error")
}

#[test]
fn malformed_cli_arguments_fail_closed_without_writing_state() {
    let (directory, config) = sandbox();
    let state = directory.join("config.state");
    // Each of these is malformed and must fail rather than silently
    // pick a care, risk, figure, language, or output scope.
    let malformed: &[&[&str]] = &[
        // Duplicate or conflicting preview options.
        &["preview", "--pet", "bunny", "--pet", "puff"],
        &["preview", "--mode", "serenity", "--mode", "care"],
        &["preview", "--figure", "hejkal", "--figure", "empty-chair"],
        &["preview", "--lang", "local", "--lang", "regional"],
        &["preview", "--ascii", "--plain"],
        &["preview", "--ascii", "--ascii"],
        &["preview", "--no-color", "--no-color"],
        &["preview", "--pet", "bunny", "--figure", "hejkal"],
        &["preview", "--figure", "hejkal", "--pet", "bunny"],
        // Unknown, positional, missing-value, and flag-as-value forms.
        &["preview", "--bogus"],
        &["preview", "bunny"],
        &["preview", "--pet"],
        &["preview", "--figure"],
        &["preview", "--figure", "--mode", "care"],
        &["preview", "--mode", "--ascii"],
        &["preview", "--pet", "dragon"],
        &["preview", "--mode", "serene"],
        &["preview", "--lang", "en-US"],
        // Signal discipline: reason is mandatory, exact, and non-blank.
        &["signal"],
        &["signal", "high"],
        &["signal", "high", "--reason"],
        &["signal", "high", "--reason", "   "],
        &["signal", "caution", "--reason", "x", "extra"],
        &["signal", "clear", "--reason", "x"],
        &["signal", "bogus", "--reason", "x"],
        &["signal", "high", "reason", "x"],
        // One-value and no-argument commands reject extras.
        &["mode"],
        &["mode", "flow", "extra"],
        &["mode", "bogus"],
        &["care"],
        &["care", "yes"],
        &["care", "on", "extra"],
        &["status", "extra"],
        &["enable", "extra"],
        &["disable", "extra"],
        &["config"],
        &["config", "bogus"],
        &["config", "show", "extra"],
        &["figures", "show"],
        &["figures", "show", "hejkal", "extra"],
        &["figures", "bogus"],
        &["figures", "show", "no-such-figure"],
        &["bogus-command"],
        // Option-only generators: flag-as-value must not become a
        // path, and missing/duplicate/unknown options write nothing.
        &["stickers", "--out", "--figure"],
        &["stickers", "--out"],
        &["stickers", "positional"],
        &["desktop", "--figure", "empty-chair", "--out", "--lang"],
        &["desktop", "--out", "page.html"],
        &["desktop", "--figure", "empty-chair"],
    ];
    for args in malformed {
        let output = run_in(&directory, &config, args);
        assert!(
            !output.status.success(),
            "malformed arguments silently accepted: {args:?}"
        );
        assert_eq!(
            output.status.code(),
            Some(2),
            "malformed arguments must exit 2, not panic: {args:?}"
        );
        assert!(
            !stderr(&output).contains("panicked"),
            "malformed arguments panicked: {args:?}"
        );
        assert!(!state.exists(), "malformed arguments wrote state: {args:?}");
    }
    // Nothing was written into the working directory either: no
    // directory or file named after a flag-as-value.
    let written: Vec<_> = fs::read_dir(&directory)
        .expect("read sandbox")
        .map(|entry| entry.expect("sandbox entry").file_name())
        .collect();
    assert!(
        written.is_empty(),
        "malformed arguments wrote files: {written:?}"
    );
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn malformed_config_and_state_files_fail_closed_via_cli() {
    let (directory, config) = sandbox();
    fs::write(&config, "care_plain_text = true\ncare_plain_text = false\n")
        .expect("write malformed config");
    let output = run(&config, &["status"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("duplicate key"));

    fs::write(&config, "enabled = true\n").expect("write valid config");
    let state = directory.join("config.state");
    for malformed_state in [
        "risk = high\n",
        "care = true\ncare = false\n",
        "risk = clear\nreason = Review this\n",
        "risk = caution\nreason = bad\\escape\n",
    ] {
        fs::write(&state, malformed_state).expect("write malformed state");
        let output = run(&config, &["status"]);
        assert!(
            !output.status.success(),
            "malformed state silently accepted: {malformed_state:?}"
        );
        // The malformed file is left exactly as found: no silent
        // repair, no cleared warning.
        assert_eq!(
            fs::read_to_string(&state).expect("read state back"),
            malformed_state
        );
    }
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

/// Deterministic fuzz-style argument vectors: a seeded generator
/// assembles token sequences from the command vocabulary. Every run
/// must exit 0 or 2 and never panic, whatever it assembles. Output
/// generators (`stickers`, `desktop`, `config init`) are excluded so
/// a random success can only touch the sandbox state file.
#[test]
fn seeded_random_argument_vectors_never_panic() {
    const TOKENS: &[&str] = &[
        "preview",
        "status",
        "mode",
        "care",
        "signal",
        "clear",
        "high",
        "caution",
        "--reason",
        "Review this",
        "on",
        "off",
        "serenity",
        "flow",
        "vigilance",
        "--pet",
        "bunny",
        "puff",
        "--figure",
        "hejkal",
        "--mode",
        "--lang",
        "local",
        "--ascii",
        "--plain",
        "--unicode",
        "--no-color",
        "enable",
        "disable",
        "figures",
        "show",
        "bogus",
        "--bogus",
        "",
    ];
    let (directory, config) = sandbox();
    // Seeded xorshift64*, fixed so failures reproduce exactly.
    let mut state: u64 = 0x0D05_0010;
    let mut next = move || {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    for _ in 0..160 {
        let length = usize::try_from(next() % 6).expect("length fits");
        let args: Vec<&str> = (0..length)
            .map(|_| TOKENS[usize::try_from(next() % TOKENS.len() as u64).expect("index fits")])
            .collect();
        let output = run_in(&directory, &config, &args);
        assert!(
            matches!(output.status.code(), Some(0 | 2)),
            "argument vector {args:?} exited with {:?}",
            output.status.code()
        );
        assert!(
            !stderr(&output).contains("panicked"),
            "argument vector {args:?} panicked"
        );
    }
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}

#[test]
fn valid_preview_options_still_parse() {
    let (directory, config) = sandbox();
    let preview = run(
        &config,
        &[
            "preview",
            "--pet",
            "puff",
            "--mode",
            "flow",
            "--lang",
            "local",
            "--ascii",
            "--no-color",
        ],
    );
    assert!(preview.status.success(), "{}", stderr(&preview));
    let figure = run(
        &config,
        &["preview", "--figure", "hejkal", "--mode", "vigilance"],
    );
    assert!(figure.status.success(), "{}", stderr(&figure));
    // The signal reason is free text: a leading `--` there is the
    // reason itself, not a missing value.
    let signal = run(
        &config,
        &["signal", "high", "--reason", "--check this first"],
    );
    assert!(signal.status.success(), "{}", stderr(&signal));
    assert!(stdout(&signal).contains("--check this first"));
    fs::remove_dir_all(directory).expect("remove isolated test sandbox");
}
