//! Downloads a day's puzzle from adventofcode.com.
//!
//! Needs the `session` cookie of a logged-in browser, read from (first match):
//! 1. the `AOC_SESSION` environment variable
//! 2. a `.aoc-session` file in the repository root
//! 3. `~/.config/aoc/session`
//!
//! Everything lands in `input/YYYY/dayDD/` (gitignored, since Advent of Code
//! asks that puzzle text and inputs are not redistributed):
//! - `puzzle.md`       the problem statement (part 2 appears once part 1 is solved)
//! - `input.txt`       your puzzle input (downloaded once, then cached)
//! - `example.txt`     the first example block of the statement
//! - `answers.txt`     your accepted answers, used by the runner to show ✓ / ✗
//!
//! If `src/aocYY/dayDD.rs` does not exist, it is created with empty parts and
//! the example and its answer filled into the `aoc!` macro.

use crate::runner::PuzzleId;
use chrono::{FixedOffset, TimeZone, Utc};
use color_eyre::eyre::{Result, bail, eyre};
use regex::Regex;
use std::fs;
use std::path::PathBuf;

const BASE_URL: &str = "https://adventofcode.com";
const USER_AGENT: &str = "github.com/RedNapPanda/adventofrust (input downloader)";

pub fn fetch(id: PuzzleId, force: bool) -> Result<()> {
    check_unlocked(&id)?;
    let session = session_cookie()?;
    let dir = id.dir();
    fs::create_dir_all(&dir)?;

    let html = get(&format!("{BASE_URL}/{}/day/{}", id.year, id.day), &session)?;
    let puzzle = Puzzle::parse(&html);
    if puzzle.articles.is_empty() {
        bail!("no puzzle text found on the page for {id}; is the session cookie still valid?");
    }
    fs::write(dir.join("puzzle.md"), puzzle.markdown())?;
    println!("Saved the statement to {}", dir.join("puzzle.md").display());

    let input_path = id.input_path();
    if force || !input_path.exists() {
        let input = get(&format!("{BASE_URL}/{}/day/{}/input", id.year, id.day), &session)?;
        fs::write(&input_path, input)?;
        println!("Saved the input to {}", input_path.display());
    } else {
        println!("Input already saved at {}", input_path.display());
    }

    if let Some(example) = &puzzle.example {
        fs::write(dir.join("example.txt"), example)?;
        println!("Saved the example to {}", dir.join("example.txt").display());
    }
    for (part, answer) in puzzle.example_answers.iter().enumerate() {
        println!("Example answer for part {} (best guess): {answer}", part + 1);
    }
    if !puzzle.answers.is_empty() {
        fs::write(id.answers_path(), puzzle.answers.join("\n") + "\n")?;
        println!("Saved your accepted answers to {}", id.answers_path().display());
    }

    let source = id.source_path();
    if source.exists() {
        println!("{} already exists, leaving it alone.", source.display());
    } else {
        fs::create_dir_all(source.parent().unwrap())?;
        fs::write(&source, scaffold(&puzzle))?;
        println!("Created {}", source.display());
    }
    Ok(())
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
    /// The last highlighted `<code><em>` in each part, usually the example answer.
    example_answers: Vec<String>,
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
        let example_answers = articles
            .iter()
            .filter_map(|a| em.captures_iter(a).last())
            .map(|c| strip_tags(c.get(1).or(c.get(2)).unwrap().as_str()))
            .collect();
        let answers = answer.captures_iter(html).map(|c| strip_tags(&c[1])).collect();
        Self { articles, example, example_answers, answers }
    }

    fn markdown(&self) -> String {
        self.articles.iter().map(|a| html_to_markdown(a)).collect::<Vec<_>>().join("\n\n")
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
            out += "crate::aoc! {\n";
            for part in 0..2 {
                match puzzle.example_answers.get(part) {
                    Some(answer) => out += &format!("    part{} {{ EXAMPLE => {} }}\n", part + 1, answer_literal(answer)),
                    None => out += &format!("    // part{} {{ EXAMPLE => ? }}\n", part + 1),
                }
            }
            out += "}\n";
        }
        None => out += "crate::aoc! {}\n",
    }
    out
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
        assert_eq!(puzzle.example_answers, vec!["11", "31"]);
        assert_eq!(puzzle.answers, vec!["1234", "5678"]);
        let md = puzzle.markdown();
        assert!(md.starts_with("## --- Day 1: Test ---"));
        assert!(md.contains("```\n3   4\n4   <3\n```"));
        assert!(md.contains("[about](https://adventofcode.com/2024/about)"));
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
}
