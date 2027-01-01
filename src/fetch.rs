//! Downloads puzzles from adventofcode.com.
//!
//! Needs the `session` cookie of a logged-in browser, read from (first match):
//! 1. the `AOC_SESSION` environment variable
//! 2. a `.aoc-session` file in the repository root
//! 3. `~/.config/aoc/session`
//!
//! Everything lands in `input/YYYY/dayDD/` (gitignored, since Advent of Code
//! asks that puzzle text and inputs are not redistributed):
//! - `part1.md`, `part2.md`  each part's statement, so a missing file means that
//!   part has not been downloaded yet (part 2 unlocks once part 1 is solved)
//! - `input.txt`             your puzzle input (downloaded once, then cached)
//! - `example.txt`           the first example block of the statement
//! - `answers.txt`           your accepted answers, used by the runner to show ✓ / ✗
//!
//! Fetching a day that is already there only goes to the site when a
//! statement, the input or an accepted answer is still missing. If
//! `src/aocYY/dayDD.rs` does not exist, it is created with empty parts and the
//! example and its answers filled into the `aoc!` macro. For an existing day the
//! only change ever made is adding a `part2 { ... }` example test to its `aoc!`
//! block once the part 2 example answer is known and the block has none yet.

use crate::runner::{PuzzleId, solutions};
use chrono::{FixedOffset, TimeZone, Utc};
use color_eyre::eyre::{Result, bail, eyre};
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

const BASE_URL: &str = "https://adventofcode.com";
const USER_AGENT: &str = "github.com/RedNapPanda/adventofrust (input downloader)";
/// Pause between requests when fetching many days, to go easy on the site.
const DELAY: Duration = Duration::from_secs(2);

/// What is still missing for a day, judged from the files on disk.
#[derive(Debug, PartialEq, Eq)]
pub struct Missing {
    pub parts: Vec<u8>,
    pub input: bool,
    /// An accepted answer is not saved yet, so a part may have been solved since.
    pub answers: bool,
}

impl Missing {
    pub fn of(id: &PuzzleId) -> Self {
        let parts = (1..=2).filter(|&p| !id.part_path(p).exists()).collect();
        let saved = fs::read_to_string(id.answers_path())
            .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
            .unwrap_or(0);
        Self { parts, input: !id.input_path().exists(), answers: saved < answer_count(id) }
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty() && !self.input && !self.answers
    }
}

/// How many answers a day has: two, except the last day of the year, whose
/// part 2 is a free star with nothing to submit.
fn answer_count(id: &PuzzleId) -> usize {
    let last_day = if id.year >= 2025 { 12 } else { 25 };
    if id.day == last_day { 1 } else { 2 }
}

/// Fetches one day. Returns whether anything was requested from the site.
pub fn fetch(id: PuzzleId, force: bool) -> Result<bool> {
    check_unlocked(&id)?;
    let missing = Missing::of(&id);
    let source = id.source_path();
    if !force && missing.is_empty() && source.exists() {
        println!("{id}: statements, input and answers already saved");
        return Ok(false);
    }

    let session = session_cookie()?;
    let dir = id.dir();
    fs::create_dir_all(&dir)?;

    let html = get(&format!("{BASE_URL}/{}/day/{}", id.year, id.day), &session)?;
    let puzzle = Puzzle::parse(&html);
    if puzzle.articles.is_empty() {
        bail!("no puzzle text found on the page for {id}; is the session cookie still valid?");
    }
    for (i, article) in puzzle.articles.iter().enumerate().take(2) {
        let part = i as u8 + 1;
        let path = id.part_path(part);
        let existed = path.exists();
        fs::write(&path, puzzle.part_markdown(i, article))?;
        if !existed {
            println!("{id}: saved part {part} to {}", path.display());
        }
    }
    for part in missing.parts.iter().filter(|&&p| p as usize > puzzle.articles.len()) {
        println!("{id}: part {part} is not available yet (solve part {} first)", part - 1);
    }

    if let Some(example) = &puzzle.example {
        fs::write(dir.join("example.txt"), example)?;
    }
    if let Some(example) = &puzzle.example2 {
        fs::write(dir.join("example2.txt"), example)?;
    }
    for (part, answer) in puzzle.example_answers.iter().enumerate() {
        if let Some(answer) = answer {
            println!("{id}: example answer for part {} (best guess): {answer}", part + 1);
        }
    }
    if !puzzle.answers.is_empty() {
        let saved = id.answers_path().exists();
        fs::write(id.answers_path(), puzzle.answers.join("\n") + "\n")?;
        if missing.answers || !saved {
            println!("{id}: saved {} accepted answer(s) to {}", puzzle.answers.len(), id.answers_path().display());
        }
    }

    let input_path = id.input_path();
    if force || !input_path.exists() {
        let input = get(&format!("{BASE_URL}/{}/day/{}/input", id.year, id.day), &session)?;
        fs::write(&input_path, input)?;
        println!("{id}: saved the input to {}", input_path.display());
    }

    if !source.exists() {
        fs::create_dir_all(source.parent().unwrap())?;
        fs::write(&source, scaffold(&puzzle))?;
        println!("{id}: created {}", source.display());
    } else if let Some(updated) = add_part2_test(&fs::read_to_string(&source)?, &puzzle) {
        fs::write(&source, updated)?;
        let input = if puzzle.example2.is_some() { "its own example (EXAMPLE_2)" } else { "EXAMPLE" };
        println!("{id}: added the part 2 example test to {} using {input}; check it", source.display());
    }
    Ok(true)
}

/// Fetches every day that has a solution (optionally only one year),
/// skipping days that already have both statements and an input.
pub fn fetch_existing(year: Option<u16>, force: bool) -> Result<()> {
    let ids = solutions()
        .into_iter()
        .map(|s| s.id())
        .filter(|id| year.is_none_or(|y| id.year == y))
        .collect::<Vec<_>>();
    // Fail once up front instead of once per day when there is no cookie.
    if force || ids.iter().any(|id| !Missing::of(id).is_empty()) {
        session_cookie()?;
    }
    let mut failed = 0;
    for id in ids {
        match fetch(id, force) {
            Ok(true) => sleep(DELAY),
            Ok(false) => {}
            Err(e) => {
                println!("{id}: {e}");
                failed += 1;
            }
        }
    }
    if failed > 0 {
        bail!("{failed} day(s) could not be fetched");
    }
    Ok(())
}

/// Moves files from older layouts into `input/YYYY/dayDD/`:
/// - `data/aocYY/dayDD` (the original runner) becomes `input.txt`
/// - `puzzle.md` (the first downloader) is split into `part1.md` and `part2.md`
///
/// Nothing is overwritten: a file that already exists in the new place is kept,
/// and the old one is left where it is.
pub fn migrate() -> Result<()> {
    let mut moved = 0;
    let old_root = Path::new("data");
    if old_root.is_dir() {
        for year_dir in sorted_dir(old_root)? {
            for file in sorted_dir(&year_dir)? {
                let module_path = format!("{}::{}", file_name(&year_dir), file_name(&file));
                let Some(id) = PuzzleId::from_module_path(&module_path).filter(|_| file.is_file()) else {
                    println!("skipping {} (not data/aocYY/dayDD)", file.display());
                    continue;
                };
                let target = id.input_path();
                if target.exists() {
                    println!("{id}: {} already exists, leaving {} in place", target.display(), file.display());
                    continue;
                }
                fs::create_dir_all(id.dir())?;
                fs::rename(&file, &target)?;
                println!("{id}: moved {} to {}", file.display(), target.display());
                moved += 1;
            }
            let _ = fs::remove_dir(&year_dir);
        }
        let _ = fs::remove_dir(old_root);
    }

    let input_root = Path::new(crate::runner::INPUT_DIR);
    if input_root.is_dir() {
        for year_dir in sorted_dir(input_root)?.into_iter().filter(|p| p.is_dir()) {
            for day_dir in sorted_dir(&year_dir)? {
                let puzzle = day_dir.join("puzzle.md");
                if !puzzle.is_file() {
                    continue;
                }
                let text = fs::read_to_string(&puzzle)?;
                let parts = split_puzzle_md(&text);
                for (i, part) in parts.iter().enumerate() {
                    let path = day_dir.join(format!("part{}.md", i + 1));
                    if !path.exists() {
                        fs::write(&path, part)?;
                        println!("split {} into {}", puzzle.display(), path.display());
                    }
                }
                fs::remove_file(&puzzle)?;
                moved += 1;
            }
        }
    }
    println!("Migrated {moved} file(s).");
    Ok(())
}

/// Splits the single `puzzle.md` of the first downloader at the part 2 heading.
fn split_puzzle_md(text: &str) -> Vec<String> {
    match text.find("## --- Part Two ---") {
        Some(i) => vec![text[..i].trim_end().to_string() + "\n", text[i..].trim_end().to_string() + "\n"],
        None => vec![text.trim_end().to_string() + "\n"],
    }
}

fn sorted_dir(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn check_unlocked(id: &PuzzleId) -> Result<()> {
    // Puzzles unlock at midnight US Eastern (UTC-5).
    let est = FixedOffset::west_opt(5 * 3600).unwrap();
    let unlock = est
        .with_ymd_and_hms(id.year as i32, 12, id.day as u32, 0, 0, 0)
        .single()
        .ok_or_else(|| eyre!("invalid date for {id}"))?;
    if Utc::now() < unlock {
        bail!("{id} unlocks at {unlock}, not yet");
    }
    Ok(())
}

fn session_cookie() -> Result<String> {
    let from_env = std::env::var("AOC_SESSION").ok();
    let from_files = || {
        let mut candidates = vec![PathBuf::from(".aoc-session")];
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            candidates.push(PathBuf::from(home).join(".config").join("aoc").join("session"));
        }
        candidates.into_iter().find_map(|p| fs::read_to_string(p).ok())
    };
    let raw = from_env.or_else(from_files).ok_or_else(|| {
        eyre!("no session cookie: set AOC_SESSION, or put it in .aoc-session or ~/.config/aoc/session")
    })?;
    let token = raw.trim().trim_start_matches("session=").to_string();
    if token.is_empty() {
        bail!("the session cookie is empty");
    }
    Ok(token)
}

fn get(url: &str, session: &str) -> Result<String> {
    match ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .set("Cookie", &format!("session={session}"))
        .call()
    {
        Ok(response) => Ok(response.into_string()?),
        Err(ureq::Error::Status(code, _)) => bail!("{url} answered HTTP {code} (expired session cookie or puzzle not unlocked?)"),
        Err(e) => Err(e.into()),
    }
}

#[derive(Debug, Default)]
struct Puzzle {
    /// Raw HTML of each `<article class="day-desc">` (one per unlocked part).
    articles: Vec<String>,
    /// The first `<pre><code>` block, which is the example in nearly every puzzle.
    example: Option<String>,
    /// A new example introduced by part 2, when it differs from part 1's.
    example2: Option<String>,
    /// The last highlighted `<code><em>` in each part, usually the example answer.
    example_answers: Vec<Option<String>>,
    /// "Your puzzle answer was ..." for each solved part.
    answers: Vec<String>,
}

impl Puzzle {
    fn parse(html: &str) -> Self {
        let article = Regex::new(r#"(?s)<article class="day-desc">(.*?)</article>"#).unwrap();
        let pre = Regex::new(r"(?s)<pre><code>(.*?)</code></pre>").unwrap();
        let em = Regex::new(r"(?s)<code><em>(.*?)</em></code>|<em><code>(.*?)</code></em>").unwrap();
        let answer = Regex::new(r"(?s)Your puzzle answer was <code>(.*?)</code>").unwrap();

        let articles = article.captures_iter(html).map(|c| c[1].to_string()).collect::<Vec<_>>();
        let example = articles
            .first()
            .and_then(|a| pre.captures(a))
            .map(|c| strip_tags(&c[1]));
        // Part 2 sometimes brings its own example: the first code block that
        // follows a mention of "example" in the part 2 text.
        let example2 = articles.get(1).and_then(|a| {
            let mut previous_end = 0;
            for c in pre.captures_iter(a) {
                let m = c.get(0).unwrap();
                let preceding = &a[previous_end..m.start()];
                previous_end = m.end();
                if preceding.to_lowercase().contains("example") {
                    return Some(strip_tags(&c[1]));
                }
            }
            None
        });
        let example2 = example2.filter(|e| Some(e) != example.as_ref());
        let example_answers = articles
            .iter()
            .map(|a| em.captures_iter(a).last().map(|c| strip_tags(c.get(1).or(c.get(2)).unwrap().as_str())))
            .collect();
        let answers = answer.captures_iter(html).map(|c| strip_tags(&c[1])).collect();
        Self { articles, example, example2, example_answers, answers }
    }

    /// One part's statement as markdown, with your accepted answer when there is one.
    fn part_markdown(&self, part: usize, article: &str) -> String {
        let mut md = html_to_markdown(article);
        if let Some(answer) = self.answers.get(part) {
            md += &format!("\nYour puzzle answer was `{answer}`.\n");
        }
        md
    }
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn strip_tags(s: &str) -> String {
    unescape(&Regex::new(r"<[^>]*>").unwrap().replace_all(s, ""))
}

fn html_to_markdown(html: &str) -> String {
    let rules: [(&str, &str); 10] = [
        (r"(?s)<h2[^>]*>(.*?)</h2>", "## $1\n\n"),
        (r"(?s)<pre><code>(.*?)</code></pre>", "```\n${1}```\n\n"),
        (r"(?s)<code>(.*?)</code>", "`$1`"),
        (r"(?s)<em[^>]*>(.*?)</em>", "**$1**"),
        (r#"(?s)<a [^>]*href="([^"]*)"[^>]*>(.*?)</a>"#, "[$2]($1)"),
        (r"(?s)<li>(.*?)</li>", "- $1\n"),
        (r"(?s)</?ul>", "\n"),
        (r"(?s)<p>(.*?)</p>", "$1\n\n"),
        (r"(?s)<span[^>]*>(.*?)</span>", "$1"),
        (r"<[^>]*>", ""),
    ];
    let mut text = html.to_string();
    for (pattern, replacement) in rules {
        text = Regex::new(pattern).unwrap().replace_all(&text, replacement).into_owned();
    }
    let text = unescape(&text).replace("](/", &format!("]({BASE_URL}/"));
    Regex::new(r"\n{3,}").unwrap().replace_all(text.trim(), "\n\n").into_owned() + "\n"
}

/// A Rust string literal for `s`, readable as a multi-line block when possible.
pub fn rust_string_literal(s: &str) -> String {
    let multiline = s.contains('\n')
        && !s.starts_with(char::is_whitespace)
        && !s.contains(['\\', '"', '\r'])
        && s.lines().all(|l| l == l.trim_end());
    if multiline {
        format!("\"\\\n{s}\"")
    } else {
        format!("{s:?}")
    }
}

fn answer_literal(answer: &str) -> String {
    if !answer.is_empty() && answer.chars().all(|c| c.is_ascii_digit()) {
        answer.to_string()
    } else {
        format!("{answer:?}")
    }
}

fn scaffold(puzzle: &Puzzle) -> String {
    let mut out = String::from(
        "use crate::PuzzleResult;\n\n\
         pub fn part1(_input: &str) -> PuzzleResult {\n    PuzzleResult::None\n}\n\n\
         pub fn part2(_input: &str) -> PuzzleResult {\n    PuzzleResult::None\n}\n\n",
    );
    match &puzzle.example {
        Some(example) => {
            out += &format!("const EXAMPLE: &str = {};\n\n", rust_string_literal(example));
            if let Some(example2) = &puzzle.example2 {
                out += &format!("const EXAMPLE_2: &str = {};\n\n", rust_string_literal(example2));
            }
            out += "crate::aoc! {\n";
            for part in 0..2 {
                let name = if part == 1 && puzzle.example2.is_some() { "EXAMPLE_2" } else { "EXAMPLE" };
                match puzzle.example_answers.get(part).cloned().flatten() {
                    Some(answer) => out += &format!("    part{} {{ {name} => {} }}\n", part + 1, answer_literal(&answer)),
                    None => out += &format!("    // part{} {{ {name} => ? }}\n", part + 1),
                }
            }
            out += "}\n";
        }
        None => out += "crate::aoc! {}\n",
    }
    out
}

/// Adds a part 2 example test to an existing day's `aoc!` block, once the part 2
/// example answer is known. Returns the new source, or `None` when there is
/// nothing to add: no answer yet, a part 2 test already there, or a day whose
/// block has no example tests on purpose (`crate::aoc! {}`).
fn add_part2_test(source: &str, puzzle: &Puzzle) -> Option<String> {
    let answer = puzzle.example_answers.get(1).cloned().flatten()?;
    let start = source.find("crate::aoc! {")?;
    let body_start = start + "crate::aoc! {".len();
    let end = body_start + source[body_start..].find("\n}")?;
    let body = &source[body_start..end];
    if body.lines().any(|l| l.trim_start().starts_with("part2")) {
        return None;
    }
    let placeholder = body.lines().find(|l| l.trim_start().starts_with("// part2"));
    if placeholder.is_none() && !body.lines().any(|l| l.trim_start().starts_with("part1")) {
        return None;
    }
    let name = match &puzzle.example2 {
        Some(_) if source.contains("const EXAMPLE_2:") => return None,
        Some(_) => "EXAMPLE_2",
        None if !source.contains("const EXAMPLE:") => return None,
        None => "EXAMPLE",
    };

    let mut body = body.to_string();
    if let Some(line) = placeholder {
        body = body.replacen(&format!("\n{line}"), "", 1);
    }
    body += &format!("\n    part2 {{ {name} => {} }}", answer_literal(&answer));

    let mut out = String::new();
    out += &source[..start];
    if let Some(example2) = &puzzle.example2 {
        out += &format!("const EXAMPLE_2: &str = {};\n\n", rust_string_literal(example2));
    }
    out += "crate::aoc! {";
    out += &body;
    out += &source[end..];
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<main>
<article class="day-desc"><h2>--- Day 1: Test ---</h2><p>For example:</p>
<pre><code>3   4
4   &lt;3
</code></pre>
<p>Total is <code><em>11</em></code>. See <a href="/2024/about">about</a>.</p></article>
<p>Your puzzle answer was <code>1234</code>.</p>
<article class="day-desc"><h2 id="part2">--- Part Two ---</h2><p>Now it is <code><em>31</em></code>.</p></article>
<p>Your puzzle answer was <code>5678</code>.</p>
</main>"#;

    #[test]
    fn parses_puzzle_page() {
        let puzzle = Puzzle::parse(PAGE);
        assert_eq!(puzzle.articles.len(), 2);
        assert_eq!(puzzle.example.as_deref(), Some("3   4\n4   <3\n"));
        assert_eq!(puzzle.example_answers, vec![Some("11".to_string()), Some("31".to_string())]);
        assert_eq!(puzzle.example2, None);
        assert_eq!(puzzle.answers, vec!["1234", "5678"]);
        let md = puzzle.part_markdown(0, &puzzle.articles[0]);
        assert!(md.starts_with("## --- Day 1: Test ---"));
        assert!(md.ends_with("Your puzzle answer was `1234`.\n"));
        assert!(puzzle.part_markdown(1, &puzzle.articles[1]).starts_with("## --- Part Two ---"));
        assert!(md.contains("```\n3   4\n4   <3\n```"));
        assert!(md.contains("[about](https://adventofcode.com/2024/about)"));
    }

    #[test]
    fn splits_old_puzzle_md() {
        let parts = split_puzzle_md("## --- Day 1: A ---\n\none\n\n## --- Part Two ---\n\ntwo\n");
        assert_eq!(parts, vec!["## --- Day 1: A ---\n\none\n", "## --- Part Two ---\n\ntwo\n"]);
        assert_eq!(split_puzzle_md("only part one\n").len(), 1);
    }

    #[test]
    fn nothing_missing_for_a_day_with_all_files() {
        let id = PuzzleId::new(2015, 25);
        let missing = Missing::of(&id);
        assert_eq!(missing.parts, vec![1, 2]);
        assert!(missing.input && !missing.is_empty());
    }

    #[test]
    fn string_literals() {
        assert_eq!(rust_string_literal("ab\ncd\n"), "\"\\\nab\ncd\n\"");
        assert_eq!(rust_string_literal("ab \ncd\n"), "\"ab \\ncd\\n\"");
        assert_eq!(rust_string_literal("abc"), "\"abc\"");
    }

    #[test]
    fn scaffold_registers_with_example() {
        let source = scaffold(&Puzzle::parse(PAGE));
        assert!(source.contains("crate::aoc! {\n    part1 { EXAMPLE => 11 }\n    part2 { EXAMPLE => 31 }\n}"));
    }

    const PAGE_NEW_EXAMPLE: &str = r#"<article class="day-desc"><h2>--- Day 3 ---</h2><p>For example:</p>
<pre><code>a
</code></pre><p>Gives <code><em>1</em></code>.</p></article>
<article class="day-desc"><h2>--- Part Two ---</h2><p>For example:</p>
<pre><code>b
</code></pre><p>Gives <code><em>2</em></code>.</p></article>"#;

    const MIGRATED: &str = "pub fn part1() {}\n\nconst EXAMPLE: &str = \"x\";\n\ncrate::aoc! {\n    part1 { EXAMPLE => 11 }\n}\n";

    #[test]
    fn adds_part2_test_to_existing_day() {
        let updated = add_part2_test(MIGRATED, &Puzzle::parse(PAGE)).unwrap();
        assert!(updated.ends_with("crate::aoc! {\n    part1 { EXAMPLE => 11 }\n    part2 { EXAMPLE => 31 }\n}\n"));
        // Running fetch again changes nothing.
        assert_eq!(add_part2_test(&updated, &Puzzle::parse(PAGE)), None);
    }

    #[test]
    fn replaces_scaffold_placeholder() {
        let mut part1_only = Puzzle::parse(PAGE);
        part1_only.example_answers.truncate(1);
        let source = scaffold(&part1_only);
        assert!(source.contains("    // part2 { EXAMPLE => ? }\n"));
        let updated = add_part2_test(&source, &Puzzle::parse(PAGE)).unwrap();
        assert!(updated.contains("crate::aoc! {\n    part1 { EXAMPLE => 11 }\n    part2 { EXAMPLE => 31 }\n}"));
        assert!(!updated.contains("// part2"));
    }

    #[test]
    fn uses_part2_example_when_it_is_new() {
        let puzzle = Puzzle::parse(PAGE_NEW_EXAMPLE);
        assert_eq!(puzzle.example2.as_deref(), Some("b\n"));
        let updated = add_part2_test(MIGRATED, &puzzle).unwrap();
        assert!(updated.contains("const EXAMPLE_2: &str = \"\\\nb\n\";\n\ncrate::aoc! {"));
        assert!(updated.contains("    part2 { EXAMPLE_2 => 2 }\n}"));
        assert!(scaffold(&puzzle).contains("    part2 { EXAMPLE_2 => 2 }\n"));
    }

    #[test]
    fn leaves_days_without_example_tests_alone() {
        let source = "// No example test: reasons.\ncrate::aoc! {}\n";
        assert_eq!(add_part2_test(source, &Puzzle::parse(PAGE)), None);
        let no_part2_answer = Puzzle::parse(&PAGE[..PAGE.find("<article class=\"day-desc\"><h2 id").unwrap()]);
        assert_eq!(add_part2_test(MIGRATED, &no_part2_answer), None);
    }

    #[test]
    fn last_day_has_one_answer() {
        assert_eq!(answer_count(&PuzzleId::new(2024, 25)), 1);
        assert_eq!(answer_count(&PuzzleId::new(2025, 12)), 1);
        assert_eq!(answer_count(&PuzzleId::new(2024, 12)), 2);
        assert!(Missing::of(&PuzzleId::new(2015, 24)).answers);
    }
}
