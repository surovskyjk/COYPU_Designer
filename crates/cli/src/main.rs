//! `coypu-designer`: reads an input document, calculates it, and writes the design review.
//!
//! Exit codes: 0 done and no limit broken, 1 a limit is not kept, 2 the input or the command is refused, 3 a result
//! is out of date. In every later command 0 and 2 keep their meaning.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use coypu_designer_exchange::{
    compare, evaluate, read_input, read_result, report, schema, ElementState, Refusal, State, Status,
    FORMAT_VERSION, INPUT_FORMAT, RESULT_FORMAT,
};

/// Larger files are refused before they are read into memory.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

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
    let answer = serde_json::json!({
        "name": name,
        "version": version,
        "reads": [input, result],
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
            })?;
            Ok(0)
        }
        Command::Methods => {
            for method in coypu_designer_core::method::all() {
                print(&format!(
                    "{} ({})\n  Formula: {}\n  Source: {}\n  Valid for: {}\n\n",
                    method.title, method.id, method.formula, method.source, method.validity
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
    if let (Some(json), Some(markdown)) = (json, markdown) {
        if same_target(json, markdown) {
            return Err(Stop(vec!["--json and --markdown name the same place".to_owned()]));
        }
    }
    for output in [json, markdown].into_iter().flatten() {
        if !is_standard(output) && !overwrite && output.exists() {
            return Err(Stop(vec![format!(
                "{} exists; use --overwrite to replace it",
                output.display()
            )]));
        }
        if !is_standard(input) && !is_standard(output) && same_file(input, output) {
            return Err(Stop(vec![format!(
                "{} is the input and is not replaced",
                output.display()
            )]));
        }
    }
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

fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Whether two outputs would land in one file, also when it does not exist yet or is spelled in two ways.
fn same_target(a: &Path, b: &Path) -> bool {
    if a == b || same_file(a, b) {
        return true;
    }
    let place = |path: &Path| {
        let folder = match path.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        let name = path.file_name()?.to_string_lossy().into_owned();
        // These systems take names that differ only in capitals for one file.
        let name = if cfg!(any(windows, target_os = "macos")) {
            name.to_lowercase()
        } else {
            name
        };
        Some((folder.canonicalize().ok()?, name))
    };
    !is_standard(a) && !is_standard(b) && place(a).is_some_and(|a| Some(a) == place(b))
}

fn read(path: &Path) -> Result<String, Stop> {
    let name = if is_standard(path) {
        "standard input".to_owned()
    } else {
        path.display().to_string()
    };
    let stop = |reason: String| Stop(vec![format!("{name}: {reason}")]);
    let mut bytes = Vec::new();
    let read = if is_standard(path) {
        io::stdin().lock().take(MAX_BYTES + 1).read_to_end(&mut bytes)
    } else {
        File::open(path).and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
    };
    read.map_err(|error| stop(error.to_string()))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(stop(format!("larger than {} MiB", MAX_BYTES / 1024 / 1024)));
    }
    String::from_utf8(bytes).map_err(|_| stop("not UTF-8 text".to_owned()))
}

fn print(text: &str) -> Result<(), Stop> {
    let mut out = io::stdout().lock();
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| Stop(vec![format!("standard output: {error}")]))
}

/// Never leaves a cut-off file under the target's name: a file beside it gets the text and takes the name at the end.
/// A program that is killed in between can leave an empty file.
fn write(path: &Path, text: &str, overwrite: bool) -> Result<(), Stop> {
    if is_standard(path) {
        return print(text);
    }
    let stop = |error: io::Error| Stop(vec![format!("{}: {error}", path.display())]);
    let create = |path: &Path| OpenOptions::new().write(true).create_new(true).open(path);
    if !overwrite {
        // Takes the name, and fails when a file has appeared since the first look. From here on the empty file is ours.
        create(path).map_err(stop)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{}.part", std::process::id()));
    let part = path.with_file_name(name);
    let written = create(&part).and_then(|mut file| {
        let done = file.write_all(text.as_bytes()).and_then(|()| file.sync_all());
        // Windows renames no open file.
        drop(file);
        let done = done.and_then(|()| fs::rename(&part, path));
        if done.is_err() {
            // What is left of the unfinished file is of no use; the first error is the one to report.
            let _ = fs::remove_file(&part);
        }
        done
    });
    written.map_err(|error| {
        if !overwrite {
            let _ = fs::remove_file(path);
        }
        stop(error)
    })
}
