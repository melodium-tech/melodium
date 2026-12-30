//! Every `pub async fn` of the client has a doc comment whose first line is one sentence, as the
//! rules of CONTRIBUTING.md ask: that line is the summary rustdoc shows, the JSDoc of the `.d.ts`
//! and the description of the call as a tool. A lint checks that a comment exists, not what it
//! says.

use std::fs;
use std::path::Path;

/// What is wrong with the doc comment `lines` (without their `///`), none when it follows the
/// rules.
fn problem(lines: &[String]) -> Option<String> {
    let Some(first) = lines.first() else {
        return Some("no doc comment".into());
    };
    if first.split_whitespace().count() < 3 {
        return Some(format!("first line shorter than a sentence: {first:?}"));
    }
    if !first.ends_with('.') {
        return Some(format!("first line not ending with a period: {first:?}"));
    }
    if first.trim_end_matches('.').contains(". ") {
        return Some(format!(
            "first line holding more than one sentence: {first:?}"
        ));
    }
    if lines.get(1).is_some_and(|second| !second.is_empty()) {
        return Some("first sentence going on past its line: it must stand alone".into());
    }
    if lines.iter().any(|line| line.contains('\u{2014}')) {
        return Some("an em dash".into());
    }
    None
}

/// The `pub async fn` of `source` with the lines of their doc comments.
fn methods(source: &str) -> Vec<(String, Vec<String>)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut methods = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("pub async fn ") else {
            continue;
        };
        let name = rest
            .split(['(', '<'])
            .next()
            .unwrap_or_default()
            .to_string();
        let mut above = index;
        while above > 0 && lines[above - 1].trim_start().starts_with("#[") {
            above -= 1;
        }
        let mut doc = Vec::new();
        while above > 0 && lines[above - 1].trim_start().starts_with("///") {
            above -= 1;
            let text = lines[above].trim_start().trim_start_matches("///");
            doc.insert(0, text.strip_prefix(' ').unwrap_or(text).to_string());
        }
        methods.push((name, doc));
    }
    methods
}

#[test]
fn every_method_has_a_first_line_that_is_one_sentence() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut found, mut problems) = (0, Vec::new());
    for entry in fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        // The tests of a module are not its calls.
        let source = source.split("#[cfg(test)]").next().unwrap();
        for (name, doc) in methods(source) {
            found += 1;
            if let Some(problem) = problem(&doc) {
                let file = path.file_name().unwrap().to_string_lossy();
                problems.push(format!("{file}: {name}: {problem}"));
            }
        }
    }
    // A change of the sources that this does not read any more must not pass as no error.
    assert!(found > 150, "only {found} methods found");
    assert!(
        problems.is_empty(),
        "methods whose doc comment does not follow the rules:\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_rules_catch_what_they_are_for() {
    let doc = |text: &str| text.lines().map(str::to_string).collect::<Vec<_>>();
    assert!(problem(&doc("Lists the runs of an organization.")).is_none());
    assert!(problem(&doc("Lists the runs of an organization.\n\nAny member.")).is_none());
    assert!(problem(&[]).is_some());
    assert!(problem(&doc("Lists runs")).is_some());
    assert!(problem(&doc("Runs.")).is_some());
    assert!(problem(&doc("Lists the runs. Newest first.")).is_some());
    assert!(problem(&doc("Lists the runs of an\norganization.")).is_some());
    assert!(problem(&doc("Lists the runs.\n\nNewest first \u{2014} always.")).is_some());
}
