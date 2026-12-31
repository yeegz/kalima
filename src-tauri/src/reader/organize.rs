//! Turns a document into a script that is easy to read aloud: headings become
//! sections, wrapped lines become paragraphs again, and what belongs to the
//! page and not the text (page numbers, running headers) goes. No word of the
//! text itself is changed.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::{HashMap, HashSet};

/// A line of a document. `size` is its letter height, 0 when unknown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct DocLine {
    pub text: String,
    pub size: f32,
    /// More space above it than between the lines of a paragraph.
    pub gap: bool,
}

const LONGEST_HEADING: usize = 80;

/// How often a text without headings is looked at again. It settles after one
/// or two; a line like "> - > - x" would go on for as long as it is.
const AGAIN: usize = 4;

pub fn from_text(text: &str) -> String {
    organize_text(text, AGAIN)
}

fn organize_text(text: &str, again: usize) -> String {
    let text = text.replace("\r\n", "\n");
    let mut pages = Vec::new();
    // A form feed is where a page of an exported text ends.
    for page in text.split('\u{0C}') {
        let mut gap = false;
        let mut lines: Vec<DocLine> = Vec::new();
        for line in page.split(['\n', '\r', '\u{0B}', '\u{85}', '\u{2028}', '\u{2029}']) {
            let line = line.trim();
            // A row of a table stands on its own.
            let row = line.len() > 1 && line.starts_with('|') && line.ends_with('|');
            if line.is_empty() || line.starts_with("```") || is_rule(line) {
                // "Title" over "=====".
                if line.starts_with("===") && !gap {
                    if let Some(title) = lines.last_mut().filter(|l| l.gap) {
                        title.text.insert_str(0, "# ");
                    }
                }
                gap = true;
                continue;
            }
            // The top of a later page may go on from the one before it.
            let start = lines.is_empty() && pages.is_empty();
            let line = line.trim_start_matches("> ");
            lines.push(DocLine {
                text: match bold_title(line) {
                    Some(title) => format!("# {title}"),
                    None if row => line.trim_matches(['|', ' ']).to_string(),
                    None => line.to_string(),
                },
                size: 0.0,
                gap: gap || row || start,
            });
            gap = row;
        }
        pages.push(lines);
    }
    without_marks(&organize_pages(pages, again))
}

/// "-----", "* * *", or what is under the head of a Markdown table.
fn is_rule(line: &str) -> bool {
    let marks = line.chars().filter(|c| "-*_=".contains(*c)).count();
    marks >= 3 && line.chars().all(|c| "-*_=|: ".contains(c))
}

/// "Motivation . . . . . 3", in a table of contents.
fn is_contents(line: &str) -> bool {
    let rest = line.trim_end_matches(|c| digit(c).is_some());
    let dots = |c: char| ". …·_".contains(c);
    let led = &rest[rest.trim_end_matches(dots).len()..];
    rest.len() < line.len() && led.chars().filter(|c| *c != ' ').count() > 4
}

/// Without Markdown's marks for bold, code and links, which nobody says.
fn without_marks(text: &str) -> String {
    let mut out = text.to_string();
    for mark in ["**", "`"] {
        let n = mark.len();
        let mut from = 0;
        while let Some(start) = out[from..].find(mark).map(|i| i + from) {
            let Some(end) = out[start + n..].find(mark).map(|i| i + start + n) else {
                break;
            };
            // Not "2 ** 3", and not the old way to quote, `like this'.
            let inside = &out[start + n..end];
            if inside.is_empty() || inside.trim() != inside || (n == 1 && inside.contains('\'')) {
                from = end;
                continue;
            }
            out.replace_range(end..end + n, "");
            out.replace_range(start..start + n, "");
            from = end - n;
        }
    }
    // "[our site](https://…)" is read as "our site"; "[pause]" stays.
    let mut from = 0;
    while let Some(middle) = out[from..].find("](").map(|i| i + from) {
        from = middle + 2;
        let Some(end) = out[from..].find(')').map(|i| i + from) else {
            break;
        };
        let to = &out[from..end];
        let link = !to.contains(' ') && to.contains(['.', '/', '#', ':']);
        if let Some(start) = out[..middle].rfind('[').filter(|_| link) {
            out.replace_range(middle..=end, "");
            out.remove(start);
            from = middle - 1;
            // A picture is "![what it shows](…)".
            if out[..start].ends_with('!') {
                out.remove(start - 1);
                from -= 1;
            }
        }
    }
    out
}

/// A line that is all bold is how many write a heading.
fn bold_title(line: &str) -> Option<&str> {
    let title = line.strip_prefix("**")?.strip_suffix("**")?.trim();
    let alone = !title.is_empty() && !title.contains("**") && !ends_a_thought(title);
    (alone && width(title) <= LONGEST_HEADING).then_some(title)
}

/// Letters some PDFs draw as one, and spaces that aren't.
fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'ﬁ' => out.push_str("fi"),
            'ﬂ' => out.push_str("fl"),
            'ﬀ' => out.push_str("ff"),
            'ﬃ' => out.push_str("ffi"),
            'ﬄ' => out.push_str("ffl"),
            '\u{00AD}' | '\u{200B}' | '\u{FEFF}' => {}
            c if c.is_whitespace() || c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    // Where a word may break; at the end of a line it did.
    if text.trim_end().ends_with('\u{00AD}') {
        out.push('-');
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn digit(c: char) -> Option<i64> {
    match c {
        '0'..='9' => Some(c as i64 - '0' as i64),
        '٠'..='٩' => Some(c as i64 - '٠' as i64),
        '۰'..='۹' => Some(c as i64 - '۰' as i64),
        _ => None,
    }
}

/// A number short enough to be a page's.
fn number(word: &str) -> Option<i64> {
    let digits: Vec<i64> = word.chars().map(digit).collect::<Option<_>>()?;
    (1..=4)
        .contains(&digits.len())
        .then(|| digits.iter().fold(0, |n, d| n * 10 + d))
}

/// The numbers in "12", "- 12 -", "Page 3 of 9", "3/9" or "第 3 页", and
/// whether it says that they are a page's.
fn page_numbers(text: &str) -> Option<(Vec<i64>, bool)> {
    if !text
        .chars()
        .all(|c| c.is_alphanumeric() || " -–—/|.·()[]".contains(c))
    {
        return None;
    }
    let mut named = false;
    let mut numbers = Vec::new();
    let text = text
        .to_lowercase()
        .replace(['第', '页', '頁', '共'], " page ");
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        match word {
            "page" | "p" | "صفحة" => named = true,
            "of" | "من" => {}
            _ => numbers.push(number(word)?),
        }
    }
    (1..=2).contains(&numbers.len()).then_some((numbers, named))
}

/// Drops page numbers, and lines that come back at the same place at the edge
/// of page after page.
fn drop_page_furniture(pages: &mut [Vec<DocLine>], body: f32) {
    if pages.len() < 2 {
        return;
    }
    // The places at a page's edge, and the line that is there: the first is
    // 0 and the last -1.
    let edges = |n: usize| {
        let top = (0..n.min(3)).map(|i| (i as i64, i));
        top.chain((0..n.min(3)).map(move |i| (-1 - i as i64, n - 1 - i)))
    };
    let large = |l: &DocLine| body > 0.0 && l.size >= body * 1.15;
    let small = |l: &DocLine| l.size < body * 0.95;
    // A cover's title is larger than the running header with the same words.
    // "Step 1" and "Step 2" are two titles, but "Report, page 1" is a footer.
    let key = |place: i64, l: &DocLine| -> (i64, String, i32) {
        // Only normalize a page label at the end. Removing every digit
        // from a sentence such as "On page 2 we sold 30" loses real text.
        let words: Vec<_> = l.text.split_whitespace().collect();
        let mut keep = words.as_slice();
        if !large(l) {
            for (i, word) in words.iter().enumerate() {
                if matches!(bare(word).as_str(), "page" | "صفحة")
                    && page_numbers(&words[i..].join(" ")).is_some()
                {
                    keep = &words[..=i];
                    break;
                }
            }
        }
        if small(l) && keep.len() > 1 {
            if number(keep[keep.len() - 1]).is_some() {
                keep = &keep[..keep.len() - 1];
            } else if number(keep[0]).is_some() {
                keep = &keep[1..];
            }
        }
        let label = keep.join(" ");
        (place, label, (l.size * 2.0).round() as i32)
    };
    // "The Harbour 42" and, two pages on, "The Harbour 44", in small letters.
    let counts = |place: i64, l: &DocLine, p: usize| {
        let words = || l.text.split_whitespace();
        let n = words().next_back().and_then(number);
        n.or_else(|| words().next().and_then(number))
            .filter(|_| small(l))
            .map(|n| (key(place, l), n - p as i64))
    };
    let mut running: HashMap<_, usize> = HashMap::new();
    let mut seen: HashMap<_, Vec<usize>> = HashMap::new();
    let mut counted: HashMap<i64, HashSet<usize>> = HashMap::new();
    for (p, page) in pages.iter().enumerate() {
        for (place, i) in edges(page.len()) {
            let line = &page[i];
            seen.entry(key(place, line)).or_default().push(p);
            if let Some(k) = counts(place, line, p) {
                *running.entry(k).or_default() += 1;
            }
            if let Some((numbers, _)) = page_numbers(&line.text) {
                counted.entry(numbers[0] - p as i64).or_default().insert(p);
            }
        }
    }
    let most = (pages.len() / 2 + 1).max(3);
    for (p, page) in pages.iter_mut().enumerate() {
        let gone: HashSet<usize> = edges(page.len())
            .filter(|(place, i)| {
                let line = &page[*i];
                if let Some((numbers, named)) = page_numbers(&line.text) {
                    // A number is the page's when it goes up with the pages.
                    let first = numbers[0] - p as i64;
                    return named || first == 1 || counted[&first].len() > 1;
                }
                if !line.text.chars().any(char::is_alphabetic) {
                    return false;
                }
                let on = &seen[&key(*place, line)];
                if large(line) {
                    // A title over most slides is said once.
                    return on.len() >= most && on[0] != p;
                }
                // A chapter's name is only over its own pages, and in a book
                // over every other one.
                on.len() >= most
                    || on.iter().filter(|q| q.abs_diff(p) <= 4).count() >= 3
                    || counts(*place, line, p).is_some_and(|k| running[&k] > 1)
            })
            .map(|(_, i)| i)
            .collect();
        let first = (0..page.len()).find(|i| !gone.contains(i));
        if let Some(first) = first.filter(|i| *i > 0 && p > 0) {
            // The space was the header's: the text may go on from the last page.
            page[first].gap = false;
        }
        let mut i = 0;
        page.retain(|_| {
            i += 1;
            !gone.contains(&(i - 1))
        });
    }
}

/// Word's own bullets are letters of a symbol font.
fn is_bullet(c: char) -> bool {
    "•▪◦‣●○■□➢✓·*-–".contains(c) || ('\u{E000}'..='\u{F8FF}').contains(&c)
}

/// The text behind its bullet, or behind all of them.
fn bullet(text: &str) -> Option<&str> {
    let mut found = None;
    while let Some(rest) = one_bullet(found.unwrap_or(text)) {
        found = Some(rest);
    }
    found
}

fn one_bullet(text: &str) -> Option<&str> {
    let rest = text.strip_prefix(is_bullet)?;
    // "-5 degrees" and "*note" are not lists.
    let rest = rest.strip_prefix(' ')?.trim_start();
    let rest = ["[ ] ", "[x] ", "[X] "]
        .iter()
        .find_map(|done| rest.strip_prefix(done))
        .unwrap_or(rest);
    (!rest.is_empty()).then_some(rest)
}

fn numbered(text: &str) -> bool {
    let digits = text.chars().take_while(|c| digit(*c).is_some()).count();
    let mut rest = text.chars().skip(digits);
    (1..=2).contains(&digits)
        && match rest.next() {
            Some(')' | '.' | '-') => rest.next() == Some(' '),
            mark => mark == Some('、'),
        }
}

fn ends_a_thought(text: &str) -> bool {
    text.trim_end_matches(['"', '”', '’', ')', '»', '」', '』'])
        .ends_with(['.', '!', '?', ':', '…', '؟', '۔', '。', '！', '？', '：'])
}

/// Chinese and Japanese, written without spaces.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{2E80}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}'
        | '\u{FF00}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}')
}

fn width(text: &str) -> usize {
    text.chars().count()
}

/// `# Title`, as the editor writes it.
fn marked(text: &str) -> bool {
    let marks = text.chars().take_while(|c| *c == '#').count();
    (1..=6).contains(&marks) && text[marks..].starts_with(' ')
}

/// The letter height most of the text is in.
fn body_size(pages: &[Vec<DocLine>]) -> f32 {
    let mut sizes: Vec<(f32, usize)> = pages
        .iter()
        .flatten()
        .filter(|l| l.size > 0.0)
        .map(|l| (l.size, l.text.len()))
        .collect();
    sizes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = sizes.iter().map(|s| s.1).sum::<usize>() / 2;
    let mut so_far = 0;
    for (size, letters) in sizes {
        so_far += letters;
        if so_far >= half {
            return size;
        }
    }
    0.0
}

/// Lines that go on without a gap, all alike, are one title or no title.
fn mark_titles(lines: &[DocLine], is: &mut [bool], most: usize, like: impl Fn(&DocLine) -> bool) {
    let mut i = 0;
    while i < lines.len() {
        let mut end = i;
        while end < lines.len() && like(&lines[end]) && (end == i || !lines[end].gap) {
            end += 1;
        }
        let long: usize = lines[i..end].iter().map(|l| width(&l.text)).sum();
        if end > i && end - i <= most && long <= LONGEST_HEADING * 2 {
            let title = !lines[end - 1].text.ends_with(['.', '。']);
            is[i..end].iter_mut().for_each(|h| *h |= title);
        }
        i = end.max(i + 1);
    }
}

/// Which lines are headings: by their size or marks when there are any, and
/// else by how they stand in the text.
fn headings(lines: &[DocLine], body: f32) -> Vec<bool> {
    let mut is = vec![false; lines.len()];
    let ends = |i: usize| lines.get(i + 1).is_none_or(|n| n.gap);
    let shouts = |l: &DocLine| {
        (4..=LONGEST_HEADING).contains(&width(&l.text))
            && !l.text.ends_with('.')
            && bullet(&l.text).is_none()
            && l.text.to_uppercase() == l.text
            && l.text.to_lowercase() != l.text
    };
    if body > 0.0 {
        mark_titles(lines, &mut is, 4, |l| l.size >= body * 1.15);
        for (i, line) in lines.iter().enumerate() {
            is[i] |= line.gap && ends(i) && shouts(line);
        }
        return is;
    }
    if lines.iter().any(|l| marked(&l.text)) {
        return lines.iter().map(|l| marked(&l.text)).collect();
    }
    mark_titles(lines, &mut is, 2, shouts);

    let alone = |i: usize| {
        lines.get(i).is_some_and(|l| {
            l.gap
                && ends(i)
                && width(&l.text) <= LONGEST_HEADING
                && l.text.split_whitespace().count() <= 9
                && !ends_a_thought(&l.text)
                && !l.text.ends_with([',', ';', '،', '，'])
                && bullet(&l.text).is_none()
        })
    };
    let prose = |i: usize| {
        lines
            .get(i)
            .is_some_and(|l| ends_a_thought(&l.text) || width(&l.text) >= 60 || !ends(i))
    };
    // Short lines one after another are a list that lost its bullets.
    let listed = |i: usize| {
        let l = &lines[i];
        l.text.ends_with([':', '：']) || (l.gap && !prose(i))
    };
    for i in 0..lines.len() {
        is[i] |= alone(i)
            && match i {
                0 => prose(1) || is.get(1) == Some(&true) || (alone(1) && prose(2)),
                _ => prose(i + 1) && (is[i - 1] || !listed(i - 1)),
            };
    }
    is
}

/// A word without what is around it.
fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// What there is to tell a word's own hyphen from one that broke it.
struct Words {
    known: HashSet<String>,
    /// Lines end in the middle of a word often: the text was hyphenated.
    broken: bool,
}

impl Words {
    fn of(lines: &[DocLine]) -> Self {
        let broken = |l: &&DocLine| l.text.ends_with('-');
        let known = lines.iter().flat_map(|l| {
            // Half a word isn't one.
            let n = l.text.split_whitespace().count() - usize::from(broken(&l));
            l.text.split_whitespace().take(n).map(bare)
        });
        Self {
            known: known.collect(),
            broken: lines.iter().filter(broken).count() * 40 > lines.len(),
        }
    }

    fn own_hyphen(&self, half: &str, rest: &str) -> bool {
        let known = |w: &str| self.known.contains(w);
        !known(&format!("{half}{rest}"))
            && (!self.broken
                || half == "self"
                || known(&format!("{half}-{rest}"))
                || (known(half) && known(rest)))
    }
}

/// Two parts of a paragraph, put together where a line ended.
fn join(last: &mut String, text: &str, words: &Words) {
    let mut before = last.chars().rev();
    let end = before.next().unwrap_or(' ');
    let start = text.chars().next().unwrap_or(' ');
    if unspaced(end) && unspaced(start) {
        last.push_str(text);
        return;
    }
    let first = bare(text.split_whitespace().next().unwrap_or_default());
    let hyphen = end == '-'
        && before.next().is_some_and(char::is_alphanumeric)
        && start.is_alphanumeric()
        // "pre- and post-war"
        && !matches!(first.as_str(), "and" | "or" | "to" | "und" | "oder");
    if !hyphen {
        last.push(' ');
    } else if start.is_lowercase() {
        let half = bare(last.split_whitespace().next_back().unwrap_or_default());
        if !words.own_hyphen(&half, &first) {
            last.pop();
        }
    }
    last.push_str(text);
}

/// The script for a document, in the editor's form: `# ` before a heading and
/// an empty line between paragraphs.
pub fn organize(pages: Vec<Vec<DocLine>>) -> String {
    organize_pages(pages, AGAIN)
}

fn organize_pages(mut pages: Vec<Vec<DocLine>>, again: usize) -> String {
    for page in &mut pages {
        let mut gap = false;
        page.retain_mut(|line| {
            line.text = clean(&line.text);
            line.gap |= gap;
            // A bullet can come as a line of its own, before its text.
            let mark = line.text.chars().all(|c| is_bullet(c) || c == ' ');
            gap = mark || is_rule(&line.text) || is_contents(&line.text);
            !gap
        });
    }
    let body = body_size(&pages);
    drop_page_furniture(&mut pages, body);
    for first in pages.iter_mut().filter_map(|p| p.first_mut()) {
        // Text may go on over the end of a page, a title doesn't.
        first.gap |= body > 0.0 && first.size >= body * 1.15;
    }
    let mut lines: Vec<DocLine> = pages.into_iter().flatten().collect();
    if let Some(first) = lines.first_mut() {
        first.gap = true;
    }
    let mut widths: Vec<usize> = lines.iter().map(|l| width(&l.text)).collect();
    widths.sort_unstable();
    if widths.iter().filter(|w| **w > 130).count() * 10 > widths.len() {
        // Lines this long were never wrapped: each is a paragraph.
        lines.iter_mut().for_each(|l| l.gap = true);
    }
    // Where a full line ends, to tell a wrapped line from a short last one.
    let full = widths.get(widths.len() * 9 / 10).copied().unwrap_or(0);
    let is_heading = headings(&lines, body);
    let words = Words::of(&lines);

    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    let mut last_width = 0;
    for (i, line) in lines.iter().enumerate() {
        let item = bullet(&line.text);
        let text = item.unwrap_or(&line.text);
        if is_heading[i] {
            let title = text.trim_start_matches('#').trim();
            // A title over two lines is one title.
            match out.last_mut() {
                Some(last) if i > 0 && is_heading[i - 1] && !line.gap && body > 0.0 => {
                    join(last, title, &words);
                }
                _ => out.push(format!("# {title}")),
            }
            open = false;
            continue;
        }
        let first = match text.chars().next() {
            Some(c) if unspaced(c) => 1,
            _ => width(text.split(' ').next().unwrap_or_default()),
        };
        let joins = open
            && !line.gap
            && item.is_none()
            && !numbered(text)
            && out.last().is_some_and(|last| {
                // A line with room for the next word was ended on purpose.
                let room = (last_width + 1 + first) * 20 < full * 17;
                let short = last_width * 10 < full * 8;
                let goes_on = text.starts_with(char::is_lowercase) || last.ends_with('-');
                !(room && !goes_on) && !(short && ends_a_thought(last))
            });
        match out.last_mut().filter(|_| joins) {
            Some(last) => join(last, text, &words),
            None => out.push(text.to_string()),
        }
        open = true;
        last_width = width(&line.text);
    }
    let settled = out.len() == lines.len()
        && out
            .iter()
            .zip(&lines)
            .all(|(p, l)| l.gap && l.size == 0.0 && *p == l.text);
    let text = out.join("\n\n");
    // Without a heading the paragraphs may still show which ones are.
    if again == 0 || settled || out.iter().any(|p| marked(p)) {
        text
    } else {
        organize_text(&text, again - 1)
    }
}

fn attribute(e: &quick_xml::events::BytesStart, name: &str) -> String {
    e.try_get_attribute(name)
        .ok()
        .flatten()
        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
        .unwrap_or_default()
}

/// `&amp;` or `&#8217;` in the text of a file.
fn character(r: &quick_xml::events::BytesRef) -> Result<Option<char>, String> {
    let name = r.decode().map_err(|e| e.to_string())?;
    Ok(match name.as_ref() {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => r.resolve_char_ref().ok().flatten(),
    })
}

/// "heading 2", or as an id "heading2".
fn is_heading_style(name: &str) -> bool {
    let level = name.strip_prefix("heading").map(str::trim);
    name == "title" || level.is_some_and(|l| l.starts_with(|c: char| c.is_ascii_digit()))
}

/// The names of a Word file's styles by their ids. The ids are in the
/// language of the Word that made them; the names are not.
fn style_names(xml: &str) -> HashMap<String, String> {
    use quick_xml::events::Event;
    let mut names: HashMap<String, String> = HashMap::new();
    let mut parents: Vec<(String, String)> = Vec::new();
    let mut id = String::new();
    let mut reader = quick_xml::Reader::from_str(xml);
    while let Ok(event) = reader.read_event() {
        match event {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                b"w:style" => id = attribute(&e, "w:styleId"),
                b"w:name" => {
                    names.insert(id.clone(), attribute(&e, "w:val").to_lowercase());
                }
                b"w:basedOn" => parents.push((id.clone(), attribute(&e, "w:val"))),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    // Their own style, made from a heading's, is a heading's.
    for (id, parent) in parents {
        if let Some(name) = names.get(&parent).filter(|n| is_heading_style(n)).cloned() {
            names.insert(id, name);
        }
    }
    names
}

/// Where a level of a numbered list starts, and which list it counts with.
type Numbering = HashMap<(String, String), (String, usize)>;

/// The lists of a Word file that count "1. 2. 3.", by list and level. Word
/// works the numbers out as it shows them; they aren't in the text.
fn numbered_lists(xml: &str) -> Numbering {
    use quick_xml::events::Event;
    let mut kinds: Vec<(String, String, usize)> = Vec::new();
    let mut lists: Numbering = HashMap::new();
    let (mut kind, mut level, mut list) = (String::new(), String::new(), String::new());
    let mut start = 1;
    let mut reader = quick_xml::Reader::from_str(xml);
    while let Ok(event) = reader.read_event() {
        match event {
            Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                b"w:abstractNum" => kind = attribute(&e, "w:abstractNumId"),
                b"w:lvl" => {
                    level = attribute(&e, "w:ilvl");
                    start = 1;
                }
                b"w:start" => start = attribute(&e, "w:val").parse().unwrap_or(1),
                b"w:numFmt" if attribute(&e, "w:val") == "decimal" => {
                    kinds.push((kind.clone(), level.clone(), start));
                }
                b"w:num" => list = attribute(&e, "w:numId"),
                b"w:abstractNumId" => {
                    let of = attribute(&e, "w:val");
                    for (_, level, start) in kinds.iter().filter(|k| k.0 == of) {
                        lists.insert((list.clone(), level.clone()), (of.clone(), *start));
                    }
                }
                // Lists of one kind go on counting, unless one starts again.
                b"w:lvlOverride" => level = attribute(&e, "w:ilvl"),
                b"w:startOverride" => {
                    if let Some(at) = lists.get_mut(&(list.clone(), level.clone())) {
                        let start = attribute(&e, "w:val").parse().unwrap_or(1);
                        *at = (format!("only {list}"), start);
                    }
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    lists
}

/// A paragraph of a Word file as it is read.
#[derive(Default)]
struct Paragraph {
    text: String,
    heading: bool,
    letters: usize,
    bold: usize,
    /// A line of the table of contents.
    contents: bool,
    in_table: bool,
    /// Its list, and the level in it.
    list: String,
    level: String,
}

type Archive<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;

/// Far more text than anyone reads aloud; a file that unpacks to more is
/// broken or made to be.
const MOST: u64 = 16 * 1024 * 1024;

/// One file of an Office file, `too_big` when there is more of it than `most`.
fn unpack(archive: &mut Archive, name: &str, most: u64) -> Result<String, String> {
    use std::io::Read;
    let mut xml = Vec::new();
    archive
        .by_name(name)
        .map_err(|e| e.to_string())?
        .take(most + 1)
        .read_to_end(&mut xml)
        .map_err(|e| e.to_string())?;
    if xml.len() as u64 > most {
        return Err("too_big".into());
    }
    String::from_utf8(xml).map_err(|e| e.to_string())
}

/// The text of a Word document, headings marked. Tables read cell by cell.
/// The error is `too_big`, or what is wrong with the file.
pub fn from_docx(bytes: &[u8]) -> Result<String, String> {
    use quick_xml::events::Event;

    let mut archive = Archive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut part = |name: &str| unpack(&mut archive, name, MOST);
    let xml = part("word/document.xml")?;
    // A file without styles still has its text.
    let styles = style_names(&part("word/styles.xml").unwrap_or_default());

    let lists = numbered_lists(&part("word/numbering.xml").unwrap_or_default());

    let mut reader = quick_xml::Reader::from_str(&xml);
    let mut done: Vec<Paragraph> = Vec::new();
    // A text box is paragraphs inside a paragraph.
    let mut open: Vec<Paragraph> = Vec::new();
    let mut in_text = false;
    let mut bold = false;
    let mut tables = 0;
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        match event {
            Event::Start(e) if e.name().as_ref() == b"w:p" => open.push(Paragraph {
                in_table: tables > 0,
                ..Default::default()
            }),
            Event::End(e) if e.name().as_ref() == b"w:p" => done.extend(open.pop()),
            // What was moved away, a text box again for old versions, and how a
            // paragraph looked before a change.
            Event::Start(e)
                if matches!(
                    e.name().as_ref(),
                    b"w:moveFrom" | b"mc:Fallback" | b"w:pPrChange" | b"w:rPrChange"
                ) =>
            {
                reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
            }
            Event::Start(e) if e.name().as_ref() == b"w:tbl" => tables += 1,
            Event::End(e) if e.name().as_ref() == b"w:tbl" => tables -= 1,
            Event::Start(e) if e.name().as_ref() == b"w:r" => bold = false,
            Event::Start(e) if e.name().as_ref() == b"w:t" => in_text = true,
            Event::End(e) if e.name().as_ref() == b"w:t" => in_text = false,
            Event::Start(e) | Event::Empty(e) => {
                let Some(paragraph) = open.last_mut() else {
                    continue;
                };
                match e.name().as_ref() {
                    b"w:pStyle" => {
                        let id = attribute(&e, "w:val");
                        let name = styles.get(&id).cloned();
                        let name = name.unwrap_or_else(|| id.to_lowercase());
                        paragraph.heading |= is_heading_style(&name);
                        paragraph.contents = name.starts_with("toc");
                    }
                    // Level 9 is the text itself.
                    b"w:outlineLvl" => paragraph.heading |= attribute(&e, "w:val") != "9",
                    b"w:b" | b"w:bCs" => {
                        bold = !matches!(attribute(&e, "w:val").as_str(), "0" | "false" | "off");
                    }
                    b"w:numId" => paragraph.list = attribute(&e, "w:val"),
                    b"w:ilvl" => paragraph.level = attribute(&e, "w:val"),
                    b"w:noBreakHyphen" => paragraph.text.push('-'),
                    b"w:tab" => paragraph.text.push(' '),
                    b"w:br" | b"w:cr" => paragraph.text.push('\n'),
                    _ => {}
                }
            }
            Event::Text(t) if in_text => {
                let Some(paragraph) = open.last_mut() else {
                    continue;
                };
                let text = t.decode().map_err(|e| e.to_string())?;
                let letters = text.chars().filter(|c| c.is_alphanumeric()).count();
                paragraph.letters += letters;
                paragraph.bold += if bold { letters } else { 0 };
                paragraph.text.push_str(&text);
            }
            Event::GeneralRef(r) if in_text => {
                let c = character(&r)?;
                if let Some(paragraph) = open.last_mut() {
                    paragraph.text.extend(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    let all_bold = |p: &Paragraph| p.letters > 0 && p.bold == p.letters;
    let styled = done.iter().filter(|p| p.heading).count();
    // Many never use the styles, or only the title's, and make their headings
    // bold.
    let by_bold = styled <= 1 && done.iter().filter(|p| all_bold(p)).count() * 2 <= done.len();
    let mut out: Vec<String> = Vec::new();
    let mut reached: HashMap<(&str, &str), usize> = HashMap::new();
    for p in done.iter().filter(|p| !p.contents) {
        // Two line breaks are an empty line, one is only a space.
        let mut parts = vec![String::new()];
        for line in p.text.split('\n').map(clean) {
            match parts.last_mut() {
                Some(part) if !line.is_empty() => {
                    if !part.is_empty() {
                        part.push(' ');
                    }
                    part.push_str(&line);
                }
                _ => parts.push(String::new()),
            }
        }
        parts.retain(|t| !t.is_empty());
        let place = (p.list.clone(), p.level.clone());
        if let (Some(first), Some((list, start))) = (parts.first_mut(), lists.get(&place)) {
            // A list inside this one starts again.
            reached.retain(|(l, level), _| l != list || *level <= p.level.as_str());
            let n = reached.entry((list, &p.level)).or_insert(*start);
            first.insert_str(0, &format!("{n}. "));
            *n += 1;
        }
        for text in &parts {
            let text = bullet(text).unwrap_or(text);
            let bold = by_bold && !p.in_table && all_bold(p) && !ends_a_thought(text);
            out.push(if (p.heading || bold) && width(text) <= LONGEST_HEADING {
                format!("# {text}")
            } else {
                text.to_string()
            });
        }
    }
    let text = out.join("\n\n");
    Ok(if out.iter().any(|p| marked(p)) {
        text
    } else {
        from_text(&text)
    })
}

/// All the files of a presentation that are read, together.
const MOST_IN_ALL: u64 = 64 * 1024 * 1024;
/// Each one is a file or three to open, however little is in it.
const MOST_SLIDES: usize = 5000;
/// Of a slide nothing is said about: enough to know it by.
const LONGEST_NOTE: usize = 100;

/// A file one of a presentation's files points to: by which id, what it is
/// to it ("slide", "notesSlide"), and its name.
struct Link {
    id: String,
    kind: String,
    name: String,
}

/// A presentation as it is read.
struct Deck<'a> {
    archive: Archive<'a>,
    /// Its files by their `same_name`.
    files: HashMap<String, usize>,
    left: u64,
}

impl<'a> Deck<'a> {
    fn open(bytes: &'a [u8]) -> Result<Self, String> {
        let archive = Archive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let files = archive.file_names().map(same_name);
        Ok(Self {
            files: files.enumerate().map(|(i, name)| (name, i)).collect(),
            left: MOST_IN_ALL,
            archive,
        })
    }

    /// A file's name as the archive has it.
    fn find(&self, name: &str) -> Option<String> {
        let found = self.archive.index_for_name(name);
        let found = found.or_else(|| self.files.get(&same_name(name)).copied())?;
        self.archive.name_for_index(found).map(str::to_string)
    }

    fn part(&mut self, name: &str) -> Result<String, String> {
        if self.left == 0 {
            return Err("too_big".into());
        }
        let name = self.find(name).ok_or("a file is missing")?;
        let xml = unpack(&mut self.archive, &name, MOST.min(self.left))?;
        // Opening one takes time too, however little is in it.
        self.left = self.left.saturating_sub(xml.len() as u64 + 500);
        Ok(xml)
    }

    /// Where a file points to, none for one that points nowhere. An empty
    /// name is the presentation as a whole.
    fn links(&mut self, name: &str) -> Result<Vec<Link>, String> {
        use quick_xml::events::Event;
        let (folder, file) = name.rsplit_once('/').unwrap_or(("", name));
        let name = path_from(folder, &format!("_rels/{file}.rels"));
        let mut links = Vec::new();
        // Quietly without notes, if it were only written another way.
        if self.find(&name).is_none() {
            return Ok(links);
        }
        let xml = self.part(&name)?;
        let mut reader = quick_xml::Reader::from_str(&xml);
        loop {
            match reader.read_event().map_err(|e| e.to_string())? {
                Event::Start(e) | Event::Empty(e)
                    if e.local_name().as_ref() == b"Relationship"
                        && attribute(&e, "TargetMode") != "External" =>
                {
                    let kind = attribute(&e, "Type");
                    let to = attribute(&e, "Target");
                    let to = quick_xml::escape::unescape(&to).unwrap_or((&to).into());
                    links.push(Link {
                        id: attribute(&e, "Id"),
                        // The same names under two addresses, by the edition
                        // of the format.
                        kind: kind.rsplit('/').next().unwrap_or_default().into(),
                        name: path_from(folder, &to.trim().replace('\\', "/")),
                    });
                }
                Event::Eof => return Ok(links),
                _ => {}
            }
        }
    }
}

/// What all the ways to write a file's name have in common: capitals don't
/// count, "%20" is a space, and some write "ppt\\slides".
fn same_name(name: &str) -> String {
    let mut out = Vec::with_capacity(name.len());
    let mut rest = name.as_bytes();
    while let [first, after @ ..] = rest {
        let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
        let code = match rest {
            [b'%', a, b, ..] => hex(*a).zip(hex(*b)).map(|(a, b)| a * 16 + b),
            _ => None,
        };
        out.push(code.unwrap_or(*first));
        rest = if code.is_some() { &rest[3..] } else { after };
    }
    let name = String::from_utf8_lossy(&out).replace('\\', "/");
    name.trim_start_matches('/').to_lowercase()
}

/// "../notesSlides/notesSlide1.xml" as it is meant in a folder.
fn path_from(folder: &str, to: &str) -> String {
    let from = if to.starts_with('/') { "" } else { folder };
    let mut path: Vec<&str> = Vec::new();
    for step in from.split('/').chain(to.split('/')) {
        match step {
            "" | "." => {}
            ".." => {
                path.pop();
            }
            _ => path.push(step),
        }
    }
    path.join("/")
}

/// The ids of the slides, in the order they are shown. A document or a
/// spreadsheet by the name of a presentation is an error, not an empty one.
fn slides_in_order(xml: &str) -> Result<Vec<String>, String> {
    use quick_xml::events::Event;
    let mut ids = Vec::new();
    let mut presentation = false;
    let mut reader = quick_xml::Reader::from_str(xml);
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == b"presentation" => {
                presentation = true;
            }
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == b"sldId" => {
                // `r:id`; its own `id` is a number, and all that the list of
                // sections has.
                let link = e
                    .attributes()
                    .with_checks(false)
                    .flatten()
                    .find(|a| a.key.prefix().is_some() && a.key.local_name().as_ref() == b"id");
                ids.extend(link.map(|a| String::from_utf8_lossy(&a.value).into_owned()));
            }
            Event::Eof if presentation => return Ok(ids),
            Event::Eof => return Err("not a presentation".into()),
            _ => {}
        }
    }
}

/// The paragraphs of a slide or of its notes, each with the kind of the
/// placeholder it is in: "title", "body", or nothing.
#[derive(Default)]
struct Slide {
    hidden: bool,
    paragraphs: Vec<(String, String)>,
}

/// How the file is wrapped is nothing; what ends a line in it does.
fn one_line(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().map(|c| match c {
        '\n' | '\r' => ' ',
        '\u{2028}' | '\u{2029}' => '\n',
        c => c,
    })
}

fn read_slide(xml: &str) -> Result<Slide, String> {
    use quick_xml::events::Event;
    let mut slide = Slide::default();
    let mut kind = String::new();
    let mut unseen = false;
    // The groups it is in, whether each is hidden, and if a shape has begun.
    let mut groups: Vec<bool> = Vec::new();
    let mut in_shape = false;
    let mut text = String::new();
    let mut in_text = false;
    let mut level = 0;
    // The paragraph's kind of number with where that starts, and how far the
    // list of each level is.
    let mut number: Option<(String, usize)> = None;
    let mut reached: Vec<Option<((String, usize), usize)>> = Vec::new();
    let no = |e: &quick_xml::events::BytesStart, name: &str, no: &[&str]| {
        no.contains(&attribute(e, name).as_str())
    };
    let wrong = |e: quick_xml::encoding::EncodingError| e.to_string();
    let mut reader = quick_xml::Reader::from_str(xml);
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        match event {
            // The number of the slide and today's date, and a shape again for
            // old versions.
            Event::Start(e)
                if match e.local_name().as_ref() {
                    b"fld" => {
                        let field = attribute(&e, "type");
                        field.starts_with("slidenum") || field.starts_with("datetime")
                    }
                    name => name == b"Fallback",
                } =>
            {
                reader.read_to_end(e.name()).map_err(|e| e.to_string())?;
            }
            // Not the empty ones, which have no end to be over at.
            Event::Start(e) if e.local_name().as_ref() == b"t" => in_text = true,
            Event::Start(e) if e.local_name().as_ref() == b"grpSp" => {
                groups.push(groups.last() == Some(&true));
                in_shape = false;
            }
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                b"sld" => slide.hidden = no(&e, "show", &["0", "false"]),
                b"sp" | b"graphicFrame" | b"cxnSp" | b"pic" => {
                    kind.clear();
                    unseen = groups.last() == Some(&true);
                    in_shape = true;
                }
                // Each cell of a table and each point of SmartArt has its own
                // lists.
                b"txBody" | b"pt" => reached.clear(),
                b"cNvPr" if no(&e, "hidden", &["1", "true"]) => {
                    unseen = true;
                    if let Some(group) = groups.last_mut().filter(|_| !in_shape) {
                        *group = true;
                    }
                }
                b"ph" => kind = attribute(&e, "type"),
                b"p" => {
                    text.clear();
                    level = 0;
                    number = None;
                }
                b"pPr" => level = attribute(&e, "lvl").parse().unwrap_or(0).min(8),
                b"buAutoNum" => {
                    let like = attribute(&e, "type");
                    let start = attribute(&e, "startAt").parse().unwrap_or(1);
                    // "arabic1Minus" counts in Arabic letters.
                    let digits = like.starts_with("arabic") && !like.ends_with("Minus");
                    number = digits.then_some((like, start));
                }
                b"br" => text.push('\n'),
                _ => {}
            },
            Event::Text(t) if in_text => text.extend(one_line(&t.decode().map_err(wrong)?)),
            Event::CData(t) if in_text => text.extend(one_line(&t.decode().map_err(wrong)?)),
            Event::GeneralRef(r) if in_text => text.extend(character(&r)?),
            Event::End(e) => match e.local_name().as_ref() {
                b"t" => in_text = false,
                b"grpSp" => {
                    groups.pop();
                }
                b"p" if !unseen => {
                    // A line stays a line; an empty one ends the paragraph.
                    let mut parts = vec![String::new()];
                    for line in text.split('\n').map(clean) {
                        let line = bullet(&line).unwrap_or(&line);
                        match parts.last_mut() {
                            Some(part) if !line.is_empty() => {
                                if !part.is_empty() {
                                    part.push('\n');
                                }
                                part.push_str(line);
                            }
                            _ => parts.push(String::new()),
                        }
                    }
                    parts.retain(|p| !p.is_empty());
                    let Some(first) = parts.first_mut() else {
                        continue;
                    };
                    // A list inside this one starts again.
                    reached.resize(level + 1, None);
                    let before = reached[level].take();
                    if let Some(like) = number.take() {
                        let n = match before {
                            Some((same, n)) if same == like => n.saturating_add(1),
                            _ => like.1,
                        };
                        first.insert_str(0, &format!("{n}. "));
                        reached[level] = Some((like, n));
                    }
                    let parts = parts.into_iter().map(|p| (kind.clone(), p));
                    slide.paragraphs.extend(parts);
                }
                _ => {}
            },
            Event::Eof => return Ok(slide),
            _ => {}
        }
    }
}

/// What is on a slide, as a [note to self] on one line.
fn note_of(paragraphs: &[String]) -> Option<String> {
    let text = paragraphs.join(" · ").replace('\n', " ");
    let text = text.replace('[', "(").replace(']', ")");
    // "[!" would be a direction for how to say it.
    let text = text.trim_start_matches(['!', ' ']);
    if text.is_empty() {
        return None;
    }
    let Some((end, _)) = text.char_indices().nth(LONGEST_NOTE) else {
        return Some(format!("[{text}]"));
    };
    let end = text[..end]
        .rfind(' ')
        .filter(|i| *i > end / 2)
        .unwrap_or(end);
    let text = text[..end].trim_end_matches([' ', '·', ',', '،', ';', ':']);
    Some(format!("[{text}…]"))
}

/// The speaker notes of a presentation, a part for each slide that is shown.
/// What a slide without notes says is a [note]; when none has notes, the text
/// of the slides is the script. The errors are those of `from_docx`.
pub fn from_pptx(bytes: &[u8]) -> Result<String, String> {
    let mut deck = Deck::open(bytes)?;
    let main = deck.links("")?;
    let main = main
        .into_iter()
        .find(|l| l.kind == "officeDocument")
        .map_or_else(|| "ppt/presentation.xml".to_string(), |l| l.name);
    let order = slides_in_order(&deck.part(&main)?)?;
    if order.len() > MOST_SLIDES {
        return Err("too_big".into());
    }
    let links = deck.links(&main)?.into_iter();
    let slides: HashMap<String, String> = links
        .filter(|l| l.kind == "slide")
        .map(|l| (l.id, l.name))
        .collect();

    let mut parts = Vec::new();
    for (i, id) in order.iter().enumerate() {
        let name = slides.get(id).ok_or("a slide is missing")?;
        let slide = read_slide(&deck.part(name)?)?;
        if slide.hidden {
            continue;
        }
        let mut title: Vec<String> = Vec::new();
        let mut text: Vec<String> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        for (kind, paragraph) in slide.paragraphs {
            match kind.as_str() {
                "title" | "ctrTitle" => title.push(paragraph.replace('\n', " ")),
                "sldNum" | "dt" | "ftr" | "hdr" => {}
                _ => text.push(paragraph),
            }
        }
        for link in deck.links(name)? {
            let kind = link.kind.as_str();
            if !matches!(kind, "notesSlide" | "diagramData") {
                continue;
            }
            let more = read_slide(&deck.part(&link.name)?)?.paragraphs.into_iter();
            if kind == "notesSlide" {
                notes.extend(more.filter(|p| p.0 == "body").map(|p| p.1));
            } else {
                // SmartArt keeps its words in a file of its own.
                text.extend(more.map(|p| p.1));
            }
        }
        if !(title.is_empty() && text.is_empty() && notes.is_empty()) {
            // Hidden slides count, as they do in the number on a slide.
            let title = match title.join(" ") {
                none if none.is_empty() => (i + 1).to_string(),
                title => title,
            };
            parts.push((title, text, notes));
        }
    }

    let spoken = parts.iter().any(|(_, _, notes)| !notes.is_empty());
    let mut out = Vec::new();
    for (title, text, notes) in parts {
        out.push(format!("# {title}"));
        if !spoken {
            out.extend(text);
        } else if notes.is_empty() {
            out.extend(note_of(&text));
        } else {
            out.extend(notes);
        }
    }
    Ok(out.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, size: f32, gap: bool) -> DocLine {
        DocLine {
            text: text.into(),
            size,
            gap,
        }
    }

    #[test]
    fn a_pdf_loses_its_page_furniture_and_gets_its_paragraphs_back() {
        let page = |n: usize, body: Vec<DocLine>| {
            let mut p = vec![line("Annual report 2026", 9.0, false)];
            p.extend(body);
            p.push(line(&format!("Page {n} of 3"), 9.0, true));
            p
        };
        let text = organize(vec![
            page(
                1,
                vec![
                    line("Where we started", 20.0, true),
                    line(
                        "The ﬁrst year was slow, and we spent most of it on infor-",
                        11.0,
                        true,
                    ),
                    line(
                        "mation nobody had asked us for in the first place, which",
                        11.0,
                        false,
                    ),
                ],
            ),
            page(
                2,
                vec![
                    line("took until the summer.", 11.0, false),
                    line(
                        "Then things changed and we wrote to every customer we had",
                        11.0,
                        true,
                    ),
                    line("ever lost.", 11.0, false),
                ],
            ),
            page(
                3,
                vec![
                    line("What comes next", 20.0, true),
                    line("More of it.", 11.0, true),
                ],
            ),
        ]);
        assert_eq!(
            text,
            "# Where we started\n\nThe first year was slow, and we spent most of it on \
             information nobody had asked us for in the first place, which took until the \
             summer.\n\nThen things changed and we wrote to every customer we had ever \
             lost.\n\n# What comes next\n\nMore of it."
        );
    }

    #[test]
    fn pasted_notes_get_sections() {
        let text = from_text(
            "Opening\n\nThank everyone for coming, and say why today matters.\n\n\
             • Mention the launch\n• Mention the team\n\nCLOSING\nAsk for questions.",
        );
        assert_eq!(
            text,
            "# Opening\n\nThank everyone for coming, and say why today matters.\n\n\
             Mention the launch\n\nMention the team\n\n# CLOSING\n\nAsk for questions."
        );
    }

    #[test]
    fn organizing_twice_changes_nothing() {
        let once = from_text("Opening\n\nThank everyone for coming, and say why.\n\nThen go on.");
        assert_eq!(from_text(&once), once);
    }

    #[test]
    fn a_year_or_a_sentence_is_not_a_page_number() {
        assert!(page_numbers("- 12 -").is_some());
        assert!(page_numbers("Page 3 of 9").is_some());
        assert!(page_numbers("In 2026").is_none());
        assert!(page_numbers("Three of us").is_none());
    }

    #[test]
    fn arabic_paragraphs_join() {
        let text = from_text("مقدمة\n\nأهلا بكم في هذه المحاضرة عن تاريخ المدينة القديمة.");
        assert!(text.starts_with("# مقدمة\n\n"));
    }

    #[test]
    fn a_word_file_keeps_its_headings() {
        use std::io::Write;
        let xml = r#"<w:document xmlns:w="w"><w:body>
            <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Q&amp;A</w:t></w:r></w:p>
            <w:p><w:r><w:t xml:space="preserve">Take </w:t></w:r><w:r><w:t>questions.</w:t></w:r></w:p>
            </w:body></w:document>"#;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file::<_, ()>("word/document.xml", Default::default())
            .unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
        let bytes = zip.finish().unwrap().into_inner();
        assert_eq!(from_docx(&bytes).unwrap(), "# Q&A\n\nTake questions.");
        assert!(from_docx(b"not a zip").is_err());
    }

    fn lines(texts: &[&str]) -> Vec<DocLine> {
        texts.iter().map(|t| line(t, 11.0, false)).collect()
    }

    #[test]
    fn a_page_reference_inside_a_sentence_is_not_a_running_header() {
        let mut pages = (1..=3)
            .map(|n| {
                vec![
                    line(&format!("Report, page {n}"), 11.0, false),
                    line(&format!("First column of page {n} has line 0."), 11.0, true),
                    line(&format!("On page {n} we sold 30."), 11.0, false),
                    line(&n.to_string(), 11.0, true),
                ]
            })
            .collect::<Vec<_>>();
        drop_page_furniture(&mut pages, 11.0);
        for page in pages {
            assert_eq!(page.len(), 2);
            assert!(page[0].text.starts_with("First column"));
            assert!(page[1].text.starts_with("On page"));
        }
    }

    #[test]
    fn a_running_header_goes_and_a_title_with_its_words_stays() {
        let page = |title: &str, n: usize| {
            vec![
                line("The Harbour", 8.0, false),
                line(title, 20.0, true),
                line(
                    &format!("Part {n} says something of its own here."),
                    11.0,
                    true,
                ),
                line(&n.to_string(), 8.0, true),
            ]
        };
        let mut pages: Vec<_> = (1..=3).map(|n| page(&format!("Step {n}"), n)).collect();
        pages.insert(0, vec![line("The Harbour", 30.0, false)]);
        assert_eq!(
            organize(pages),
            "# The Harbour\n\n# Step 1\n\nPart 1 says something of its own here.\n\n\
             # Step 2\n\nPart 2 says something of its own here.\n\n\
             # Step 3\n\nPart 3 says something of its own here."
        );
    }

    #[test]
    fn a_book_names_itself_on_every_other_page() {
        let pages = [
            (41, "The boats went out"),
            (42, "again and again,"),
            (43, "until the"),
            (44, "storm came."),
        ]
        .map(|(n, text)| {
            let name = if n % 2 == 0 { "The Harbour" } else { "Storms" };
            vec![
                line(&format!("{name} {n}"), 8.0, false),
                line(text, 11.0, true),
            ]
        });
        assert_eq!(
            organize(pages.into()),
            "The boats went out again and again, until the storm came."
        );
    }

    #[test]
    fn a_number_that_does_not_count_the_pages_is_text() {
        let slide = |text: &str, n: &str| vec![line(text, 24.0, false), line(n, 10.0, true)];
        let text = organize(vec![
            slide("Parcels that arrived on the day we said.", "1"),
            vec![line("96%", 40.0, false), line("2", 10.0, true)],
            slide("We want more than that, and here is how.", "3"),
        ]);
        assert!(text.contains("\n\n# 96%\n\n"), "{text}");
        assert!(!text.contains('3'));
    }

    #[test]
    fn a_line_that_had_room_for_more_was_ended_on_purpose() {
        let talk = "Anna Reid 00:00:04\nRight, shall we start? I think everybody is here but \
                    Tom.\n\nBen Cole 00:00:11\nTom said he would be ten minutes late, so let us \
                    go.";
        let text = from_text(talk);
        assert_eq!(text.split("\n\n").count(), 4, "{text}");
        assert!(text.contains("Ben Cole 00:00:11\n\nTom said"));
    }

    #[test]
    fn a_list_without_bullets_is_not_headings() {
        let list = "I ask for three things tonight.\n\nYour name on the petition\n\nOne hour of \
                    your time each month, once we open\n\nA book you loved\n\nNone of this is \
                    difficult.";
        assert_eq!(from_text(list), list);
    }

    #[test]
    fn a_word_keeps_its_own_hyphen() {
        let text = "The plan is a well-known one. It is self-\ncontained and well-\nknown, from \
                    1914-\n1918, by the Anglo-\nSaxon and the pre-\nand post-war infor\u{AD}\n\
                    mation office.";
        assert_eq!(
            organize(vec![lines(&text.split('\n').collect::<Vec<_>>())]),
            "The plan is a well-known one. It is self-contained and well-known, from 1914-1918, \
             by the Anglo-Saxon and the pre- and post-war information office."
        );
    }

    #[test]
    fn chinese_lines_join_without_a_space() {
        assert_eq!(
            organize(vec![lines(&[
                "各位晚上好，感谢大家在这样的雨夜",
                "来到这里。"
            ])]),
            "各位晚上好，感谢大家在这样的雨夜来到这里。"
        );
    }

    #[test]
    fn markdown_loses_its_marks() {
        let text = from_text(
            "Release talk\n============\n\nSome **bold** claims, `code` and [our \
             site](https://example.com). Then [pause].\n\n**Next steps**\n\n- [ ] First change\n\n\
             > Quoted words.\n\n| Name | Score |\n|------|-------|\n| Ann | 12 |\n\n---\n\nThe end.",
        );
        assert_eq!(
            text,
            "# Release talk\n\nSome bold claims, code and our site. Then [pause].\n\n\
             # Next steps\n\nFirst change\n\nQuoted words.\n\nName | Score\n\nAnn | 12\n\nThe end."
        );
        assert_eq!(from_text(&text), text);
        assert_eq!(from_text("Set `x' or `y' first."), "Set `x' or `y' first.");
    }

    #[test]
    fn a_list_stays_a_list_the_second_time() {
        for text in [
            "Bring these.\n• A torch\n\nThen we go, all of us, at six.",
            "• A torch\n• A coat\n\nThen we go, all of us, at six.",
        ] {
            let once = from_text(text);
            assert_eq!(from_text(&once), once);
        }
    }

    #[test]
    fn marks_inside_marks_without_end_are_still_only_marks() {
        for bullets in ["- ", "• ", "* [ ] "] {
            let text = format!("{}Bring a torch.", bullets.repeat(300_000));
            assert_eq!(from_text(&text), "Bring a torch.");
            assert_eq!(organize(vec![lines(&[&text])]), "Bring a torch.");
        }
        assert_eq!(from_text("> - > - Bring a torch."), "Bring a torch.");
        let text = format!("{}Bring a torch.", "> - ".repeat(300_000));
        assert!(from_text(&text).ends_with("Bring a torch."));
        assert!(organize(vec![lines(&[&text])]).ends_with("Bring a torch."));
    }

    #[test]
    fn shouted_small_print_is_not_headings() {
        let text = from_text(
            "THIS SOFTWARE IS PROVIDED AS IT IS AND\nWITHOUT A WARRANTY OF ANY KIND, AND THE\n\
             AUTHORS ARE NOT LIABLE FOR ANY CLAIM OR\nDAMAGE.",
        );
        assert!(!text.contains('#'), "{text}");
    }

    #[test]
    fn a_table_of_contents_is_left_out() {
        let text =
            from_text("Contents\nMotivation . . . . . . . 3\nMethod ........ 12\n\nIt starts.");
        assert_eq!(text, "# Contents\n\nIt starts.");
    }

    fn docx(parts: &[(&str, &str)]) -> Vec<u8> {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, xml) in parts {
            zip.start_file::<_, ()>(*name, Default::default()).unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn word(body: &str, others: &[(&str, &str)]) -> String {
        let xml = format!("<w:document><w:body>{body}</w:body></w:document>");
        let mut parts = vec![("word/document.xml", xml.as_str())];
        parts.extend(others);
        from_docx(&docx(&parts)).unwrap()
    }

    #[test]
    fn a_word_file_from_another_language_keeps_its_headings() {
        let styles = r#"<w:styles><w:style w:styleId="berschrift1"><w:name w:val="heading 1"/></w:style>
            <w:style w:styleId="Eigen"><w:name w:val="Rubrik"/><w:basedOn w:val="berschrift1"/></w:style>
            <w:style w:styleId="Verzeichnis1"><w:name w:val="toc 1"/></w:style></w:styles>"#;
        let p = |style: &str, text: &str| {
            format!(
                r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
            )
        };
        let body = [
            p("Verzeichnis1", "Anfang 3"),
            p("berschrift1", "Anfang"),
            r#"<w:p><w:pPr><w:outlineLvl w:val="9"/></w:pPr><w:r><w:t>Guten Abend.</w:t></w:r></w:p>"#.into(),
            p("Eigen", "Schluss"),
            p("", "Danke."),
        ];
        assert_eq!(
            word(&body.concat(), &[("word/styles.xml", styles)]),
            "# Anfang\n\nGuten Abend.\n\n# Schluss\n\nDanke."
        );
    }

    #[test]
    fn bold_lines_are_headings_in_a_word_file_without_styles() {
        let p = |props: &str, text: &str| {
            format!("<w:p><w:r><w:rPr>{props}</w:rPr><w:t>{text}</w:t></w:r></w:p>")
        };
        let body = [
            p("<w:b/>", "Why now"),
            p("", "Because nobody else will."),
            p("<w:b/>", "This matters most of all."),
            p(r#"<w:b w:val="0"/>"#, "Not bold"),
        ];
        assert_eq!(
            word(&body.concat(), &[]),
            "# Why now\n\nBecause nobody else will.\n\nThis matters most of all.\n\nNot bold"
        );
    }

    #[test]
    fn a_changed_word_file_reads_as_it_is_now() {
        let body = r#"<w:p><w:pPr><w:pPrChange><w:pPr><w:pStyle w:val="Heading1"/></w:pPr></w:pPrChange></w:pPr>
            <w:r><w:t xml:space="preserve">We spent </w:t></w:r><w:del><w:r><w:delText>nine</w:delText></w:r></w:del>
            <w:ins><w:r><w:t>four</w:t></w:r></w:ins><w:moveFrom><w:r><w:t>gone</w:t></w:r></w:moveFrom>
            <w:r><w:t xml:space="preserve"> on a no</w:t><w:noBreakHyphen/><w:t>frills box.</w:t></w:r></w:p>
            <w:p><w:r><w:t>Around</w:t></w:r><w:r><mc:AlternateContent><mc:Choice><w:p><w:r><w:t>Inside.</w:t></w:r></w:p></mc:Choice>
            <mc:Fallback><w:p><w:r><w:t>Inside.</w:t></w:r></w:p></mc:Fallback></mc:AlternateContent></w:r>
            <w:r><w:t xml:space="preserve"> it.</w:t><w:br/><w:br/><w:t>And after.</w:t></w:r></w:p>"#;
        assert_eq!(
            word(body, &[]),
            "We spent four on a no-frills box.\n\nInside.\n\nAround it.\n\nAnd after."
        );
    }

    #[test]
    fn a_word_list_keeps_its_numbers() {
        let numbering = r#"<w:numbering><w:abstractNum w:abstractNumId="4">
            <w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/></w:lvl>
            <w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum>
            <w:abstractNum w:abstractNumId="5"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
            <w:num w:numId="1"><w:abstractNumId w:val="4"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="5"/></w:num>
            <w:num w:numId="3"><w:abstractNumId w:val="4"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="1"/></w:lvlOverride></w:num></w:numbering>"#;
        let body: String = [
            ("1", "0", "Open."),
            ("1", "1", "Left."),
            ("1", "1", "Right."),
            ("1", "0", "Close."),
            ("1", "1", "Left."),
            ("2", "0", "Bullet."),
            ("3", "0", "Again."),
        ]
        .iter()
        .map(|(list, level, text)| {
            format!(
                r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{list}"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
            )
        })
        .collect();
        assert_eq!(
            word(&body, &[("word/numbering.xml", numbering)]),
            "1. Open.\n\n1. Left.\n\n2. Right.\n\n2. Close.\n\n1. Left.\n\nBullet.\n\n1. Again."
        );
    }

    #[test]
    fn a_word_file_that_unpacks_to_too_much_is_refused() {
        // Cut in the middle of a letter it is still too big, not broken.
        let xml = "é".repeat(9 * 1024 * 1024);
        let bytes = docx(&[("word/document.xml", &xml)]);
        assert!(bytes.len() < 1024 * 1024);
        assert_eq!(from_docx(&bytes).unwrap_err(), "too_big");
    }

    /// A presentation of slides, each its shapes and its notes, in the order
    /// they are shown. The files are numbered the other way around.
    fn pptx(slides: &[(&str, Option<&str>)]) -> Vec<u8> {
        let mut parts: Vec<(String, String)> = Vec::new();
        let (mut ids, mut links) = (String::new(), String::new());
        for (i, (shapes, notes)) in slides.iter().enumerate() {
            let n = slides.len() - i;
            ids += &format!(r#"<p:sldId id="{}" r:id="rId{n}"/>"#, 255 + n);
            links += &format!(
                r#"<Relationship Id="rId{n}" Type="x/slide" Target="slides/slide{n}.xml"/>"#
            );
            let hidden = if shapes.contains("Hidden") { "0" } else { "1" };
            parts.push((
                format!("ppt/slides/slide{n}.xml"),
                format!(r#"<p:sld show="{hidden}">{shapes}</p:sld>"#),
            ));
            if let Some(notes) = notes {
                parts.push((
                    format!("ppt/slides/_rels/slide{n}.xml.rels"),
                    format!(
                        r#"<Relationships><Relationship Id="rId1" Type="x/notesSlide" Target="../notesSlides/notesSlide{n}.xml"/></Relationships>"#
                    ),
                ));
                parts.push((
                    format!("ppt/notesSlides/notesSlide{n}.xml"),
                    format!("<p:notes>{notes}</p:notes>"),
                ));
            }
        }
        // The list of sections has the ids too, and not in this order.
        let sections = r#"<p14:sldIdLst><p14:sldId id="256"/></p14:sldIdLst>"#;
        parts.push((
            "ppt/presentation.xml".into(),
            format!("<p:presentation><p:sldIdLst>{ids}</p:sldIdLst>{sections}</p:presentation>"),
        ));
        parts.push((
            "ppt/_rels/presentation.xml.rels".into(),
            format!("<Relationships>{links}</Relationships>"),
        ));
        let parts: Vec<_> = parts
            .iter()
            .map(|(n, x)| (n.as_str(), x.as_str()))
            .collect();
        docx(&parts)
    }

    fn shape(place: &str, paragraphs: &[&str]) -> String {
        let text: String = paragraphs
            .iter()
            .map(|p| match p.strip_prefix('<') {
                Some(_) => format!("<a:p>{p}</a:p>"),
                None => format!("<a:p><a:r><a:t>{p}</a:t></a:r><a:endParaRPr/></a:p>"),
            })
            .collect();
        format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="2"/><p:nvPr>{place}</p:nvPr></p:nvSpPr><p:txBody>{text}</p:txBody></p:sp>"#
        )
    }

    const TITLE: &str = r#"<p:ph type="title"/>"#;
    const BODY: &str = r#"<p:ph type="body" idx="1"/>"#;

    #[test]
    fn a_presentation_is_its_notes_in_the_order_of_its_slides() {
        let number = r#"<a:fld type="slidenum"><a:t>7</a:t></a:fld>"#;
        let furniture = [
            shape(r#"<p:ph type="sldImg"/>"#, &[]),
            shape(r#"<p:ph type="sldNum" idx="5"/>"#, &[number]),
            shape(r#"<p:ph type="dt" idx="1"/>"#, &["31 December"]),
        ]
        .concat();
        let first = shape(
            BODY,
            &[
                "Good evening.",
                "",
                " ",
                "• Q&amp;A is &#8220;later&#8221;.",
            ],
        );
        let first = furniture.clone() + &first;
        let arabic = shape(
            r#"<p:ph idx="1" type="body"/>"#,
            &[
                r#"<a:pPr rtl="1"/><a:r><a:t>أهلا </a:t></a:r><a:r><a:t>بكم.</a:t></a:r><a:br/><a:r><a:t>شكرا.</a:t></a:r>"#,
            ],
        );
        let empty = furniture + &shape(BODY, &[""]);
        let on_slide = shape(TITLE, &[""])
            + &shape("", &["[Draft] sales", "Up 12 %"])
            + &shape(r#"<p:ph type="ftr"/>"#, &["Confidential"]);
        let bytes = pptx(&[
            (
                &shape(r#"<p:ph type="ctrTitle"/>"#, &["The", "Harbour"]),
                Some(&first),
            ),
            (&shape(TITLE, &["Hidden"]), Some(&first)),
            (&on_slide, Some(&empty)),
            (&shape(TITLE, &["مقدمة"]), Some(&arabic)),
            ("", None),
        ]);
        assert_eq!(
            from_pptx(&bytes).unwrap(),
            "# The Harbour\n\nGood evening.\n\nQ&A is “later”.\n\n\
             # 3\n\n[(Draft) sales · Up 12 %]\n\n# مقدمة\n\nأهلا بكم.\nشكرا."
        );
    }

    #[test]
    fn a_presentation_without_notes_is_what_its_slides_say() {
        let point = |level: &str, text: &str| {
            format!(
                r#"<a:pPr lvl="{level}"><a:buAutoNum type="arabicPeriod"/></a:pPr><a:r><a:t>{text}</a:t></a:r>"#
            )
        };
        let points = [
            point("0", "Open."),
            point("1", "Left."),
            point("1", "Right."),
            point("0", ""),
            point("0", "Close."),
            point("1", "Left."),
        ];
        let points: Vec<&str> = points.iter().map(String::as_str).collect();
        let table =
            "<p:graphicFrame><a:tc><a:p><a:r><a:t>2026</a:t></a:r></a:p></a:tc></p:graphicFrame>";
        let bytes = pptx(&[(
            &(shape("", &points) + table + &shape(TITLE, &["Doors"])),
            Some(&shape(BODY, &[""])),
        )]);
        assert_eq!(
            from_pptx(&bytes).unwrap(),
            "# Doors\n\n1. Open.\n\n1. Left.\n\n2. Right.\n\n2. Close.\n\n1. Left.\n\n2026"
        );
        assert_eq!(from_pptx(&pptx(&[("", None)])).unwrap(), "");
    }

    #[test]
    fn a_slide_as_a_note_is_one_short_line_that_is_not_a_direction() {
        let note = |text: &str| note_of(&[text.to_string()]);
        assert_eq!(note("! Look ]here["), Some("[Look )here(]".into()));
        assert_eq!(note("!!"), None);
        let long = note(&"word ".repeat(200)).unwrap();
        assert!(long.ends_with("word…]") && width(&long) <= LONGEST_NOTE + 3);
        let long = note(&"各".repeat(200)).unwrap();
        assert_eq!(width(&long), LONGEST_NOTE + 3);
    }

    #[test]
    fn where_a_presentation_points_to_is_found_however_it_is_written() {
        let up = path_from("ppt/slides", "../notesSlides/n1.xml");
        assert_eq!(up, "ppt/notesSlides/n1.xml");
        assert_eq!(path_from("ppt/slides", "/ppt/n1.xml"), "ppt/n1.xml");
        assert_eq!(path_from("ppt", "../../../x.xml"), "x.xml");

        // Another name for the presentation, whole paths, SmartArt.
        let bytes = docx(&[
            (
                "_rels/.rels",
                r#"<Relationships><Relationship Id="a" Type="x/officeDocument" Target="/deck/main.xml"/></Relationships>"#,
            ),
            (
                "deck/main.xml",
                r#"<presentation><sldId id="256" rel:id="b"/></presentation>"#,
            ),
            (
                "deck/_rels/main.xml.rels",
                r#"<Relationships><Relationship Id="b" Type="y/slide" Target="/deck/one.xml"/></Relationships>"#,
            ),
            ("deck/one.xml", "<sld/>"),
            (
                "deck/_rels/one.xml.rels",
                r#"<Relationships><Relationship Id="c" Type="x/diagramData" Target="art.xml"/>
                <Relationship Id="d" Type="x/notesSlide" Target="https://example.com" TargetMode="External"/></Relationships>"#,
            ),
            (
                "deck/art.xml",
                "<dgm:pt><dgm:t><a:p><a:r><a:t>Plan</a:t></a:r></a:p></dgm:t></dgm:pt>",
            ),
        ]);
        assert_eq!(from_pptx(&bytes).unwrap(), "# 1\n\nPlan");
    }

    #[test]
    fn a_presentation_that_is_broken_or_too_much_is_refused() {
        assert!(from_pptx(b"not a zip").is_err());
        let whole = pptx(&[(&shape(TITLE, &["Doors"]), Some(&shape(BODY, &["Hello."])))]);
        assert!((0..whole.len()).all(|end| from_pptx(&whole[..end]).is_err()));
        // A Word file by another name is not a presentation without words.
        let main = r#"<Relationships><Relationship Type="x/officeDocument" Target="word/document.xml"/></Relationships>"#;
        let text = "<w:document><w:p><w:r><w:t>Hello.</w:t></w:r></w:p></w:document>";
        let bytes = docx(&[("_rels/.rels", main), ("word/document.xml", text)]);
        assert_eq!(from_pptx(&bytes).unwrap_err(), "not a presentation");
        // A slide it says it has and hasn't is not left out quietly.
        let all = |ids: &str| format!("<p:presentation>{ids}</p:presentation>");
        let one = all(r#"<p:sldId r:id="rId1"/>"#);
        let bytes = docx(&[("ppt/presentation.xml", &one)]);
        assert_ne!(from_pptx(&bytes).unwrap_err(), "too_big");
        let ids = all(&r#"<p:sldId r:id="rId1"/>"#.repeat(MOST_SLIDES + 1));
        let bytes = docx(&[("ppt/presentation.xml", &ids)]);
        assert_eq!(from_pptx(&bytes).unwrap_err(), "too_big");
        // One by one they are not too big, but together.
        let much = " ".repeat(MOST as usize - 100);
        let bytes = pptx(&[(much.as_str(), None); 5]);
        assert!(bytes.len() < 1024 * 1024);
        assert_eq!(from_pptx(&bytes).unwrap_err(), "too_big");
        // Many names on one thing take no longer than they are long.
        let names = "x=\"\" ".repeat(100_000);
        let bytes = docx(&[("ppt/presentation.xml", &all(&format!("<p:sldId {names}/>")))]);
        assert_eq!(from_pptx(&bytes).unwrap(), "");
    }

    /// Capitals, "%20", "&amp;", backslashes: programs find the file anyway.
    #[test]
    fn a_file_is_found_by_a_name_written_another_way() {
        for (slide, target, notes) in [
            (
                "ppt/slides/slide1.xml",
                "Slides/Slide1.XML",
                "../NotesSlides/n1.xml",
            ),
            (
                "ppt/slides/my slide.xml",
                "slides/my%20slide.xml",
                "../notesSlides/n1.xml",
            ),
            (
                "ppt/slides/%E6%97%A5.xml",
                "slides/日.xml",
                "/PPT/notesSlides/n1.xml",
            ),
            (
                "ppt/slides/a&b 100%.xml",
                "slides/a&amp;b 100%.xml",
                "../notesSlides/n1.xml",
            ),
            (
                "ppt\\slides\\slide1.xml",
                "slides\\slide1.xml",
                "..\\notesSlides\\n1.xml",
            ),
            (
                "/ppt/slides/slide1.xml",
                " /ppt/./slides//slide1.xml",
                "../../ppt/notesSlides/n1.xml",
            ),
        ] {
            let (folder, file) = slide.rsplit_once(['/', '\\']).unwrap();
            let links = format!("{folder}/_rels/{file}.rels");
            let deck = format!(
                r#"<Relationships><Relationship Id="a" Type="x/slide" Target="{target}"/></Relationships>"#
            );
            let to_notes = format!(
                r#"<Relationships><Relationship Id="b" Type="x/notesSlide" Target="{notes}"/></Relationships>"#
            );
            let main = r#"<p:presentation><p:sldId r:id="a"/></p:presentation>"#;
            let bytes = docx(&[
                ("ppt/presentation.xml", main),
                ("ppt/_rels/presentation.xml.rels", &deck),
                (slide, &shape(TITLE, &["Doors"])),
                (&links, &to_notes),
                ("ppt/notesSlides/n1.xml", &shape(BODY, &["Hello."])),
            ]);
            assert_eq!(
                from_pptx(&bytes).as_deref(),
                Ok("# Doors\n\nHello."),
                "{target}"
            );
        }
        for odd in ["%", "%2", "%é", "%zz", "100%", "%ff"] {
            same_name(odd);
        }
    }

    #[test]
    fn what_is_in_a_hidden_group_is_not_read() {
        let group = |hidden: &str, inside: &str| {
            format!(
                r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="3" {hidden}/></p:nvGrpSpPr>{inside}</p:grpSp>"#
            )
        };
        let secret = group("", &shape("", &["Deeper."])) + &shape("", &["Secret."]);
        let hidden = shape("", &["Alone."]).replace(r#"id="2""#, r#"id="2" hidden="1""#);
        let slide = [
            shape(TITLE, &["Doors"]),
            group(r#"hidden="1""#, &secret),
            group("", &(hidden + &shape("", &["Left."]) + "<p:grpSp/>")),
            shape("", &["Right."]),
        ];
        assert_eq!(
            from_pptx(&pptx(&[(&slide.concat(), None)])).unwrap(),
            "# Doors\n\nLeft.\n\nRight."
        );
    }

    #[test]
    fn each_cell_of_a_table_counts_for_itself() {
        let point = |number: &str, text: &str| {
            format!("<a:p><a:pPr><a:buAutoNum {number}/></a:pPr><a:r><a:t>{text}</a:t></a:r></a:p>")
        };
        let from_one = r#"type="arabicPeriod""#;
        let from_three = r#"type="arabicPeriod" startAt="3""#;
        let cell = |text: &str| format!("<a:tc><a:txBody>{text}</a:txBody></a:tc>");
        let table = [
            cell(&(point(from_one, "Open.") + &point(from_one, "Close."))),
            cell(&point(from_one, "Lock.")),
            cell(&(point(from_three, "Wait.") + &point(from_three, "Go."))),
            // A list right behind another one, and one in Arabic letters.
            cell(
                &(point(from_one, "In.")
                    + &point(from_three, "Out.")
                    + &point(r#"type="arabic1Minus""#, "Off.")),
            ),
        ];
        let table = format!("<p:graphicFrame>{}</p:graphicFrame>", table.concat());
        assert_eq!(
            from_pptx(&pptx(&[(&table, None)])).unwrap(),
            "# 1\n\n1. Open.\n\n2. Close.\n\n1. Lock.\n\n3. Wait.\n\n4. Go.\n\n\
             1. In.\n\n3. Out.\n\nOff."
        );
    }

    #[test]
    fn the_words_of_a_presentation_come_through_whole() {
        // An empty run in a file with a line for every tag, words set apart
        // from the marks, fields, and two places for notes.
        let runs =
            "<a:r><a:t>Hel</a:t></a:r>\n  <a:r>\n <a:t/>\n </a:r>\n  <a:r><a:t>lo.</a:t></a:r>";
        let fields = r#"<a:fld type="slidenum"/><a:r><a:t><![CDATA[Q & A]]></a:t></a:r>
            <a:fld type="datetime1"><a:t>31 December</a:t></a:fld><a:fld type="TxLink"><a:t> now</a:t></a:fld>"#;
        let notes = [
            shape(BODY, &[runs, fields]),
            shape(r#"<p:ph type="hdr"/>"#, &["Confidential"]),
            shape("", &["A box beside the notes."]),
            shape(
                r#"<p:ph type="body" idx="3"/>"#,
                &["皆さん、", "こんばんは。"],
            ),
        ];
        let title = shape(TITLE, &["売上の報告"]);
        let plan = shape(TITLE, &["計画"]) + &shape("", &["予算は[未定]です。"]);
        assert_eq!(
            from_pptx(&pptx(&[(&title, Some(&notes.concat())), (&plan, None)])).unwrap(),
            "# 売上の報告\n\nHello.\n\nQ & A now\n\n皆さん、\n\nこんばんは。\n\n\
             # 計画\n\n[予算は(未定)です。]"
        );
    }

    #[test]
    fn a_thousand_slides_keep_their_order() {
        let slides: Vec<(String, String)> = (1..=1000)
            .map(|i| {
                let title = shape(TITLE, &[format!("Slide {i}").as_str()]);
                (title, shape(BODY, &[format!("Say {i}.").as_str()]))
            })
            .collect();
        let slides: Vec<_> = slides
            .iter()
            .map(|(title, notes)| (title.as_str(), Some(notes.as_str())))
            .collect();
        let script: Vec<String> = (1..=1000)
            .map(|i| format!("# Slide {i}\n\nSay {i}."))
            .collect();
        assert_eq!(from_pptx(&pptx(&slides)).unwrap(), script.join("\n\n"));
    }
}
