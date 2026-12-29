//! Searching what was said across every transcript.
//!
//! Transcripts are read once and kept in memory in a searchable form, so
//! results keep up with typing. A file is read again when it changes.

use crate::edit;
use crate::model::{HistoryItem, Transcript};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;
use unicode_normalization::UnicodeNormalization;

/// How many places to show for each transcript, until someone asks for the rest.
const FEW: usize = 3;
const MANY: usize = 500;
/// How far apart separate words can be and still count as said together.
const NEAR: usize = 200;
/// How much to show around what was found.
const BEFORE: usize = 70;
const AFTER: usize = 130;

// ------------------------------------------------------------ simplified text

/// Accents written as separate marks.
fn accent(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}')
}

/// Left out altogether, so "don't" and "dont" are the same.
fn silent(c: char) -> bool {
    accent(c) || matches!(c, '\'' | '`' | '\u{2019}' | '\u{2018}' | '\u{2bc}' | '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{feff}')
}

/// Spaces and punctuation. Other marks stay: in many languages they're part of the word.
fn gap(c: char) -> bool {
    match c {
        '\0'..='\x7f' => !c.is_ascii_alphanumeric(),
        '\u{80}'..='\u{bf}' => !matches!(c, 'ª' | 'µ' | 'º'),
        '\u{2000}'..='\u{206f}' | '\u{3000}'..='\u{3004}' | '\u{3008}'..='\u{3020}' => true,
        '\u{ff01}'..='\u{ff0f}' | '\u{ff1a}'..='\u{ff20}' | '\u{ff3b}'..='\u{ff40}' | '\u{ff5b}'..='\u{ff65}' => true,
        '\u{60c}' | '\u{61b}' | '\u{61f}' | '\u{6d4}' | '\u{964}' | '\u{965}' => true,
        _ => c.is_whitespace(),
    }
}

/// Written without spaces between words: Thai, Chinese, Japanese and their neighbours.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{e00}'..='\u{eff}' | '\u{1000}'..='\u{109f}' | '\u{1780}'..='\u{17ff}' | '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}')
}

/// Lower case, no accents, and one space for any punctuation. Calls `each` with
/// every letter kept and where it came from. `src/lib/find.ts` does the same.
fn simplify(text: &str, mut each: impl FnMut(char, usize)) {
    let mut last = ' ';
    for (at, c) in text.char_indices() {
        if silent(c) {
            continue;
        }
        if gap(c) {
            if last != ' ' {
                each(' ', at);
                last = ' ';
            }
        } else if c.is_ascii() {
            last = c.to_ascii_lowercase();
            each(last, at);
        } else {
            for l in std::iter::once(c).nfd().flat_map(char::to_lowercase).filter(|l| !accent(*l)) {
                each(l, at);
                last = l;
            }
        }
    }
}

fn simple(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    simplify(text, |c, _| out.push(c));
    out.truncate(out.trim_end().len());
    out
}

/// Where each byte of the simplified text came from.
fn origins(text: &str) -> Vec<usize> {
    let mut out = Vec::with_capacity(text.len());
    simplify(text, |c, at| out.extend(std::iter::repeat_n(at, c.len_utf8())));
    out
}

/// Every place where a word starting with `what` begins.
fn places(text: &str, what: &str) -> Vec<usize> {
    let mut out = vec![];
    let Some(first) = what.chars().next() else { return out };
    let mut from = 0;
    while let Some(at) = text[from..].find(what).map(|p| p + from) {
        if at == 0 || matches!(text.as_bytes()[at - 1], b' ' | b'\n') || unspaced(first) {
            out.push(at);
            from = at + what.len();
        } else {
            from = at + first.len_utf8();
        }
    }
    out
}

// ---------------------------------------------------------- every transcript

struct Line {
    /// Where the line starts in `Entry::said`.
    at: usize,
    text: String,
    start: f64,
    /// When each word was said.
    words: Vec<f64>,
    person: Option<usize>,
}

pub struct Entry {
    changed: (Option<SystemTime>, u64),
    pub item: HistoryItem,
    name: String,
    people: Vec<String>,
    lines: Vec<Line>,
    /// All of it, simplified. A new line means someone else is talking.
    said: String,
}

impl Entry {
    fn new(t: Transcript, changed: (Option<SystemTime>, u64)) -> Self {
        let mut people: Vec<String> = vec![];
        for sp in &t.speakers {
            let name = edit::label(&t.names, sp);
            if !people.contains(&name) {
                people.push(name);
            }
        }
        let words = edit::words_by_line(&t.segments, &t.words);
        let mut said = String::with_capacity(t.plain.len() + 16);
        let mut lines: Vec<Line> = Vec::with_capacity(t.segments.len());
        for (s, words) in t.segments.into_iter().zip(words) {
            let person = s.speaker.as_ref().and_then(|sp| {
                let name = edit::label(&t.names, sp);
                people.iter().position(|p| *p == name)
            });
            let text = simple(&s.text);
            if text.is_empty() {
                continue;
            }
            if let Some(before) = lines.last() {
                said.push(if before.person == person { ' ' } else { '\n' });
            }
            let words = words.iter().flat_map(|w| w.text.split_whitespace().map(|_| w.start)).collect();
            lines.push(Line { at: said.len(), text: s.text, start: s.start, words, person });
            said.push_str(&text);
        }
        let item = HistoryItem {
            preview: t.plain.chars().take(160).collect(),
            words: t.words.len(),
            speakers: people.len(),
            id: t.id,
            provider: t.provider,
            provider_name: t.provider_name,
            model: t.model,
            file_name: t.file_name,
            file_path: t.file_path,
            created_at: t.created_at,
            duration: t.duration,
            confidence: t.confidence,
        };
        Entry { changed, name: simple(&item.file_name), item, people, lines, said }
    }

    fn line_at(&self, at: usize) -> usize {
        self.lines.partition_point(|l| l.at <= at).saturating_sub(1)
    }
}

static INDEX: LazyLock<Mutex<HashMap<PathBuf, Arc<Entry>>>> = LazyLock::new(Default::default);

/// A transcript was just saved, so read it again next time.
pub fn forget(file: &Path) {
    INDEX.lock().unwrap().remove(file);
}

/// Every transcript in the folder, newest first.
pub fn entries(dir: &Path) -> Result<Vec<Arc<Entry>>, String> {
    let mut index = INDEX.lock().unwrap();
    let files: HashMap<PathBuf, _> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        // macOS leaves "._" files beside the real ones on some disks.
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| e.metadata().ok().map(|m| (e.path(), (m.modified().ok(), m.len()))))
        .collect();
    index.retain(|f, e| f.parent() != Some(dir) || files.get(f) == Some(&e.changed));

    let unread: Vec<_> = files.iter().filter(|(f, _)| !index.contains_key(*f)).collect();
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let read = |(file, changed): &(&PathBuf, &(Option<SystemTime>, u64))| {
        let t = serde_json::from_slice::<Transcript>(&std::fs::read(file).ok()?).ok()?;
        Some(((*file).clone(), Arc::new(Entry::new(t, **changed))))
    };
    std::thread::scope(|s| {
        let parts: Vec<_> = unread.chunks(unread.len().div_ceil(hands).max(1)).map(|part| s.spawn(move || part.iter().filter_map(read).collect::<Vec<_>>())).collect();
        parts.into_iter().filter_map(|p| p.join().ok()).for_each(|p| index.extend(p));
    });

    let mut all: Vec<_> = files.keys().filter_map(|f| index.get(f).cloned()).collect();
    all.sort_by(|a, b| b.item.created_at.cmp(&a.item.created_at));
    Ok(all)
}

// -------------------------------------------------------------------- search

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// False when nobody says exactly this, and these places only have all of the words.
    pub exact: bool,
    pub items: Vec<FoundIn>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundIn {
    pub item: HistoryItem,
    /// The file's name matches too.
    pub named: bool,
    pub mentions: usize,
    /// How many places there are. `places` may hold fewer.
    pub total: usize,
    pub places: Vec<Place>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// When it's said, in seconds.
    pub time: f64,
    pub speaker: Option<String>,
    /// Which person that is, counting in the order they're listed.
    pub person: Option<usize>,
    /// The words around it. Every second part is something that was searched for.
    pub parts: Vec<String>,
}

/// Look for `what` everywhere, or for every place it's said in just one transcript.
pub fn search(all: &[Arc<Entry>], what: &str, only: Option<&str>) -> Found {
    let what = simple(what);
    let all: Vec<_> = all.iter().filter(|e| only.is_none_or(|id| e.item.id == id)).collect();
    let mut exact = true;
    let mut hits: Vec<Hits> = if what.is_empty() { vec![] } else { all.iter().map(|e| phrase(e, &what)).collect() };
    if what.contains(' ') && hits.iter().all(|h| h.rows.is_empty()) {
        let close: Vec<Hits> = all.iter().map(|e| together(e, &what)).collect();
        if close.iter().any(|h| !h.rows.is_empty()) {
            (exact, hits) = (false, close);
        }
    }
    let most = if only.is_some() { MANY } else { FEW };
    let items = all
        .iter()
        .zip(hits)
        .filter_map(|(e, h)| {
            let named = e.name.contains(&what);
            (named || !h.rows.is_empty()).then(|| FoundIn {
                item: e.item.clone(),
                named,
                mentions: h.mentions,
                total: h.rows.len(),
                places: h.rows.iter().take(most).map(|r| place(e, r)).collect(),
            })
        })
        .collect();
    Found { exact, items }
}

struct Hits {
    mentions: usize,
    /// What to mark in each place, in order.
    rows: Vec<Vec<Range<usize>>>,
}

/// Where these words are said one after another.
fn phrase(e: &Entry, what: &str) -> Hits {
    let found = places(&e.said, what);
    let mentions = found.len();
    let mut rows: Vec<Vec<Range<usize>>> = vec![];
    let mut line = usize::MAX;
    for at in found {
        let on = e.line_at(at);
        match rows.last_mut() {
            Some(row) if on == line && at - row[0].start <= AFTER => row.push(at..at + what.len()),
            _ => rows.push(std::iter::once(at..at + what.len()).collect()),
        }
        line = on;
    }
    Hits { mentions, rows }
}

/// Where one person says all of these words close together, in any order.
fn together(e: &Entry, what: &str) -> Hits {
    let words: Vec<&str> = what.split(' ').collect::<HashSet<_>>().into_iter().collect();
    let mut each: Vec<(usize, Vec<usize>)> = words.iter().map(|w| (w.len(), places(&e.said, w))).collect();
    each.sort_by_key(|(_, at)| at.len());
    let mut rows: Vec<Vec<Range<usize>>> = vec![];
    let mut mentions = 0;
    let (rarest, others) = each.split_first().expect("a phrase has words");
    'next: for &at in &rarest.1 {
        let mut row = vec![at..at + rarest.0];
        for (len, found) in others {
            let after = found.partition_point(|p| *p < at);
            let close = found[after.saturating_sub(1)..(after + 1).min(found.len())]
                .iter()
                .copied()
                .filter(|p| p.abs_diff(at) <= NEAR && !e.said.as_bytes()[at.min(*p)..at.max(*p)].contains(&b'\n'))
                .min_by_key(|p| p.abs_diff(at));
            let Some(p) = close else { continue 'next };
            row.push(p..p + len);
        }
        mentions += 1;
        row.sort_by_key(|r| (r.start, r.end));
        match rows.last_mut() {
            // Already shown as part of the place before.
            Some(last) if row[0].start <= last[last.len() - 1].end => {
                last.extend(row);
                last.sort_by_key(|r| (r.start, r.end));
                last.dedup();
            }
            _ => rows.push(row),
        }
    }
    Hits { mentions, rows }
}

/// What to show for one place: the words as they were written, and when they were said.
fn place(e: &Entry, marks: &[Range<usize>]) -> Place {
    let said = e.said.as_bytes();
    let (first, last) = (marks[0].start, marks.iter().map(|m| m.end).max().unwrap_or(0));

    // Some of what the same person says before and after, in whole words.
    let turn = said[..first].iter().rposition(|b| *b == b'\n').map_or(0, |p| p + 1);
    let mut from = first.saturating_sub(BEFORE).max(turn);
    if from > turn {
        from = said[from..first].iter().position(|b| *b == b' ').map_or(from, |p| from + p + 1);
    }
    let end = said[last..].iter().position(|b| *b == b'\n').map_or(said.len(), |p| last + p);
    let mut to = (last + AFTER).min(end);
    if to < end {
        to = said[last..to].iter().rposition(|b| *b == b' ').map_or(to, |p| last + p);
    }
    let from = e.said.floor_char_boundary(from);
    let to = e.said.floor_char_boundary(to).max(last);

    // The same stretch as it was written, and where everything landed in it.
    let mut text = String::new();
    let mut landed: Vec<(usize, usize, Vec<usize>, &str)> = vec![];
    let (a, b) = (e.line_at(from), e.line_at(to.max(from + 1) - 1));
    for line in &e.lines[a..=b] {
        let from_where = origins(&line.text);
        if !text.is_empty() {
            text.push(' ');
        }
        landed.push((line.at, text.len(), from_where, &line.text));
        text.push_str(&line.text);
    }
    let written = |at: usize, ending: bool| {
        // The end of a word is found from its last letter.
        let look = if ending { at - 1 } else { at };
        let (line, base, from_where, original) = &landed[landed.partition_point(|l| l.0 <= look).max(1) - 1];
        let Some(&o) = from_where.get(look - line) else { return base + original.len() };
        if !ending {
            return base + o;
        }
        let mut rest = original[o..].chars();
        let len = rest.next().map_or(0, char::len_utf8) + rest.take_while(|c| accent(*c)).map(char::len_utf8).sum::<usize>();
        base + o + len
    };
    let start = if from == e.lines[a].at { 0 } else { written(from, false) };
    let line_end = e.lines.get(b + 1).map_or(e.said.len(), |l| l.at - 1);
    let stop = if to >= line_end { text.len() } else { written(to, true) };

    let mut parts = vec![String::new()];
    if from > turn {
        parts[0].push('…');
    }
    let mut at = start;
    for m in marks {
        let (x, y) = (written(m.start, false).max(at), written(m.end, true));
        if y <= x {
            continue; // inside the one before
        }
        parts.last_mut().unwrap().push_str(&text[at..x]);
        parts.extend([text[x..y].to_string(), String::new()]);
        at = y;
    }
    let tail = parts.last_mut().unwrap();
    tail.push_str(&text[at..stop.max(at)]);
    if to < end {
        tail.push('…');
    }

    let line = &e.lines[e.line_at(first)];
    let before = &line.text[..origins(&line.text)[first - line.at]];
    let whole = before.is_empty() || before.ends_with(char::is_whitespace);
    let word = before.split_whitespace().count() - usize::from(!whole);
    Place {
        time: line.words.get(word).copied().unwrap_or(line.start),
        speaker: line.person.map(|p| e.people[p].clone()),
        person: line.person,
        parts,
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
