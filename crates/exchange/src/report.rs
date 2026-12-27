//! The report in Markdown. It is written from the result document alone, so it says exactly what the JSON says.

use core::fmt::Write;

use crate::document::NOT_COVERED;
use crate::input::LimitKind;
use crate::result::{Calculation, Check, ElementResult, MethodUsed, ResultDocument, Status};

/// Writes the report.
#[must_use]
pub fn markdown(result: &ResultDocument) -> String {
    let mut out = String::new();
    // Writing to a string cannot fail.
    let _ = write_report(result, &mut out);
    out
}

fn write_report(result: &ResultDocument, out: &mut String) -> core::fmt::Result {
    let summary = &result.summary;
    let name = result.project.name.as_deref().unwrap_or("project without a name");
    writeln!(out, "# Design review: {}\n", escape(name))?;
    writeln!(out, "> **{}**\n", escape(&result.notice))?;
    writeln!(
        out,
        "**{}** Limits kept: {} of {}. Elements: {}.\n",
        verdict(summary.status),
        summary.passed,
        summary.checks,
        summary.elements
    )?;
    writeln!(out, "| | |\n|---|---|")?;
    writeln!(
        out,
        "| Project | `{}`, revision {} |",
        result.project.id.as_str(),
        result.project.revision
    )?;
    let application = &result.application;
    writeln!(
        out,
        "| Calculated with | {} {} |",
        escape(&application.name),
        escape(&application.version)
    )?;
    writeln!(
        out,
        "| Fingerprint of the input | `{}` |",
        escape(&result.input_fingerprint)
    )?;

    for source in &result.sources {
        writeln!(
            out,
            "| Made from | {}, SHA-256 `{}` |",
            escape(&source.name),
            escape(&source.sha256)
        )?;
    }

    if let Some(calculation) = &result.calculation {
        write!(
            out,
            "| Calculation | {}, id `{}`",
            escape(&calculation.name),
            escape(&calculation.id)
        )?;
        if let Some(name) = &calculation.file_name {
            write!(out, ", file {}", escape(name))?;
        }
        if let Some(sha256) = &calculation.file_sha256 {
            write!(out, ", SHA-256 `{}`", escape(sha256))?;
        }
        writeln!(out, " |")?;
    }

    for element in &result.elements {
        write_element(element, out)?;
    }
    write_methods(result, out)?;
    writeln!(out, "\n## Not covered\n")?;
    writeln!(out, "{NOT_COVERED}")
}

fn write_element(element: &ElementResult, out: &mut String) -> core::fmt::Result {
    let name = element.name.as_deref().unwrap_or("Element without a name");
    let alignment = &element.alignment;
    writeln!(out, "\n## {}\n", escape(name))?;
    writeln!(
        out,
        "Element `{}` on alignment `{}`, station {} m to {} m. **{}**\n",
        element.id.as_str(),
        alignment.id.as_str(),
        alignment.station_start_m,
        alignment.station_end_m,
        verdict(element.status)
    )?;
    if element.checks.is_empty() {
        writeln!(out, "No limits are given for this element.")?;
    } else {
        writeln!(
            out,
            "| Result | Value | Limit | Used | Outcome | Source of the limit |"
        )?;
        writeln!(out, "|---|---:|---:|---:|---|---|")?;
        for check in &element.checks {
            write_check(check, element, out)?;
        }
        for check in &element.checks {
            for (what, text) in [("Warning", &check.warning), ("Note", &check.note)] {
                if let Some(text) = text {
                    writeln!(
                        out,
                        "\n{what} on {}: {}",
                        label(&check.result, element),
                        escape(text)
                    )?;
                }
            }
        }
    }
    for calculation in &element.calculations {
        write_calculation(calculation, &element.without_limit, out)?;
    }
    Ok(())
}

fn write_check(check: &Check, element: &ElementResult, out: &mut String) -> core::fmt::Result {
    let side = match check.kind {
        LimitKind::Max => "≤",
        LimitKind::Min => "≥",
    };
    let outcome = if check.status == Status::Passed {
        "passed"
    } else {
        "**NOT PASSED**"
    };
    writeln!(
        out,
        "| {} | {} | {side} {} | {} | {outcome} | {} |",
        label(&check.result, element),
        with_unit(&number(check.value), &check.unit),
        with_unit(&check.limit.to_string(), &check.unit),
        percent(check.utilisation),
        escape(check.source.as_deref().unwrap_or("not given"))
    )
}

fn write_calculation(
    calculation: &Calculation,
    without_limit: &[String],
    out: &mut String,
) -> core::fmt::Result {
    let title = match calculation.kind.as_str() {
        "substructure" => "Substructure layers",
        "track" => "Rail, sleeper and ballast",
        "welded_rail" => "Continuous welded rail",
        other => other,
    };
    writeln!(out, "\n### {}\n", escape(title))?;
    let methods: Vec<String> = calculation
        .methods
        .iter()
        .map(|method| escape(&method.title))
        .collect();
    writeln!(out, "Methods: {}.\n", methods.join("; "))?;
    writeln!(
        out,
        "| Result | Value | Place along the rail | Limit |\n|---|---:|---:|---|"
    )?;
    for item in &calculation.results {
        let place = item
            .position
            .as_ref()
            .map_or(String::new(), |at| place(at.along_rail_m));
        let limit = if without_limit.contains(&item.key) {
            "none given"
        } else {
            "see above"
        };
        let value = with_unit(&number(item.value.value), &item.value.unit);
        writeln!(out, "| {} | {value} | {place} | {limit} |", escape(&item.label))?;
    }
    for note in &calculation.notes {
        writeln!(out, "\n{}", escape(note))?;
    }
    Ok(())
}

fn write_methods(result: &ResultDocument, out: &mut String) -> core::fmt::Result {
    let mut methods: Vec<&MethodUsed> = Vec::new();
    for method in result
        .elements
        .iter()
        .flat_map(|e| &e.calculations)
        .flat_map(|c| &c.methods)
    {
        if !methods.contains(&method) {
            methods.push(method);
        }
    }
    writeln!(out, "\n## Methods")?;
    for method in methods {
        writeln!(out, "\n**{}**\n", escape(&method.title))?;
        writeln!(out, "- Formula: {}", escape(&method.formula))?;
        writeln!(out, "- Source: {}", escape(&method.source))?;
        writeln!(out, "- Valid for: {}", escape(&method.validity))?;
    }
    Ok(())
}

fn label(key: &str, element: &ElementResult) -> String {
    let items = element
        .calculations
        .iter()
        .flat_map(|calculation| &calculation.results);
    escape(
        items
            .into_iter()
            .find(|item| item.key == key)
            .map_or(key, |item| item.label.as_str()),
    )
}

fn verdict(status: Status) -> &'static str {
    match status {
        Status::Passed => "All given limits are kept.",
        Status::NotPassed => "NOT PASSED: at least one limit is not kept.",
        Status::PartlyChecked => "The given limits are kept, but some elements have none.",
        Status::NotChecked => "Not checked: no limits are given.",
    }
}

/// Four significant digits. The full number is in the JSON.
pub(crate) fn number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    // The exponent after rounding to four digits; the standard library prints it the same way on every system.
    let exponent: i32 = format!("{value:.3e}")
        .rsplit('e')
        .next()
        .and_then(|e| e.parse().ok())
        .unwrap_or(0);
    let decimals = usize::try_from((3 - exponent).clamp(0, 9)).unwrap_or(0);
    format!("{value:.decimals$}")
}

/// A place in centimetres. A few millimetres before the origin are not "-0.00 m".
pub(crate) fn place(metres: f64) -> String {
    let text = format!("{metres:.2} m");
    match text.strip_prefix('-') {
        Some(zero @ "0.00 m") => zero.to_owned(),
        _ => text,
    }
}

/// A number and its unit, without a space at the end where there is no unit.
pub(crate) fn with_unit(number: &str, unit: &str) -> String {
    join(number, &escape(&unit_text(unit)))
}

/// The same as plain text, for the screen.
pub(crate) fn with_plain_unit(number: &str, unit: &str) -> String {
    join(number, &unit_text(unit))
}

fn join(number: &str, unit: &str) -> String {
    match unit {
        "" => number.to_owned(),
        unit => format!("{number} {unit}"),
    }
}

/// A unit as people write it; nothing for a pure number.
fn unit_text(unit: &str) -> String {
    match unit {
        "1" => String::new(),
        "degC" => "°C".to_owned(),
        other => other.replace('.', "·").replace('2', "²"),
    }
}

/// Rounded up, so that a limit that is just exceeded never reads as 100.0 %.
pub(crate) fn percent(utilisation: Option<f64>) -> String {
    utilisation.map_or("–".to_owned(), |share| {
        // A share such as 0.8 is 800.0000000000001 thousandths in f64; that is not a reason to round up.
        let thousandths = share * 1000.0;
        let nearest = thousandths.round();
        let close = (thousandths - nearest).abs() < 1e-9 * nearest && !(share > 1.0 && nearest <= 1000.0);
        format!("{:.1} %", if close { nearest } else { thousandths.ceil() } / 10.0)
    })
}

/// Text that may hold words of the user, on one line: control characters, separators and the marks that turn the
/// direction of the text become spaces. A message is safe for a terminal after this.
#[must_use]
pub fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{2028}' | '\u{2029}' | '\u{200e}' | '\u{200f}' | '\u{061c}' => ' ',
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

/// Text of the user as plain text: one line, nothing that Markdown or HTML could take for markup, and no web
/// address that GitHub would turn into a link. E-mail addresses still become links there: nothing but an invisible
/// character in the text would stop it.
pub(crate) fn escape(text: &str) -> String {
    let text = one_line(text);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        let markup = matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '#' | '~' | '&'
        );
        // Many viewers turn a bare `https://` or `www.` into a link.
        let address = match c {
            ':' => rest.peek() == Some(&'/'),
            '.' => out.to_ascii_lowercase().ends_with("www"),
            _ => false,
        };
        if markup || address {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_have_four_digits() {
        for (value, text) in [
            (37.361, "37.36"),
            (0.36, "0.3600"),
            (1234.56, "1235"),
            (0.0, "0"),
            (99999.0, "99999"),
            (1.0, "1.000"),
        ] {
            assert_eq!(number(value), text);
        }
    }

    #[test]
    fn a_place_has_no_negative_zero() {
        for (metres, text) in [
            (-0.0018, "0.00 m"),
            (-0.0, "0.00 m"),
            (-0.012, "-0.01 m"),
            (1.25, "1.25 m"),
        ] {
            assert_eq!(place(metres), text);
        }
    }

    #[test]
    fn a_limit_just_exceeded_never_reads_as_kept() {
        assert_eq!(percent(Some(1.0)), "100.0 %");
        assert_eq!(percent(Some(1.0_f64.next_up())), "100.1 %");
        assert_eq!(percent(Some(0.8)), "80.0 %");
        assert_eq!(percent(Some(0.80001)), "80.1 %");
        assert_eq!(percent(None), "–");
    }

    #[test]
    fn text_of_the_user_cannot_become_markup() {
        assert_eq!(
            escape("a|b\n# c <script> [x](y)"),
            "a\\|b \\# c \\<script\\> \\[x\\](y)"
        );
        assert_eq!(
            escape("see https://a.example, WWW.a.example; k: 1.5"),
            "see https\\://a.example, WWW\\.a.example; k: 1.5"
        );
        assert_eq!(one_line("a\u{1b}[2J\r\nb\u{9b}\u{202e}c"), "a [2J  b  c");
    }
}
