//! The calculation sheet as a document that people read, print and check: LaTeX, or Markdown with its formulas in LaTeX.

use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::latex;
use coypu_designer_sheet::math::Math;
use coypu_designer_sheet::steps::{equation, Definition, Origin, Step};

use crate::calculate::{work_out, Outcome};
use crate::calculation::CalculationFile;
use crate::input::{
    check_work, member, Alignment, EntityId, Input, LimitKind, Project, Refusal, Source, Work,
};
use crate::report::{escape, number, percent, with_unit};
use crate::result::{Check, Status};
use crate::sheet::{sheets_at, CalculationSheet};
use crate::NOTICE;

/// The form of the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A LaTeX file that compiles as it is.
    Latex,
    /// Markdown.
    Markdown,
}

/// One part of the design for the document.
#[derive(Clone, Debug)]
struct Part<'a> {
    /// Its path in the document that it comes from.
    path: String,
    name: Option<&'a str>,
    /// Where it lies.
    place: Option<String>,
    work: Work,
}

/// Writes the sheets of an input document.
///
/// # Errors
///
/// Every reason why an element is refused. There is no sheet of a part of the elements.
pub fn of_input(input: &Input, form: Form, language: Language) -> Result<String, Vec<Refusal>> {
    let document = &input.document;
    let project = &document.project;
    let mut about = vec![about_project(project, language)];
    about.push(language.fill("Fingerprint of the input: {}", &[&input.fingerprint]));
    about.extend(
        document
            .sources
            .iter()
            .map(|source| about_source(source, language)),
    );
    let elements = document.elements.iter().enumerate();
    let parts: Vec<Part> = elements
        .map(|(i, element)| Part {
            path: format!("elements[{i}]"),
            name: element.name.as_deref(),
            place: Some(place_of(&element.id, &element.alignment, language)),
            work: element.work.clone(),
        })
        .collect();
    write(project.name.as_deref(), &about, &parts, form, language)
}

/// Writes the sheets of a calculation file. `saved` names the file with the SHA-256 of its bytes, where the calculation
/// was saved and not changed since.
///
/// # Errors
///
/// Every reason why a part is refused or unfinished. There is no sheet of a part of the parts.
pub fn of_calculation(
    file: &CalculationFile,
    saved: Option<&Source>,
    form: Form,
    language: Language,
) -> Result<String, Vec<Refusal>> {
    let mut about = vec![language.fill("Calculation {}", &[&file.id])];
    about.extend(
        saved.map(|source| language.fill("Saved as {}, SHA-256 {}", &[&source.name, &source.sha256])),
    );
    about.extend(
        file.project
            .iter()
            .map(|project| about_project(project, language)),
    );
    about.extend(file.sources.iter().map(|source| about_source(source, language)));
    let mut parts = Vec::with_capacity(file.items.len());
    let mut refusals = Vec::new();
    for (i, item) in file.items.iter().enumerate() {
        let path = format!("items[{i}]");
        let missing = item
            .examine(&path, language)
            .into_iter()
            .flat_map(|(_, found)| found.missing);
        let missing: Vec<Refusal> = missing
            .map(|path| Refusal::new(path, language.text("missing")))
            .collect();
        if !missing.is_empty() {
            refusals.extend(missing);
            continue;
        }
        let work = item.work().and_then(|work| {
            let mut wrong = Vec::new();
            check_work(&work, "", language, &mut wrong);
            if wrong.is_empty() {
                Ok(work)
            } else {
                Err(wrong)
            }
        });
        match work {
            Ok(work) => parts.push(Part {
                path,
                name: item.name.as_deref(),
                place: item
                    .element
                    .as_ref()
                    .map(|element| place_of(&element.id, &element.alignment, language)),
                work,
            }),
            Err(wrong) => refusals.extend(
                wrong
                    .into_iter()
                    .map(|refusal| Refusal::new(member(&path, &refusal.path), refusal.message)),
            ),
        }
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    write(Some(&file.name), &about, &parts, form, language)
}

fn about_project(project: &Project, language: Language) -> String {
    let revision = project.revision.to_string();
    language.fill("Project {}, revision {}", &[project.id.as_str(), &revision])
}

fn about_source(source: &Source, language: Language) -> String {
    language.fill("Made from {}, SHA-256 {}", &[&source.name, &source.sha256])
}

fn place_of(id: &EntityId, alignment: &Alignment, language: Language) -> String {
    let [start, end] = [alignment.station_start_m, alignment.station_end_m]
        .map(|metres| language.number(&metres.to_string()));
    language.fill(
        "Element {} on alignment {}, station {} m to {} m",
        &[id.as_str(), alignment.id.as_str(), &start, &end],
    )
}

fn write(
    title: Option<&str>,
    about: &[String],
    parts: &[Part],
    form: Form,
    language: Language,
) -> Result<String, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let mut calculated = Vec::with_capacity(parts.len());
    for part in parts {
        let outcome = work_out(&part.work, &part.path, language);
        match outcome.and_then(|outcome| Ok((outcome, sheets_at(&part.work, &part.path, language)?))) {
            Ok((outcome, sheets)) => calculated.push((part, outcome, sheets)),
            Err(mut reasons) => refusals.append(&mut reasons),
        }
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    let text = |english: &'static str| language.text(english);
    let mut page = match form {
        Form::Latex => Page::Latex(String::new()),
        Form::Markdown => Page::Markdown(String::new()),
    };
    let title = title.map_or_else(
        || text("Calculation sheet").to_owned(),
        |title| format!("{}: {title}", text("Calculation sheet")),
    );
    page.begin(&title);
    page.strong(text(NOTICE));
    for line in about {
        page.paragraph(line);
    }
    page.paragraph(&language.fill("Calculated with COYPU Designer {}", &[env!("CARGO_PKG_VERSION")]));
    page.paragraph(text(
        "Every formula stands here as the program calculates it: the function and what is shown are made of the same text. \
         Shown values are rounded; the calculation uses all their digits.",
    ));
    for (part, outcome, sheets) in &calculated {
        page.heading(1, part.name.unwrap_or_else(|| text("Without a name")));
        if let Some(place) = &part.place {
            page.paragraph(place);
        }
        checks(&mut page, outcome, language);
        for sheet in sheets {
            calculation(&mut page, sheet, outcome, language);
        }
    }
    page.heading(1, text("Not covered"));
    page.paragraph(text(NOT_COVERED));
    Ok(page.end())
}

/// What no sheet and no report may leave open.
pub(crate) const NOT_COVERED: &str =
    "Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing \
     capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are \
     the right ones.";

fn checks(page: &mut Page, outcome: &Outcome, language: Language) {
    let text = |english: &'static str| Cell::Text(language.text(english).to_owned());
    if outcome.checks.is_empty() {
        page.paragraph(language.text("No limits are given."));
        return;
    }
    let titles = [
        "Result",
        "Value",
        "Limit",
        "Used",
        "Outcome",
        "Source of the limit",
    ];
    let results = outcome
        .calculations
        .iter()
        .flat_map(|calculation| &calculation.results);
    let label = |check: &Check| {
        let item = results.clone().find(|item| item.key == check.result);
        item.map_or_else(|| check.result.clone(), |item| item.label.clone())
    };
    let row = |check: &Check| {
        let value = |digits: &str| language.number(&with_unit(digits, &check.unit));
        let side = match check.kind {
            LimitKind::Max => "≤",
            LimitKind::Min => "≥",
        };
        vec![
            Cell::Text(label(check)),
            Cell::Text(value(&number(check.value))),
            Cell::Text(format!("{side} {}", value(&check.limit.to_string()))),
            Cell::Text(language.number(&percent(check.utilisation))),
            if check.status == Status::Passed {
                text("kept")
            } else {
                text("NOT KEPT")
            },
            check.source.clone().map_or_else(|| text("not given"), Cell::Text),
        ]
    };
    page.table(
        &titles.map(text),
        &outcome.checks.iter().map(row).collect::<Vec<_>>(),
    );
    for check in &outcome.checks {
        for words in [&check.warning, &check.note].into_iter().flatten() {
            page.paragraph(&format!("{}: {words}", label(check)));
        }
    }
}

/// The heading of a calculation.
#[must_use]
pub fn title_of(kind: &str) -> &'static str {
    match kind {
        "substructure" => "Substructure layers",
        "track" => "Rail, sleeper and ballast",
        "welded_rail" => "Continuous welded rail",
        _ => "",
    }
}

fn calculation(page: &mut Page, sheet: &CalculationSheet, outcome: &Outcome, language: Language) {
    let text = |english: &'static str| language.text(english);
    let cell = |english: &'static str| Cell::Text(text(english).to_owned());
    page.heading(2, text(title_of(sheet.kind)));

    page.heading(3, text("Results"));
    let done = outcome.calculations.iter().find(|done| done.kind == sheet.kind);
    let rows: Vec<Vec<Cell>> = done
        .iter()
        .flat_map(|done| &done.results)
        .filter_map(|item| {
            let found = sheet.results.iter().find(|found| found.key == item.key)?;
            let step = sheet.steps.get(found.step)?;
            Some(vec![
                Cell::Text(item.label.clone()),
                Cell::Math(step.symbol.clone()),
                Cell::Math(step.value.clone()),
            ])
        })
        .collect();
    page.table(&["Result", "Symbol", "Value"].map(cell), &rows);

    page.heading(3, text("Given values"));
    let given = sheet.steps.iter().filter(|step| step.origin.is_same().is_none());
    let given = given.filter(|step| !matches!(step.origin, Origin::Numeric { .. }));
    let rows: Vec<Vec<Cell>> = given
        .map(|step| {
            vec![
                Cell::Math(step.symbol.clone()),
                Cell::Text(with_place(step)),
                Cell::Math(step.value.clone()),
            ]
        })
        .collect();
    page.table(&["Symbol", "Meaning", "Value"].map(cell), &rows);

    page.heading(3, text("Steps"));
    let steps = sheet.steps.iter();
    let steps = steps.filter(|step| !matches!(step.origin, Origin::Input { .. } | Origin::Fixed));
    for (i, step) in steps.enumerate() {
        page.paragraph(&format!("{}. {}", i + 1, with_place(step)));
        page.equation(&equation(step));
        match &step.origin {
            Origin::Numeric { how } => page.paragraph(how),
            Origin::Formula { helpers, .. } => page.definitions(helpers),
            Origin::Sum {
                terms,
                helpers,
                table,
                ..
            } => {
                page.definitions(terms);
                page.definitions(helpers);
                let titles: Vec<Cell> = table.columns.iter().cloned().map(Cell::Math).collect();
                let row = |row: &Vec<Math>| row.iter().cloned().map(Cell::Math).collect();
                page.table(&titles, &table.rows.iter().map(row).collect::<Vec<_>>());
                if let Some(rest) = &table.rest {
                    let sum = coypu_designer_sheet::text::write(&rest.sum);
                    let count = rest.count.to_string();
                    page.paragraph(&language.fill(
                        "{} smaller terms are not shown; their sum is {}.",
                        &[&count, &sum],
                    ));
                }
            }
            _ => {}
        }
        if step.origin.is_same() == Some(false) {
            page.strong(text(
                "The shown formula does not give this number. Please report this as a fault and do not use the result.",
            ));
        }
    }
    if sheet.same {
        page.paragraph(text(
            "Each formula was worked out once more from the text that is shown here. All numbers came out the same to the \
             last bit.",
        ));
    }
    let notes = outcome.calculations.iter().filter(|done| done.kind == sheet.kind);
    for note in notes.flat_map(|done| &done.notes) {
        page.paragraph(note);
    }

    page.heading(3, text("Methods"));
    for method in &sheet.methods {
        page.strong(&method.title);
        for (what, words) in [
            ("", method.remark.as_str()),
            ("Source:", method.source),
            ("Valid for:", method.validity.as_str()),
        ] {
            if !words.is_empty() {
                page.paragraph(format!("{} {words}", text(what)).trim());
            }
        }
    }
}

fn with_place(step: &Step) -> String {
    match &step.place {
        Some(place) => format!("{} – {place}", step.meaning),
        None => step.meaning.clone(),
    }
}

enum Cell {
    Text(String),
    Math(Math),
}

/// The document while it is written.
enum Page {
    Latex(String),
    Markdown(String),
}

const LATEX_HEAD: &str = r"% Compiles with pdflatex, xelatex and lualatex.
\documentclass[11pt,a4paper]{article}
\usepackage{iftex}
\ifpdftex
  \usepackage[utf8]{inputenc}
  \usepackage[T1]{fontenc}
\fi
\usepackage{lmodern}
\usepackage{amsmath}
\usepackage{graphicx}
\usepackage[margin=22mm]{geometry}
\setlength{\parindent}{0pt}
\setlength{\parskip}{6pt}
\setcounter{secnumdepth}{0}
\renewcommand{\arraystretch}{1.25}
\allowdisplaybreaks
% Long formulas in a text take a line of their own instead of running into the margin.
\AtBeginDocument{\raggedright}
% A table that is wider than the page becomes as wide as the page.
\newcommand{\fitted}[1]{\resizebox{\ifdim\width>\linewidth\linewidth\else\width\fi}{!}{#1}}
\begin{document}
";

impl Page {
    fn begin(&mut self, title: &str) {
        match self {
            Self::Latex(out) => {
                out.push_str(LATEX_HEAD);
                *out += &format!("\\section*{{\\LARGE {}}}\n", latex::text(title));
            }
            Self::Markdown(out) => *out += &format!("# {}\n", escape(title)),
        }
    }

    fn end(self) -> String {
        match self {
            Self::Latex(out) => out + "\\end{document}\n",
            Self::Markdown(out) => out,
        }
    }

    fn heading(&mut self, level: usize, text: &str) {
        match self {
            Self::Latex(out) => {
                let command = ["section", "subsection", "subsubsection"]
                    .get(level - 1)
                    .unwrap_or(&"paragraph");
                *out += &format!("\n\\{command}{{{}}}\n", latex::text(text));
            }
            Self::Markdown(out) => *out += &format!("\n{} {}\n", "#".repeat(level + 1), escape(text)),
        }
    }

    fn paragraph(&mut self, text: &str) {
        match self {
            Self::Latex(out) => *out += &format!("\n{}\n", latex::text(text)),
            Self::Markdown(out) => {
                // "1. " would begin a list, and the formula below would end it.
                let text = escape(text);
                let number = text
                    .find(". ")
                    .filter(|&at| text[..at].bytes().all(|b| b.is_ascii_digit()));
                let text = number.map_or(text.clone(), |at| format!("{}\\{}", &text[..at], &text[at..]));
                *out += &format!("\n{text}\n");
            }
        }
    }

    fn strong(&mut self, text: &str) {
        match self {
            Self::Latex(out) => *out += &format!("\n\\textbf{{{}}}\n", latex::text(text)),
            Self::Markdown(out) => *out += &format!("\n**{}**\n", escape(text)),
        }
    }

    fn equation(&mut self, parts: &[Math]) {
        let lines = latex::aligned(parts);
        match self {
            Self::Latex(out) => *out += &format!("\\begin{{align*}}\n{lines}\n\\end{{align*}}\n"),
            Self::Markdown(out) => {
                *out += &format!("\n$$\n\\begin{{aligned}}\n{lines}\n\\end{{aligned}}\n$$\n");
            }
        }
    }

    fn definitions(&mut self, definitions: &[Definition]) {
        if definitions.is_empty() {
            return;
        }
        let set = |definition: &Definition| match &definition.formula {
            Some(formula) => Math::equal(definition.symbol.clone(), formula.clone()),
            None => definition.symbol.clone(),
        };
        match self {
            Self::Latex(out) => {
                out.push_str("\\begin{itemize}\n\\setlength{\\itemsep}{2pt}\n");
                for definition in definitions {
                    // The meaning comes first: a long formula may then take a line of its own.
                    *out += &format!(
                        "\\item {}: \\fitted{{$\\displaystyle {}$}}\n",
                        latex::text(&definition.meaning),
                        latex::write(&set(definition))
                    );
                }
                out.push_str("\\end{itemize}\n");
            }
            Self::Markdown(out) => {
                out.push('\n');
                for definition in definitions {
                    *out += &format!(
                        "- {}: ${}$\n",
                        escape(&definition.meaning),
                        latex::write(&set(definition))
                    );
                }
            }
        }
    }

    fn table(&mut self, titles: &[Cell], rows: &[Vec<Cell>]) {
        let latex_cell = |cell: &Cell| match cell {
            Cell::Text(text) => latex::text(text),
            Cell::Math(math) => format!("${}$", latex::write(math)),
        };
        let markdown_cell = |cell: &Cell| match cell {
            Cell::Text(text) => escape(text),
            Cell::Math(math) => format!("${}$", latex::write(math)),
        };
        match self {
            Self::Latex(out) => {
                let columns = "l".repeat(titles.len());
                *out += &format!("\n\\fitted{{\\begin{{tabular}}{{{columns}}}\n\\hline\n");
                let line = |cells: &[Cell]| cells.iter().map(latex_cell).collect::<Vec<_>>().join(" & ");
                *out += &format!("{} \\\\\n\\hline\n", line(titles));
                for row in rows {
                    *out += &format!("{} \\\\\n", line(row));
                }
                out.push_str("\\hline\n\\end{tabular}}\n");
            }
            Self::Markdown(out) => {
                let line = |cells: &[Cell]| cells.iter().map(markdown_cell).collect::<Vec<_>>().join(" | ");
                *out += &format!("\n| {} |\n|{}\n", line(titles), "---|".repeat(titles.len()));
                for row in rows {
                    *out += &format!("| {} |\n", line(row));
                }
            }
        }
    }
}
