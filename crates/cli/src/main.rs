//! `coypu-designer`: reads an input document, calculates it, and writes the design review.
//!
//! Exit codes: 0 done and no limit broken, 1 a limit is not kept or an example does not come out, 2 the input or the command is refused, 3 a result
//! is out of date. In every later command 0 and 2 keep their meaning.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use coypu_designer_exchange::document::{of_calculation, of_input, Form};
use coypu_designer_exchange::{
    compare, evaluate, file_sha256, format_of, read_calculation, read_input, read_result, report, schema,
    work_out_examples, ElementState, Group, Refusal, Source, State, Status, CALCULATION_FORMAT,
    FORMAT_VERSION, INPUT_FORMAT, RESULT_FORMAT,
};
use coypu_designer_files as files;
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::value::{self, Digits};
use coypu_designer_sheet::{methods, text};

const NOT_KEPT: u8 = 1;
const REFUSED: u8 = 2;
const OUT_OF_DATE: u8 = 3;

/// Dimensioning and design review of railway track and substructure.
///
/// The results must be checked by a qualified person.
#[derive(Parser)]
#[command(
    name = "coypu-designer",
    version,
    disable_version_flag = true,
    arg_required_else_help = true
)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
struct Arguments {
    /// Print the version
    #[arg(short = 'V', long, required = true)]
    version: bool,
    /// With --version: as JSON, with the documents this program reads and writes
    #[arg(long, requires = "version")]
    json: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Calculate an input document and compare the results with its limits
    Review {
        /// The input document, or - for standard input
        input: PathBuf,
        /// Write the results as JSON to this file, or - for standard output
        #[arg(long, value_name = "FILE")]
        json: Option<PathBuf>,
        /// Write the report as Markdown to this file, or - for standard output (the default without --json)
        #[arg(long, value_name = "FILE")]
        markdown: Option<PathBuf>,
        /// Replace files that exist
        #[arg(long)]
        overwrite: bool,
    },
    /// Write every formula with its values, step by step, for an input document or a calculation file (.coypud)
    Sheet {
        /// The input document or the calculation file, or - for standard input
        input: PathBuf,
        /// Write the sheet as LaTeX to this file, or - for standard output
        #[arg(long, value_name = "FILE")]
        latex: Option<PathBuf>,
        /// Write the sheet as Markdown with LaTeX formulas to this file, or - for standard output (the default without
        /// --latex)
        #[arg(long, value_name = "FILE")]
        markdown: Option<PathBuf>,
        /// The language of the sheet
        #[arg(long, value_enum, default_value_t = LanguageName::En)]
        language: LanguageName,
        /// Replace files that exist
        #[arg(long)]
        overwrite: bool,
    },
    /// Calculate the examples with known results and compare
    Examples {
        /// The language of the names
        #[arg(long, value_enum, default_value_t = LanguageName::En)]
        language: LanguageName,
    },
    /// Check an input document and print its fingerprint
    Validate {
        /// The input document, or - for standard input
        input: PathBuf,
    },
    /// Tell which results no longer belong to the input
    Compare {
        /// The input document
        input: PathBuf,
        /// The result document
        result: PathBuf,
    },
    /// Print a JSON Schema of the exchange format
    Schema {
        /// Which document
        document: Document,
    },
    /// List the methods with their formulas, sources and validity ranges
    Methods,
}

#[derive(Clone, Copy, ValueEnum)]
enum Document {
    Input,
    Result,
    Calculation,
}

#[derive(Clone, Copy, ValueEnum)]
enum LanguageName {
    /// English
    En,
    /// Czech
    Cs,
    /// German
    De,
}

impl From<LanguageName> for Language {
    fn from(name: LanguageName) -> Self {
        match name {
            LanguageName::En => Self::English,
            LanguageName::Cs => Self::Czech,
            LanguageName::De => Self::German,
        }
    }
}

/// Why the program stops: a message for each reason.
struct Stop(Vec<String>);

impl From<Vec<Refusal>> for Stop {
    fn from(refusals: Vec<Refusal>) -> Self {
        Self(refusals.iter().map(ToString::to_string).collect())
    }
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let done = match arguments.command {
        Some(command) => run(command),
        None => version(arguments.json).map(|()| 0),
    };
    match done {
        Ok(code) => ExitCode::from(code),
        Err(Stop(messages)) => {
            // Nothing can be done when standard error is closed as well.
            let mut out = io::stderr().lock();
            for message in messages {
                // A message can repeat words of a document from someone else.
                let _ = writeln!(out, "error: {}", report::one_line(&message));
            }
            ExitCode::from(REFUSED)
        }
    }
}

/// Another program asks this to learn whether it can work with the installed version.
fn version(json: bool) -> Result<(), Stop> {
    let (name, version) = (env!("CARGO_BIN_NAME"), env!("CARGO_PKG_VERSION"));
    if !json {
        return print(&format!("{name} {version}\n"));
    }
    let input = format!("{INPUT_FORMAT}/{FORMAT_VERSION}");
    let result = format!("{RESULT_FORMAT}/{FORMAT_VERSION}");
    let calculation = format!("{CALCULATION_FORMAT}/{FORMAT_VERSION}");
    let answer = serde_json::json!({
        "name": name,
        "version": version,
        "reads": [input, result, calculation],
        "writes": [result],
    });
    print(&format!("{answer}\n"))
}

fn run(command: Command) -> Result<u8, Stop> {
    match command {
        Command::Review {
            input,
            json,
            markdown,
            overwrite,
        } => review(&input, json.as_deref(), markdown.as_deref(), overwrite),
        Command::Sheet {
            input,
            latex,
            markdown,
            language,
            overwrite,
        } => sheet(
            &input,
            latex.as_deref(),
            markdown.as_deref(),
            language.into(),
            overwrite,
        ),
        Command::Examples { language } => examples(language.into()),
        Command::Validate { input } => {
            let input = read_input(&read(&input)?)?;
            // The validity ranges are part of the calculation, so a valid document is one that can be calculated.
            evaluate(&input)?;
            print(&format!(
                "valid, {} elements, fingerprint {}\n",
                input.document.elements.len(),
                input.fingerprint
            ))?;
            Ok(0)
        }
        Command::Compare { input, result } => compare_documents(&input, &result),
        Command::Schema { document } => {
            print(match document {
                Document::Input => schema::INPUT,
                Document::Result => schema::RESULT,
                Document::Calculation => schema::CALCULATION,
            })?;
            Ok(0)
        }
        Command::Methods => {
            for method in coypu_designer_core::method::all() {
                print(&format!(
                    "{} ({})\n  Formula: {}\n  Source: {}\n  Valid for: {}\n\n",
                    method.title,
                    method.id,
                    methods::on_one_line(method),
                    method.source,
                    method.validity
                ))?;
            }
            print("Accepted input\n")?;
            for (name, range) in coypu_designer_core::method::ranges() {
                print(&format!(
                    "  {name}: {} to {} {} ({})\n",
                    range.min, range.max, range.unit, range.reason
                ))?;
            }
            Ok(0)
        }
    }
}

fn review(input: &Path, json: Option<&Path>, markdown: Option<&Path>, overwrite: bool) -> Result<u8, Stop> {
    check_outputs(input, "--json and --markdown", [json, markdown], overwrite)?;
    let result = evaluate(&read_input(&read(input)?)?)?;
    if let Some(path) = json {
        let mut text = serde_json::to_string_pretty(&result)
            .map_err(|error| Stop(vec![format!("the results cannot be written: {error}")]))?;
        text.push('\n');
        write(path, &text, overwrite)?;
    }
    let standard = Path::new("-");
    if let Some(path) = markdown.or(json.is_none().then_some(standard)) {
        write(path, &report::markdown(&result), overwrite)?;
    }
    Ok(if result.summary.status == Status::NotPassed {
        NOT_KEPT
    } else {
        0
    })
}

fn sheet(
    input: &Path,
    latex: Option<&Path>,
    markdown: Option<&Path>,
    language: Language,
    overwrite: bool,
) -> Result<u8, Stop> {
    check_outputs(input, "--latex and --markdown", [latex, markdown], overwrite)?;
    let text = read(input)?;
    let write_sheet = |form| {
        if format_of(&text).as_deref() != Some(CALCULATION_FORMAT) {
            return of_input(&read_input(&text)?, form, language);
        }
        let name = input.file_name().filter(|_| !is_standard(input));
        let saved = name.map(|name| Source {
            name: name.to_string_lossy().into_owned(),
            sha256: file_sha256(text.as_bytes()),
        });
        of_calculation(
            &read_calculation(&text, language)?,
            saved.as_ref(),
            form,
            language,
        )
    };
    if let Some(path) = latex {
        write(path, &write_sheet(Form::Latex)?, overwrite)?;
    }
    if let Some(path) = markdown.or(latex.is_none().then_some(Path::new("-"))) {
        write(path, &write_sheet(Form::Markdown)?, overwrite)?;
    }
    Ok(0)
}

fn examples(language: Language) -> Result<u8, Stop> {
    let examples = work_out_examples(language)?;
    let mut out = String::new();
    for example in &examples {
        let origin = match (example.group, &example.source) {
            (Group::Published, Some(source)) => source.as_str(),
            _ => language.text("chosen here, to work out by head"),
        };
        out += &format!("{} ({origin})\n", example.title);
        for found in &example.comparisons {
            let number =
                |value: f64, digits| text::write(&value::number(value, digits).in_language(language));
            let with_unit = |digits: String| match found.unit.as_str() {
                "1" => digits,
                unit => format!("{digits} {unit}"),
            };
            let mark = language.text(if found.passed { "agrees" } else { "DOES NOT AGREE" });
            let calculated = found
                .calculated
                .map(|value| with_unit(number(value, Digits::Rounded)));
            out += &format!(
                "  {mark}: {}: {}; {} ± {} %\n",
                found.label,
                calculated.as_deref().unwrap_or("-"),
                with_unit(number(found.expected, Digits::AsGiven)),
                number(found.tolerance * 100.0, Digits::AsGiven),
            );
        }
    }
    let passed = examples.iter().filter(|example| example.passed).count();
    let (some, all) = (passed.to_string(), examples.len().to_string());
    out += &language.fill("{} of {} examples give their known results.", &[&some, &all]);
    print(&(out + "\n"))?;
    Ok(if passed == examples.len() { 0 } else { NOT_KEPT })
}

fn compare_documents(input: &Path, result: &Path) -> Result<u8, Stop> {
    let input = read_input(&read(input)?)?;
    let result = read_result(&read(result)?)?;
    if input.document.project.id != result.project.id {
        return Err(Stop(vec![
            "the input and the result belong to different projects".to_owned(),
        ]));
    }
    let states = compare(&input, &result);
    for ElementState { id, alignment, state } in &states {
        let state = match state {
            State::Current => "current",
            State::OutOfDate => "out of date",
            State::NoResult => "no result",
            State::NotInInput => "not in the input",
        };
        let (start, end) = (alignment.station_start_m, alignment.station_end_m);
        print(&format!(
            "{} {} {start} {end} {state}\n",
            id.as_str(),
            alignment.id.as_str()
        ))?;
    }
    let current = states.iter().all(|element| element.state == State::Current);
    Ok(if current { 0 } else { OUT_OF_DATE })
}

fn is_standard(path: &Path) -> bool {
    path == Path::new("-")
}

fn read(path: &Path) -> Result<String, Stop> {
    let (name, text) = if is_standard(path) {
        ("standard input".to_owned(), files::read_text(io::stdin().lock()))
    } else {
        (path.display().to_string(), files::read(path))
    };
    text.map_err(|error| Stop(vec![format!("{name}: {error}")]))
}

fn print(text: &str) -> Result<(), Stop> {
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| Stop(vec![format!("standard output: {error}")]))
}

fn write(path: &Path, text: &str, overwrite: bool) -> Result<(), Stop> {
    if is_standard(path) {
        return print(text);
    }
    files::write(path, text, overwrite).map_err(|error| Stop(vec![format!("{}: {error}", path.display())]))
}

/// Refuses outputs that would replace each other, the input or, without `overwrite`, any file. `names` are the options.
fn check_outputs(
    input: &Path,
    names: &str,
    outputs: [Option<&Path>; 2],
    overwrite: bool,
) -> Result<(), Stop> {
    if let [Some(a), Some(b)] = outputs {
        let is_one = if is_standard(a) || is_standard(b) {
            a == b
        } else {
            files::is_same_target(a, b)
        };
        if is_one {
            return Err(Stop(vec![format!("{names} name the same place")]));
        }
    }
    for output in outputs
        .into_iter()
        .flatten()
        .filter(|output| !is_standard(output))
    {
        if !overwrite && output.exists() {
            return Err(Stop(vec![format!(
                "{} exists; use --overwrite to replace it",
                output.display()
            )]));
        }
        if !is_standard(input) && files::is_same_file(input, output) {
            return Err(Stop(vec![format!(
                "{} is the input and is not replaced",
                output.display()
            )]));
        }
    }
    Ok(())
}
