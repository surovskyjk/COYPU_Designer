//! The program as a user runs it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn example(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    path.to_str().unwrap().to_owned()
}

/// An empty folder of this test alone.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_coypu-designer"))
        .args(arguments)
        .output()
        .unwrap()
}

fn code(output: &Output) -> i32 {
    output.status.code().unwrap()
}

fn error(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_review_writes_both_reports_and_replaces_nothing_unasked() {
    let folder = folder("review");
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let input = example("track-section.input.json");
    let (json, markdown) = (path("result.json"), path("report.md"));
    let arguments = ["review", &input, "--json", &json, "--markdown", &markdown];

    let first = run(&arguments);
    assert_eq!(code(&first), 1, "the example breaks a limit: {}", error(&first));
    for (written, committed) in [
        (&json, "track-section.result.json"),
        (&markdown, "track-section.report.md"),
    ] {
        let same = fs::read(written).unwrap() == fs::read(example(committed)).unwrap();
        assert!(same, "{written} differs from {committed}");
    }

    let second = run(&arguments);
    assert_eq!(code(&second), 2);
    assert!(error(&second).contains("exists; use --overwrite"));
    let mut third = arguments.to_vec();
    third.push("--overwrite");
    assert_eq!(code(&run(&third)), 1);
    assert_eq!(
        fs::read_dir(&folder).unwrap().count(),
        2,
        "no unfinished file is left"
    );
}

#[test]
fn the_input_is_never_replaced() {
    let folder = folder("input");
    let input = folder.join("input.json").to_str().unwrap().to_owned();
    fs::copy(example("track-section.input.json"), &input).unwrap();
    let output = run(&["review", &input, "--json", &input, "--overwrite"]);
    assert_eq!(code(&output), 2);
    assert!(error(&output).contains("is the input"));
    assert_eq!(
        fs::read(&input).unwrap(),
        fs::read(example("track-section.input.json")).unwrap()
    );
}

#[test]
fn two_outputs_never_share_a_file() {
    let folder = folder("shared");
    fs::create_dir(folder.join("sub")).unwrap();
    let input = example("track-section.input.json");
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let mut spellings = vec![path("out.json"), path("sub/../out.json")];
    if cfg!(windows) {
        spellings.push(path("OUT.json"));
    }
    for other in &spellings {
        let json = path("out.json");
        let arguments = [
            "review",
            &input,
            "--json",
            &json,
            "--markdown",
            other,
            "--overwrite",
        ];
        let output = run(&arguments);
        assert_eq!(code(&output), 2, "{other}");
        assert!(error(&output).contains("name the same place"));
        assert!(!folder.join("out.json").exists());
    }
    // The same for a name without a folder.
    let output = Command::new(env!("CARGO_BIN_EXE_coypu-designer"))
        .args(["review", &input, "--json", "out.json", "--markdown", "./out.json"])
        .current_dir(&folder)
        .output()
        .unwrap();
    assert_eq!(code(&output), 2);
    assert!(error(&output).contains("name the same place"));
}

#[test]
fn a_file_that_cannot_be_written_leaves_nothing_behind() {
    let folder = folder("unwritable");
    let input = example("track-section.input.json");
    // The name is free, but with the ending of the unfinished file it is too long for any system.
    let name = folder.join(format!("{}.md", "x".repeat(250)));
    let output = run(&["review", &input, "--markdown", name.to_str().unwrap()]);
    assert_eq!(code(&output), 2);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn a_document_cannot_steer_the_terminal() {
    let folder = folder("terminal");
    let input = folder.join("input.json");
    let text = fs::read_to_string(example("track-section.input.json"))
        .unwrap()
        .replacen("\"track.rail_foot_stress\"", "\"x\\u001b[2J\\nvalid\\u009b\"", 1);
    fs::write(&input, text).unwrap();
    let output = run(&["validate", input.to_str().unwrap()]);
    assert_eq!(code(&output), 2);
    let message = error(&output);
    assert!(message.contains("x [2J valid"), "{message}");
    assert_eq!(message.lines().count(), 1);
    assert!(!message.trim_end().contains(char::is_control));
}

#[test]
fn a_refused_input_writes_nothing() {
    let folder = folder("refused");
    let output_file = folder.join("result.json");
    let mut child = Command::new(env!("CARGO_BIN_EXE_coypu-designer"))
        .args(["review", "-", "--json", output_file.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"{\"format\": \"other\"}")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(code(&output), 2);
    assert!(error(&output).starts_with("error: format: \"other\" given where"));
    assert!(!output_file.exists());
    assert_eq!(code(&run(&["validate", "no-such-file.json"])), 2);
}

#[test]
fn compare_finds_results_that_are_out_of_date() {
    let folder = folder("compare");
    let (input, result) = (
        example("track-section.input.json"),
        example("track-section.result.json"),
    );
    let current = run(&["compare", &input, &result]);
    assert_eq!(code(&current), 0);
    assert!(String::from_utf8_lossy(&current.stdout).ends_with(" current\n"));

    let edited = folder.join("edited.json");
    let text = fs::read_to_string(&input)
        .unwrap()
        .replacen("\"value\": 140,", "\"value\": 141,", 1);
    fs::write(&edited, text).unwrap();
    let changed = run(&["compare", edited.to_str().unwrap(), &result]);
    assert_eq!(code(&changed), 3);
    assert!(String::from_utf8_lossy(&changed.stdout).ends_with(" out of date\n"));
}

#[test]
fn the_other_commands_answer() {
    let valid = run(&["validate", &example("track-section.input.json")]);
    assert_eq!(code(&valid), 0);
    assert!(String::from_utf8_lossy(&valid.stdout).starts_with("valid, 1 elements, fingerprint "));
    for (arguments, expected) in [
        (vec!["methods"], "Zimmermann"),
        (vec!["schema", "input"], "coypu-designer-input"),
        (vec!["schema", "result"], "coypu-designer-result"),
        (vec!["--help"], "qualified person"),
    ] {
        let output = run(&arguments);
        assert_eq!(code(&output), 0);
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(expected),
            "{arguments:?}"
        );
    }
}

#[test]
fn the_version_tells_other_programs_what_can_be_exchanged() {
    let plain = run(&["--version"]);
    assert_eq!(code(&plain), 0);
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(plain.stdout, format!("coypu-designer {version}\n").into_bytes());

    let output = run(&["--version", "--json"]);
    assert_eq!(code(&output), 0);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected = serde_json::json!({
        "name": "coypu-designer",
        "version": version,
        "reads": ["coypu-designer-input/1", "coypu-designer-result/1", "coypu-designer-calculation/1"],
        "writes": ["coypu-designer-result/1"],
    });
    assert_eq!(answer, expected);

    for refused in [&["--json"][..], &[], &["--version", "methods"]] {
        assert_eq!(code(&run(refused)), 2, "{refused:?}");
    }
}

// ------------------------------------------------------------------------------- formulas and known results

/// The sheet of an input document and of a calculation file, in the form that was asked for.
#[test]
fn a_sheet_shows_the_formulas() {
    let folder = folder("sheet");
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let (latex, markdown) = (path("sheet.tex"), path("sheet.md"));
    let file = example("track-section.coypud");
    let output = run(&["sheet", &file, "--latex", &latex, "--markdown", &markdown]);
    assert_eq!(code(&output), 0, "{}", error(&output));
    for (written, committed) in [
        (&latex, "track-section.sheet.tex"),
        (&markdown, "track-section.sheet.md"),
    ] {
        let same = fs::read(written).unwrap() == fs::read(example(committed)).unwrap();
        assert!(same, "{written} differs from {committed}");
    }
    assert_eq!(
        code(&run(&["sheet", &file, "--latex", &latex])),
        2,
        "nothing is replaced unasked"
    );

    let output = run(&["sheet", &example("track-section.input.json"), "--language", "cs"]);
    assert_eq!(code(&output), 0, "{}", error(&output));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("# Výpočetní list") && text.contains("$$"));
}

/// An unfinished calculation is refused with the names of the missing fields.
#[test]
fn an_unfinished_calculation_has_no_sheet() {
    let folder = folder("unfinished");
    let path = folder.join("unfinished.coypud").to_str().unwrap().to_owned();
    let text = fs::read_to_string(example("track-section.coypud")).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
    file["items"][0]["track"]
        .as_object_mut()
        .unwrap()
        .remove("wheels");
    fs::write(&path, file.to_string()).unwrap();
    let output = run(&["sheet", &path]);
    assert_eq!(code(&output), 2);
    assert_eq!(error(&output), "error: items[0].track.wheels: missing\n");
    assert!(output.stdout.is_empty());
}

#[test]
fn the_examples_come_out() {
    for language in ["en", "cs", "de"] {
        let output = run(&["examples", "--language", language]);
        assert_eq!(code(&output), 0);
        assert!(String::from_utf8(output.stdout).unwrap().contains("28"));
    }
}
