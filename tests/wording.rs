//! Personal wording and traces of history in the files of the repository (GUIDE.md,
//! "Documentation"): rules, documentation, comments and rustdoc state what holds, not who said it,
//! when, or in which issue. A section of the conventions that a text names is one of theirs, and
//! their page on the site cites no place in print.

use std::path::Path;
use std::process::Command;

/// Files that record history by their nature, that name the author and the date of a release as
/// metadata, or that are not written by hand.
fn skipped(path: &str) -> bool {
    path == "CHANGELOG.md"
        || path == "CITATION.cff"
        || path == "LICENSE"
        || path.ends_with("/LICENSE")
        || path == "Cargo.lock"
        || path == "tests/wording.rs"
        || path.ends_with(".pins.json")
        || [".png", ".svg", ".ico", ".pdf", ".gz"]
            .iter()
            .any(|ext| path.ends_with(ext))
}

/// Test-only files: under `tests/` or `benches/` of the root crate or of a crate in `crates/`, and
/// fixtures.
fn is_test(path: &str) -> bool {
    let in_crate = path
        .strip_prefix("crates/")
        .and_then(|rest| rest.split_once('/'))
        .map_or(path, |(_, rest)| rest);
    in_crate.starts_with("tests/")
        || in_crate.starts_with("benches/")
        || path.ends_with(".fixtures.json")
}

/// A Rust source file of a library: under `src/` of the root crate or of a crate in `crates/`.
fn is_library_source(path: &str) -> bool {
    let in_src = path.starts_with("src/")
        || path
            .strip_prefix("crates/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(_, rest)| rest.starts_with("src/"));
    in_src && Path::new(path).extension().is_some_and(|e| e == "rs")
}

fn is_reference(path: &str) -> bool {
    path.starts_with("references/")
}

/// The rules of the work here, which name the maintainer.
fn is_rules_of_work(path: &str) -> bool {
    // The complete conventions are read by users as well: the guide and the rustdoc link them.
    path == "AGENTS.md"
        || path.starts_with("docs/process/") && path != "docs/process/conventions.md"
}

fn is_process(path: &str) -> bool {
    is_rules_of_work(path) || path.starts_with(".github/")
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Byte offsets of `needle` in `hay` with a word boundary on both sides.
fn find_word(hay: &str, needle: &str) -> Option<usize> {
    let bytes = hay.as_bytes();
    hay.match_indices(needle).map(|(i, _)| i).find(|&i| {
        let end = i + needle.len();
        (i == 0 || !is_word_byte(bytes[i - 1])) && (end == bytes.len() || !is_word_byte(bytes[end]))
    })
}

fn person_named(line: &str) -> Option<String> {
    // Lines that name the author or the holder of the copyright, as metadata.
    let trimmed = line.trim_start();
    let assigns = |key: &str| {
        trimmed
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    };
    if line.contains('©')
        || assigns("author")
        || assigns("authors")
        || assigns("copyright")
        || trimmed.starts_with("\"author\"")
        || line.starts_with("Copyright (c)")
    {
        return None;
    }
    ["Thomas", "Lottermoser"]
        .iter()
        .find(|name| find_word(line, name).is_some())
        .map(|name| (*name).to_string())
}

fn maintainer(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    ["maintainer", "maintainers"]
        .iter()
        .find(|word| find_word(&lower, word).is_some())
        .map(|word| (*word).to_string())
}

fn decision_record(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    let phrases = [
        "decided by the maintainer",
        "decided by maintainer",
        "decided by the owner",
        "decided by owner",
        "chosen while implementing",
        "asked with options",
        "asked with proposals",
        "asked with a design",
        "asked with a recommendation",
        "asked before implementation",
        "maintainer decision",
    ];
    let bytes = lower.as_bytes();
    let at_word = |i: usize, len: usize| {
        (i == 0 || !is_word_byte(bytes[i - 1]))
            && (i + len == bytes.len() || !is_word_byte(bytes[i + len]))
    };
    for p in phrases {
        if lower.match_indices(p).any(|(i, _)| at_word(i, p.len())) {
            return Some(p.to_string());
        }
    }
    lower.match_indices("decided on").find_map(|(i, m)| {
        if i > 0 && is_word_byte(bytes[i - 1]) {
            return None;
        }
        let rest = &lower[i + m.len()..];
        let after = rest.trim_start();
        let next = after.chars().next()?;
        (after.len() < rest.len() && (next == '#' || next.is_ascii_digit())).then(|| m.to_string())
    })
}

/// Digits starting at byte `i`, as their length.
fn digits_at(bytes: &[u8], i: usize) -> usize {
    bytes[i..].iter().take_while(|b| b.is_ascii_digit()).count()
}

/// `#12 B3`, `#12 item B3`: an item of an internal list.
fn internal_id(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    for (i, _) in line.match_indices('#') {
        let n = digits_at(bytes, i + 1);
        if n == 0 {
            continue;
        }
        let rest = &line[i + 1 + n..];
        let after_space = rest.trim_start();
        if after_space.len() == rest.len() {
            continue;
        }
        let after_word = ["item", "step", "point", "question"]
            .iter()
            .find_map(|w| {
                let rest = after_space.strip_prefix(w)?;
                let trimmed = rest.trim_start();
                (trimmed.len() < rest.len()).then_some(trimmed)
            })
            .unwrap_or(after_space);
        let b = after_word.as_bytes();
        if b.len() >= 2
            && (b'A'..=b'H').contains(&b[0])
            && b[1].is_ascii_digit()
            && (b.len() == 2 || !is_word_byte(b[2]))
        {
            return Some(line[i..line.len() - after_word.len() + 2].to_string());
        }
    }
    None
}

/// `#12` or `owner/repo#12`; not an anchor (`page.md#12`) or an entity (`&#38;`).
fn issue_number(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    for (i, _) in line.match_indices('#') {
        let n = digits_at(bytes, i + 1);
        if n == 0 {
            continue;
        }
        let end = i + 1 + n;
        if end < bytes.len() && is_word_byte(bytes[end]) {
            continue;
        }
        let repo_char = |b: u8| is_word_byte(b) || b == b'.' || b == b'-';
        // owner/repo#12
        let mut j = i;
        while j > 0 && repo_char(bytes[j - 1]) {
            j -= 1;
        }
        if j < i && j > 0 && bytes[j - 1] == b'/' {
            let mut k = j - 1;
            while k > 0 && repo_char(bytes[k - 1]) {
                k -= 1;
            }
            if k < j - 1 {
                return Some(line[k..end].to_string());
            }
        }
        let preceded = i > 0 && {
            let p = bytes[i - 1];
            is_word_byte(p) || matches!(p, b'&' | b'/' | b'-')
        };
        if !preceded && n <= 4 {
            return Some(line[i..end].to_string());
        }
    }
    None
}

/// `YYYY-MM-DD` with a year of this century.
fn date(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    (0..bytes.len().saturating_sub(9)).find_map(|i| {
        let s = &bytes[i..i + 10];
        let ok = s[0] == b'2'
            && s[1] == b'0'
            && s[2].is_ascii_digit()
            && s[3].is_ascii_digit()
            && s[4] == b'-'
            && (b'0'..=b'1').contains(&s[5])
            && s[6].is_ascii_digit()
            && s[7] == b'-'
            && (b'0'..=b'3').contains(&s[8])
            && s[9].is_ascii_digit()
            && (i == 0 || !is_word_byte(bytes[i - 1]))
            && (i + 10 == bytes.len() || !is_word_byte(bytes[i + 10]));
        ok.then(|| line[i..i + 10].to_string())
    })
}

type Rule = (&'static str, fn(&str) -> Option<String>);

/// The rules that apply to a file.
fn rules_for(path: &str) -> Vec<Rule> {
    let mut rules: Vec<Rule> = vec![
        ("a person named", person_named),
        ("a decision record", decision_record),
        ("an internal issue id", internal_id),
    ];
    if is_reference(path) {
        return rules;
    }
    if !is_rules_of_work(path) {
        rules.push(("\"maintainer\"", maintainer));
    }
    if is_test(path) || is_process(path) {
        return rules;
    }
    rules.push(("an issue number", issue_number));
    rules.push(("a date", date));
    rules
}

/// The first line of the item that follows, past empty lines and attributes (also those written
/// over several lines, or followed by a comment).
fn item_after_attributes<'a>(lines: &[&'a str]) -> Option<&'a str> {
    let ends_attribute = |line: &str| {
        line.split("//")
            .next()
            .is_some_and(|code| code.trim_end().ends_with(']'))
    };
    let mut in_attribute = false;
    for line in lines.iter().map(|l| l.trim()) {
        if in_attribute || line.starts_with("#[") {
            in_attribute = !ends_attribute(line);
        } else if !line.is_empty() {
            return Some(line);
        }
    }
    None
}

/// The findings in one file's text, as `path:line: message`. In a library source file, the unit
/// tests from `#[cfg(test)] mod …` on are test code, with other attributes between the two.
fn check_text(path: &str, text: &str) -> Vec<String> {
    let library_source = is_library_source(path);
    let library_rules = rules_for(path);
    let test_rules = rules_for("tests/");
    let mut in_tests = false;
    let mut findings = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if library_source && line.trim() == "#[cfg(test)]" {
            let item = item_after_attributes(&lines[index + 1..]);
            if item.is_some_and(|l| l.starts_with("mod ") || l.starts_with("pub(crate) mod ")) {
                in_tests = true;
            }
        }
        let rules = if in_tests {
            &test_rules
        } else {
            &library_rules
        };
        for (what, rule) in rules {
            if let Some(found) = rule(line) {
                findings.push(format!("{path}:{}: {what} ({found:?})", index + 1));
            }
        }
    }
    findings
}

/// The paths of the files under version control in the checkout at `root`, those of its index:
/// not an untracked file, such as a build directory inside the checkout.
fn files_under_version_control(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .args(["ls-files", "--cached"])
        .current_dir(root)
        .output()
        .expect("git runs in the checkout");
    assert!(output.status.success(), "git ls-files fails");
    let listing = String::from_utf8(output.stdout).expect("paths are UTF-8");
    listing.lines().map(str::to_string).collect()
}

#[test]
fn files_under_version_control_state_what_holds_without_persons_dates_or_issue_numbers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut findings = Vec::new();
    for path in files_under_version_control(root)
        .iter()
        .filter(|p| !skipped(p))
    {
        let Ok(bytes) = std::fs::read(root.join(path)) else {
            continue; // deleted in the working tree
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue; // a binary file
        };
        findings.extend(check_text(path, &text));
    }
    assert!(
        findings.is_empty(),
        "{}\n\n{} finding(s). State what holds, without persons, dates or issue numbers (GUIDE.md, \"Documentation\").",
        findings.join("\n"),
        findings.len()
    );
}

/// A text as one line: its lines without the leaders of a comment, joined by a space.
fn on_one_line(text: &str) -> String {
    text.lines()
        .map(|line| {
            line.trim_start_matches(|c: char| c.is_whitespace() || "/!*#".contains(c))
                .trim_end()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The names in quotes at the start of `text`, each after a comma, `and`, `of`, a bracket or the
/// word `section`: `, "A", "B" and "C"`.
fn names_at_the_start(text: &str) -> Vec<String> {
    let before = [
        ", ",
        " and ",
        ", and ",
        " of ",
        " (",
        ", section ",
        ", sections ",
    ];
    let mut rest = text;
    let mut names = Vec::new();
    while let Some((name, after)) = before
        .iter()
        .find_map(|b| rest.strip_prefix(b)?.strip_prefix('"')?.split_once('"'))
    {
        names.push(name.to_string());
        rest = after;
    }
    names
}

/// Which of the two texts of conventions a name refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Text {
    /// `docs/process/conventions.md`.
    Complete,
    /// The page of the site, `docs/conventions.md`.
    Page,
    /// Either: the text says `the conventions` only.
    Either,
}

/// The sections of the conventions that a text, on one line, names in quotes after a file or `the
/// conventions`, each with the text it is of: `docs/process/conventions.md`, "A" and "B"; the
/// conventions ("A"); `(conventions.md#a), "An item"`.
fn sections_named(text: &str) -> Vec<(Text, String)> {
    ["conventions.md", "the conventions"]
        .iter()
        .flat_map(|file| text.match_indices(file))
        .flat_map(|(at, file)| {
            let of = if file == "the conventions" {
                Text::Either
            } else if text[..at].ends_with("process/") {
                Text::Complete
            } else {
                Text::Page
            };
            let rest = &text[at + file.len()..];
            let rest = rest.strip_prefix('#').map_or(rest, |anchor| {
                anchor.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '-')
            });
            names_at_the_start(rest.trim_start_matches(['`', ')']))
                .into_iter()
                .map(move |name| (of, name))
        })
        .collect()
}

/// The complete conventions, as the guide of the site and the bindings link them.
const COMPLETE: &str =
    "https://github.com/manganite/symcrys/blob/main/docs/process/conventions.md#";

/// The page of conventions of the site, as the bindings link it.
const PAGE: &str = "https://manganite.github.io/symcrys/conventions.html#";

/// The titles in quotes of the links that begin with `file` in a text on one line, each with the
/// anchor it links: `["A title"](conventions.md#a-title)`.
fn titles_linked(text: &str, file: &str) -> Vec<(String, String)> {
    text.match_indices(&format!("\"]({file}"))
        .filter_map(|(at, before)| {
            let (_, title) = text[..at].rsplit_once("[\"")?;
            let (anchor, _) = text[at + before.len()..].split_once(')')?;
            Some((title.to_string(), anchor.to_string()))
        })
        .collect()
}

/// The anchors after `file` in a text, wherever it stands, each with the label of a link of
/// `TypeDoc` where it is one: `{@link …#a-title | A title}`.
fn anchors_linked(text: &str, file: &str) -> Vec<(String, Option<String>)> {
    text.match_indices(file)
        .map(|(at, _)| {
            let rest = &text[at + file.len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .unwrap_or(rest.len());
            let label = rest[end..]
                .strip_prefix(" | ")
                .and_then(|l| l.split_once('}'));
            (rest[..end].to_string(), label.map(|(l, _)| l.to_string()))
        })
        .collect()
}

/// Whether a file is a source of the Python or of the npm package, whose texts their users read.
fn in_a_package(path: &str) -> bool {
    path.starts_with("crates/")
        && ["/src/", "/python/", "/ts/"]
            .iter()
            .any(|directory| path.contains(directory))
}

/// The headings of a text of conventions, which alone have anchors.
fn headings(conventions: &str) -> Vec<String> {
    conventions
        .lines()
        .filter(|line| line.starts_with('#'))
        .filter_map(|line| Some(line.trim_start_matches('#').strip_prefix(' ')?.to_string()))
        .collect()
}

/// The sections that `docs/process/conventions.md`, on one line, names of itself: the names in
/// quotes after a bracket or `of`, ("A" below), the rule of "A" and "B". A quotation of print there
/// begins with a small letter or is a sentence, longer than the name of a section, of six words at
/// most.
fn own_sections_named(conventions: &str) -> Vec<String> {
    [" (\"", " of \""]
        .iter()
        .flat_map(|before| conventions.match_indices(before))
        .flat_map(|(at, _)| names_at_the_start(&conventions[at..]))
        .filter(|name| name.starts_with(char::is_uppercase) && name.split(' ').count() <= 6)
        .collect()
}

/// The sections of a text of conventions: its headings and the names in bold that begin an item or
/// a paragraph.
fn sections_of_the_conventions(conventions: &str) -> Vec<String> {
    let heading = |line: &str| Some(line.trim_start_matches('#').strip_prefix(' ')?.to_string());
    let item = |line: &str| {
        let line = line.trim_start();
        let line = line.strip_prefix("- ").unwrap_or(line);
        let (name, _) = line.strip_prefix("**")?.split_once("**")?;
        Some(name.trim_end_matches(['.', ':']).to_string())
    };
    conventions
        .lines()
        .filter_map(|line| {
            if line.starts_with('#') {
                heading(line)
            } else {
                item(line)
            }
        })
        .collect()
}

/// The anchor of a heading, as the site writes it.
fn anchor_of(heading: &str) -> String {
    heading.to_lowercase().replace(' ', "-")
}

/// Every section of the conventions that a file names is one of the text it names: of the complete
/// text, `docs/process/conventions.md`, or of the page of the site, `docs/conventions.md`; after
/// `the conventions` alone, of one of the two. Read are the names in quotes after the file or `the
/// conventions`, headings and items ([`sections_named`]); the titles in quotes of the links into
/// each text, against the heading of the anchor ([`titles_linked`]); the anchors of every link to
/// the site and to the complete text on GitHub, against the headings, with the labels of `TypeDoc`
/// ([`anchors_linked`]); and the names in the complete text itself after a bracket or `of`
/// ([`own_sections_named`]). No link leads to the source of the page. Not read are a name before
/// the file ("A" of `docs/process/conventions.md`), a name with other words between the two, a name
/// within a string of Rust, whose quotes are escaped, and any other name of its own in the complete
/// text (what "A" refuses), which nothing tells from a quotation of print; nor the changelog, whose
/// entries name the files of their version.
#[test]
fn every_section_of_the_conventions_that_a_file_names_is_one_of_them() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read =
        |file: &str| std::fs::read_to_string(root.join(file)).expect("the text is in the checkout");
    let (complete, page) = (
        read("docs/process/conventions.md"),
        read("docs/conventions.md"),
    );
    let (mut named, mut linked) = (0, 0);
    let mut unknown = Vec::new();
    for path in files_under_version_control(root)
        .iter()
        .filter(|p| !skipped(p) && *p != "CHANGELOG.md" && *p != "tests/wording.rs")
    {
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue; // deleted in the working tree, or a binary file
        };
        let text = on_one_line(&text);
        let mut names = sections_named(&text);
        if path == "docs/process/conventions.md" {
            let own = own_sections_named(&text).into_iter();
            names.extend(own.map(|name| (Text::Complete, name)));
        }
        named += names.len();
        for (of, name) in names {
            let in_complete = sections_of_the_conventions(&complete).contains(&name);
            let in_page = sections_of_the_conventions(&page).contains(&name);
            let found = match of {
                Text::Complete => in_complete,
                Text::Page => in_page,
                // The packages link the page only (`GUIDE.md` §5, "Bindings").
                Text::Either if in_a_package(path) => in_page,
                Text::Either => in_complete || in_page,
            };
            if !found {
                unknown.push(format!("{path}: {name:?} ({of:?})"));
            }
        }
        for (file, target) in [("conventions.md#", &page), (COMPLETE, &complete)] {
            for (title, anchor) in titles_linked(&text, file) {
                if !headings(target).contains(&title) || anchor_of(&title) != anchor {
                    unknown.push(format!("{path}: {title:?} for {file}{anchor}"));
                }
            }
        }
        for (file, target) in [(PAGE, &page), (COMPLETE, &complete)] {
            for (anchor, label) in anchors_linked(&text, file) {
                linked += 1;
                let labelled = label.is_none_or(|l| anchor_of(&l) == anchor);
                if !labelled || !headings(target).iter().any(|h| anchor_of(h) == anchor) {
                    unknown.push(format!("{path}: {file}{anchor}"));
                }
            }
        }
        if text.contains("/blob/main/docs/conventions.md") {
            unknown.push(format!("{path}: a link to the source of the page"));
        }
    }
    assert!(named > 150, "{named} names of sections are read");
    assert!(linked > 150, "{linked} links are read");
    assert!(
        unknown.is_empty(),
        "the conventions have no such section:\n{}",
        unknown.join("\n")
    );
}

/// The page of conventions of the site cites no section, table, figure or page of print
/// (`GUIDE.md` §7); the anchors are in the complete text. Its lists are whole.
#[test]
fn the_page_of_conventions_cites_no_place_in_print_and_has_whole_lists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/conventions.md"))
        .expect("the page is in the checkout");
    let found = places_in_print(&on_one_line(&page));
    assert!(found.is_empty(), "docs/conventions.md cites {found:?}");
    // An item of a list begins a line: within one it is a piece of the item before it.
    let swallowed =
        |line: &&str| line.trim_start_matches("- ").contains("- **") || line.ends_with(" -");
    let swallowed: Vec<&str> = page.lines().filter(swallowed).collect();
    assert!(
        swallowed.is_empty(),
        "docs/conventions.md has {swallowed:?}"
    );
    let complete = std::fs::read_to_string(root.join("docs/process/conventions.md"))
        .expect("the complete text is in the checkout");
    let anchors = places_in_print(&on_one_line(&complete)).len();
    assert!(anchors > 300, "{anchors} places in print are read");
}

/// The places in print that a text on one line cites, a word for one before a number: `§ 1.4.2`,
/// `Table 2.1.1.1`, `Figs. 1`, `Chapter 3`, `eq. (1.5.1.8)`, `p. 39`, `pages 77–80`.
fn places_in_print(text: &str) -> Vec<String> {
    const WORDS: [&str; 24] = [
        "§", "§§", "section", "sections", "sec.", "table", "tables", "tab.", "figure", "figures",
        "fig.", "figs.", "chapter", "chapters", "ch.", "part", "equation", "eq.", "eqs.", "page",
        "pages", "p.", "pp.", "No.",
    ];
    let open = |word: &str| word.trim_start_matches(['(', '[']).to_string();
    let numbered = |word: &str| open(word).starts_with(|c: char| c.is_ascii_digit());
    let spaced = text
        .replace('§', "§ ")
        .replace("§ § ", "§§ ")
        .replace("§  ", "§ ");
    let words: Vec<&str> = spaced.split(' ').collect();
    words
        .windows(2)
        .filter(|w| numbered(w[1]))
        .filter(|w| {
            WORDS.contains(&open(w[0]).as_str()) || WORDS.contains(&&*open(w[0]).to_lowercase())
        })
        .map(|w| w.join(" "))
        .collect()
}

#[test]
fn the_names_of_sections_are_read_in_each_form() {
    let named = |text: &str| -> Vec<String> {
        let names = sections_named(&on_one_line(text)).into_iter();
        names.map(|(_, name)| name).collect()
    };
    let of = |text: &str| sections_named(text)[0].0;
    assert_eq!(
        of("`docs/process/conventions.md`, \"Bounds\""),
        Text::Complete
    );
    assert_eq!(of("`docs/conventions.md`, \"Bounds\""), Text::Page);
    assert_eq!(of("the conventions, \"Bounds\""), Text::Either);
    let one =
        "/// frame (`docs/process/conventions.md`, \"Cartesian\n    /// frame\"), \"no name\"";
    assert_eq!(named(one), ["Cartesian frame"]);
    for text in [
        "`docs/conventions.md`, \"Symbols\" and \"Settings\"",
        "`docs/conventions.md` (\"Symbols\", \"Settings\")",
        "`docs/conventions.md`, sections \"Symbols\" and \"Settings\"",
        "[they](conventions.md#keys), \"Symbols\" and \"Settings\"",
        "those of the conventions (\"Symbols\" and \"Settings\")",
    ] {
        assert_eq!(named(text), ["Symbols", "Settings"], "{text}");
    }
    let links = "in [\"Plane groups\"](conventions.md#plane-groups), [so](conventions.md#a)";
    let plane_groups = [("Plane groups".to_string(), "plane-groups".to_string())];
    assert_eq!(titles_linked(links, "conventions.md#"), plane_groups);
    assert_eq!(titles_linked(links, COMPLETE), []);
    let links = format!("in [\"Plane groups\"]({COMPLETE}plane-groups), <{PAGE}settings>.");
    assert_eq!(titles_linked(&links, "conventions.md#"), []);
    assert_eq!(titles_linked(&links, COMPLETE), plane_groups);
    assert_eq!(
        anchors_linked(&links, PAGE),
        [("settings".to_string(), None)]
    );
    assert_eq!(
        anchors_linked(&links, COMPLETE),
        [("plane-groups".to_string(), None)]
    );
    let label = format!("{{@link {PAGE}plane-groups | Plane groups}}.");
    let plane_groups = ("plane-groups".to_string(), Some("Plane groups".to_string()));
    assert_eq!(anchors_linked(&label, PAGE), [plane_groups]);
    assert_eq!(
        headings("# A\n\n- **An item.** Text.\n\n## B c\n"),
        ["A", "B c"]
    );
    assert_eq!(
        places_in_print("ITA § 1.4.2 (Table 2.1, pp. 3–4), a Table of p. and 3"),
        ["§ 1.4.2", "(Table 2.1,", "pp. 3–4),"]
    );
    for place in [
        "§1.4.2",
        "Section 2.1",
        "Figure 1.5",
        "Chapter 3",
        "page 721",
        "Eq. (1.5)",
    ] {
        assert_eq!(
            places_in_print(&format!("as in {place}, so")).len(),
            1,
            "{place}"
        );
    }
    assert_eq!(
        own_sections_named("by (\"Tensors\" below), the rule of \"Keys\" and \"Bounds\", (\"x\")"),
        ["Tensors", "Keys", "Bounds"]
    );
    let conventions = "# Conventions\n\n## Symbols\n\n- **Cells of a lattice.** Text **bold**.\n\n\
                       **A paragraph.** Text.";
    assert_eq!(
        sections_of_the_conventions(conventions),
        [
            "Conventions",
            "Symbols",
            "Cells of a lattice",
            "A paragraph"
        ]
    );
}

#[test]
fn the_files_under_version_control_are_those_of_the_index_not_untracked_ones() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("wording-scope");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("a directory of the tests can be made");
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .args(args)
            .current_dir(&root)
            .output()
            .expect("git runs")
            .status;
        assert!(status.success(), "git {args:?} fails");
    };
    git(&["init", "--quiet"]);
    std::fs::write(root.join("tracked.md"), "tracked").expect("a file can be written");
    git(&["add", "tracked.md"]);
    std::fs::write(root.join("untracked.md"), "as of 2026-11-29").expect("a file can be written");
    assert_eq!(files_under_version_control(&root), ["tracked.md"]);
    std::fs::remove_dir_all(&root).expect("the directory of the test can be removed");
}

#[test]
fn each_rule_finds_its_pattern_and_leaves_lookalikes_alone() {
    assert_eq!(check_text("src/a.rs", "// fixed in #318").len(), 1);
    assert_eq!(
        check_text("src/a.rs", "// see manganite/symcrys#12").len(),
        1
    );
    assert_eq!(
        check_text("src/a.rs", "// see page.md#12 and &#38;"),
        [] as [std::string::String; 0]
    );
    assert_eq!(check_text("src/a.rs", "// as of 2026-11-29").len(), 1);
    assert_eq!(check_text("src/a.rs", "// the maintainer said").len(), 1);
    for path in ["AGENTS.md", "docs/process/changes.md"] {
        assert_eq!(
            check_text(path, "the maintainer decides, #12, 2026-11-29"),
            [] as [std::string::String; 0]
        );
    }
    assert_eq!(
        check_text("tests/a.rs", "// pins of #318, 2026-11-29"),
        [] as [std::string::String; 0]
    );
    assert_eq!(check_text("src/a.rs", "// Thomas wrote this").len(), 1);
    assert_eq!(
        check_text("Cargo.toml", "authors = [\"Thomas Lottermoser\"]"),
        [] as [std::string::String; 0]
    );
    assert_eq!(
        check_text("README.md", "[MIT](LICENSE) © 2026 Thomas Lottermoser"),
        [] as [std::string::String; 0]
    );
    assert_eq!(check_text("src/a.rs", "// see #12 B3").len(), 2);
    assert_eq!(check_text("tests/a.rs", "// decided on #5").len(), 1);
    let one = |path: &str, text: &str| check_text(path, text).len() == 1;
    assert!(one("crates/x/src/a.rs", "// see #12"));
    assert!(one("src/x/tests/a.rs", "// see #12"));
    assert!(one("crates/x/src/tests/a.rs", "// see #12"));
    assert_eq!(check_text("crates/x/tests/a.rs", "// see #12").len(), 0);
    assert!(one(
        "crates/x/src/a.rs",
        "#[cfg(test)]\nmod tests {\n// the maintainer"
    ));
    assert!(one("src/a.rs", "// #12\n#[cfg(test)]\nmod tests {\n// #12"));
    assert!(one("src/a.rs", "#[cfg(test)]\nfn helper() {}\n// #12"));
    assert!(one(
        "src/a.rs",
        "// #12\n#[cfg(test)]\n#[allow(clippy::float_cmp)] // exact\nmod tests {\n// #12"
    ));
    assert!(one(
        "src/a.rs",
        "// #12\n#[cfg(test)]\n#[allow(\n    clippy::float_cmp,\n)]\nmod tests {\n// #12"
    ));
    assert!(one(
        "src/a.rs",
        "#[cfg(test)]\n#[allow(clippy::float_cmp)]\nfn helper() {}\n// #12"
    ));
    assert!(one("src/a.rs", "// undecided on 3, maintainer decisions"));
    assert_eq!(check_text("src/a.rs", "// see #12  item  B3").len(), 2);
    assert!(one("GUIDE.md", "the maintainer"));
    assert!(one(".github/a.yml", "the maintainer"));
    assert!(one("src/a.rs", "// authorship by Thomas"));
}
