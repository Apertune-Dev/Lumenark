//! A check that UI code does not contain text that users see.
//!
//! It looks for string literals in the calls that show text. That finds what is usually
//! forgotten, but not text that takes another way, for example through a variable.

use std::path::{Path, PathBuf};

/// Calls with text for the user as their first argument.
const CALLS: &[&str] = &[
    ".label(",
    ".button(",
    ".small_button(",
    ".selectable_label(",
    ".selectable_value(",
    ".checkbox(",
    ".radio(",
    ".radio_value(",
    ".toggle(",
    ".heading(",
    ".weak(",
    ".strong(",
    ".small(",
    ".monospace(",
    ".colored_label(",
    ".hyperlink_to(",
    ".link(",
    ".menu_button(",
    ".collapsing(",
    ".on_hover_text(",
    ".on_disabled_hover_text(",
    ".hint_text(",
    ".prefix(",
    ".suffix(",
    ".selected_text(",
    ".set_title(",
    ".add_filter(",
    "Button::new(",
    "Button::selectable(",
    "Label::new(",
    "RichText::new(",
    "CollapsingHeader::new(",
    "Window::new(",
    "ProgressBar::text(",
];

/// Text that is the same in every language.
const NOT_TRANSLATED: &[&str] = &[
    "Lumenark",
    "OpenStreetMap contributors",
    "https://www.openstreetmap.org/copyright",
    "hub.example.com",
    "Esc",
    "ICC",
    "JPEG",
    "WebP",
    " MP",
    " mm",
    " pt",
    " px",
];

#[test]
fn test_ui_code_contains_no_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    for path in source_files(&root) {
        let code = std::fs::read_to_string(&path).unwrap();
        for (line, text) in shown_literals(&code) {
            found.push(format!("{}:{line}: {text:?}", path.display()));
        }
    }
    assert!(
        found.is_empty(),
        "Text for users belongs into locales/en.ftl, see docs/translating.md:\n{}",
        found.join("\n")
    );
}

#[test]
fn test_literals_are_found() {
    let code = "ui.label(\"Two words\");\nui.button(\n    format!(\"Open {name}\"),\n);\n\
                ui.selectable_value(&mut value, 1, \"Never\");\n\
                ui.label(localization.text(MessageId::A));\nui.label(\"×\");\n\
                ui.weak(\"{name} \\n\");\nui.heading(\"Lumenark\");\n// ui.label(\"Comment\")\n\
                map.get(\"key\");\nui.suffix(\" seconds\");\n\
                #[cfg(test)]\nmod tests {\n    ui.label(\"Only a test\");\n}\n";
    let expected = [
        (1, "Two words"),
        (2, "Open {name}"),
        (5, "Never"),
        (12, " seconds"),
    ];
    assert_eq!(shown_literals(code), expected);
    // Git can check out files with these line endings on Windows.
    assert_eq!(shown_literals(&code.replace('\n', "\r\n")), expected);
}

fn source_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(source_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs")
            && path
                .file_stem()
                .is_some_and(|stem| stem != "tests" && stem != "literals")
        {
            files.push(path);
        }
    }
    files.sort();
    files
}

/// The literals with words in calls that show text, with the line of the call.
fn shown_literals(code: &str) -> Vec<(usize, &str)> {
    let code = without_tests(code);
    let mut found = Vec::new();
    for call in CALLS {
        for (start, _) in code.match_indices(call) {
            let line_start = code[..start].rfind('\n').map_or(0, |end| end + 1);
            if code[line_start..start].trim_start().starts_with("//") {
                continue;
            }
            let line = code[..start].matches('\n').count() + 1;
            let arguments = arguments(&code[start + call.len()..]);
            let texts = literals(arguments)
                .into_iter()
                .filter(|text| has_words(text));
            found.extend(texts.map(|text| (line, text)));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// The code before the tests, which are at the end of a file. Git can check out files with
/// `\r\n` on Windows.
fn without_tests(code: &str) -> &str {
    const ATTRIBUTE: &str = "#[cfg(test)]";
    code.match_indices(ATTRIBUTE)
        .find(|(start, _)| {
            let rest = &code[start + ATTRIBUTE.len()..];
            rest.trim_start_matches(['\r', '\n']).starts_with("mod ")
        })
        .map_or(code, |(start, _)| &code[..start])
}

/// The code up to the parenthesis that ends the call.
fn arguments(code: &str) -> &str {
    let mut depth = 0_usize;
    let mut in_text = false;
    let mut is_escaped = false;
    for (index, character) in code.char_indices() {
        match character {
            _ if is_escaped => is_escaped = false,
            '\\' if in_text => is_escaped = true,
            '"' => in_text = !in_text,
            '(' if !in_text => depth += 1,
            ')' if !in_text && depth == 0 => return &code[..index],
            ')' if !in_text => depth -= 1,
            _ => {}
        }
    }
    code
}

/// The literals that are passed directly, or as the format of `format!`. Lists contain file
/// extensions.
fn literals(arguments: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = arguments;
    let mut before = String::new();
    while let Some(start) = rest.find('"') {
        before.push_str(&rest[..start]);
        let text = &rest[start + 1..];
        let mut is_escaped = false;
        let end = text.find(|character| {
            let ends = character == '"' && !is_escaped;
            is_escaped = character == '\\' && !is_escaped;
            ends
        });
        let Some(end) = end else { break };
        // Literals in other calls are names of arguments or keys.
        let opened = before.trim_end();
        let count = |character| before.matches(character).count();
        let is_direct = count('(') == count(')') && count('[') == count(']');
        if is_direct || opened.ends_with("format!(") {
            found.push(&text[..end]);
        }
        rest = &text[end + 1..];
    }
    found
}

/// Whether there are letters outside of placeholders and escapes.
fn has_words(text: &str) -> bool {
    let mut depth = 0_usize;
    let mut previous = ' ';
    let mut letters = 0;
    for character in text.chars() {
        match character {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 && previous != '\\' && character.is_alphabetic() => letters += 1,
            _ => {}
        }
        previous = character;
    }
    letters > 1 && !NOT_TRANSLATED.contains(&text)
}
