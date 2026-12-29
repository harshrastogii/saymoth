use super::*;
use crate::model::{Segment, Settings, Word};

/// A transcript from (speaker, line). Every word takes one second.
fn transcript(id: &str, name: &str, lines: &[(&str, &str)]) -> Transcript {
    let (mut segments, mut words, mut at) = (vec![], vec![], 0.0);
    for (sp, text) in lines {
        let speaker = (!sp.is_empty()).then(|| sp.to_string());
        let start = at;
        for w in text.split_whitespace() {
            words.push(Word { text: w.into(), start: at, end: at + 1.0, confidence: None, speaker: speaker.clone() });
            at += 1.0;
        }
        segments.push(Segment { start, end: at, speaker, text: text.to_string(), confidence: None });
    }
    let mut speakers: Vec<String> = segments.iter().filter_map(|s| s.speaker.clone()).collect();
    speakers.sort();
    speakers.dedup();
    Transcript {
        id: id.into(),
        provider: String::new(),
        provider_name: String::new(),
        model: String::new(),
        file_name: name.into(),
        file_path: String::new(),
        file_size: 0,
        created_at: id.into(),
        duration: at,
        language: None,
        confidence: None,
        speakers,
        plain: lines.iter().map(|l| l.1).collect::<Vec<_>>().join("\n\n"),
        segments,
        words,
        elapsed: 0.0,
        cached: false,
        settings: Settings::new(),
        names: Default::default(),
        edited: false,
    }
}

fn index(ts: Vec<Transcript>) -> Vec<Arc<Entry>> {
    ts.into_iter().map(|t| Arc::new(Entry::new(t, (None, 0)))).collect()
}

/// Each place found in one transcript, with [marks] around the matches.
fn look(lines: &[(&str, &str)], what: &str) -> Vec<(f64, String)> {
    let found = search(&index(vec![transcript("a", "file.wav", lines)]), what, Some("a"));
    let marked = |p: &Place| p.parts.iter().enumerate().map(|(i, s)| if i % 2 == 1 { format!("[{s}]") } else { s.clone() }).collect::<String>();
    found.items.iter().flat_map(|i| i.places.iter().map(|p| (p.time, marked(p)))).collect()
}

fn one(text: &str, what: &str) -> String {
    look(&[("1", text)], what).into_iter().map(|p| p.1).collect::<Vec<_>>().join(" / ")
}

#[test]
fn finds_words_however_they_are_written() {
    assert_eq!(look(&[("1", "Plant it by the Creek, then rest.")], "creek"), [(4.0, "Plant it by the [Creek], then rest.".into())]);
    assert_eq!(one("The start of the art class.", "art"), "The start of the [art] class.");
    assert_eq!(one("Two creeks meet.", "creek"), "Two [creek]s meet.");
    assert_eq!(one("I don’t know.", "dont know"), "I [don’t know].");
    assert_eq!(one("I dont know.", "don't"), "I [dont] know.");
    assert_eq!(one("A follow-up, please.", "follow up please"), "A [follow-up, please].");
    assert_eq!(one("“Yes!” she said.", "yes she"), "“[Yes!” she] said.");
    assert_eq!(one("Nothing here.", "?!"), "");
    assert_eq!(one("Nothing here.", "creek"), "");
}

#[test]
fn finds_words_in_other_languages() {
    assert_eq!(one("Pan Kamiński i café.", "kaminski"), "Pan [Kamiński] i café.");
    assert_eq!(one("Pan Kaminski.", "KAMIŃSKI"), "Pan [Kaminski].");
    assert_eq!(one("Un cafe\u{301} noir.", "café"), "Un [cafe\u{301}] noir.");
    assert_eq!(one("İstanbul güzel.", "istanbul"), "[İstanbul] güzel.");
    assert_eq!(one("मुझे हिन्दी पसंद है।", "हिन्दी"), "मुझे [हिन्दी] पसंद है।");
    assert_eq!(one("今日は会議があります。", "会議"), "今日は[会議]があります。");
    assert_eq!(one("오늘 회의가 있어요.", "회의"), "오늘 [회의]가 있어요.");
    assert_eq!(one("Где ёлка?", "елка"), "Где [ёлка]?");
}

#[test]
fn phrases_can_run_on_to_the_next_line_but_not_to_someone_else() {
    let lines = [("", "We talked about the creek"), ("", "restoration day in March.")];
    assert_eq!(look(&lines, "creek restoration"), [(4.0, "We talked about the [creek restoration] day in March.".into())]);
    let lines = [("1", "I like the creek"), ("2", "restoration is hard.")];
    assert_eq!(look(&lines, "creek restoration"), []);
    assert_eq!(look(&lines, "restoration"), [(4.0, "[restoration] is hard.".into())]);
}

#[test]
fn falls_back_to_all_of_the_words_close_together() {
    let all = index(vec![transcript("a", "x.wav", &[("1", "The council gave us the permit yesterday."), ("2", "What permit? The council never said.")])]);
    let found = search(&all, "permit council", None);
    assert!(!found.exact);
    assert_eq!((found.items[0].mentions, found.items[0].total), (2, 2));
    assert_eq!(found.items[0].places[0].parts, ["The ", "council", " gave us the ", "permit", " yesterday."]);
    assert!(search(&all, "permit", None).exact);
    assert!(search(&all, "permit banana", None).items.is_empty());

    let far = format!("The council met. {} The permit came.", "blah ".repeat(80));
    assert_eq!(one(&far, "council permit"), "");
}

#[test]
fn long_lines_are_shown_in_part() {
    let text = format!("{}the creek is {}the creek again.", "before ".repeat(60), "after ".repeat(90));
    let found = look(&[("", &text)], "creek");
    assert_eq!(found.iter().map(|p| p.0).collect::<Vec<_>>(), [61.0, 154.0]);
    assert!(found[0].1.starts_with("…before before") && found[0].1.contains("before the [creek] is after") && found[0].1.ends_with("after…"), "{}", found[0].1);
    assert!(found[1].1.ends_with("the [creek] again."));
    // Two in one breath share a place.
    assert_eq!(one("A creek is a creek.", "creek"), "A [creek] is a [creek].");
}

#[test]
fn shows_a_few_places_then_all_of_them() {
    let lines: Vec<_> = (0..10).map(|i| (if i % 2 == 0 { "1" } else { "2" }, "The creek is high.")).collect();
    let all = index(vec![transcript("a", "x.wav", &lines), transcript("b", "Creek walk.mp3", &[("", "Hello.")]), transcript("c", "y.wav", &[("", "Hello.")])]);
    let found = search(&all, "creek", None);
    let sizes: Vec<_> = found.items.iter().map(|i| (i.item.id.as_str(), i.named, i.mentions, i.total, i.places.len())).collect();
    assert_eq!(sizes, [("a", false, 10, 10, FEW), ("b", true, 0, 0, 0)]);
    assert_eq!(search(&all, "creek", Some("a")).items[0].places.len(), 10);
}

#[test]
fn uses_the_names_people_gave() {
    let mut t = transcript("a", "x.wav", &[("1", "One creek."), ("2", "Two creeks."), ("3", "Three creeks.")]);
    t.names = [("1".to_string(), "Priya".to_string()), ("3".to_string(), "Priya".to_string())].into();
    let found = search(&index(vec![t]), "creek", None);
    let who: Vec<_> = found.items[0].places.iter().map(|p| (p.speaker.as_deref().unwrap(), p.person.unwrap())).collect();
    assert_eq!(who, [("Priya", 0), ("Speaker 2", 1), ("Priya", 0)]);
    assert_eq!(found.items[0].item.speakers, 2);
}

/// Whatever is typed, the parts put back together are what was written.
#[test]
fn never_changes_the_words() {
    let text = "Well — “İt’s the Café”, she said… 3.5 km/h; naïve cafe\u{301}s, हिन्दी में। 今日は会議。 ﬁne Straße É";
    let all = index(vec![transcript("a", "x.wav", &[("", text), ("", "and… so on —"), ("", "— the end")])]);
    let whole = format!("{text} and… so on — — the end");
    let chars: Vec<char> = whole.chars().collect();
    for a in 0..chars.len() {
        for n in 1..=12 {
            let what: String = chars[a..(a + n).min(chars.len())].iter().collect();
            for p in search(&all, &what, Some("a")).items.iter().flat_map(|i| &i.places) {
                let joined = p.parts.concat();
                assert!(whole.contains(joined.trim_matches('…')), "{what:?} gave {joined:?}");
            }
        }
    }
}

#[test]
fn notices_changes_on_disk() {
    let dir = std::env::temp_dir().join(format!("saymoth-search-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let save = |t: &Transcript| crate::write_whole(&dir.join(format!("{}.json", t.id)), t).unwrap();
    let count = |what: &str| search(&entries(&dir).unwrap(), what, None).items.len();
    let mut t = transcript("a", "x.wav", &[("1", "By the creek.")]);
    save(&t);
    save(&transcript("b", "y.wav", &[("1", "By the river.")]));
    std::fs::write(dir.join("broken.json"), "{").unwrap();
    std::fs::write(dir.join("._a.json"), [0, 5, 22, 7]).unwrap();
    assert_eq!((count("creek"), count("river"), count("by the")), (1, 1, 2));
    assert_eq!(entries(&dir).unwrap().iter().map(|e| e.item.id.clone()).collect::<Vec<_>>(), ["b", "a"]);

    t.segments[0].text = "By the brook.".into(); // the same length, straight away
    save(&t);
    assert_eq!((count("creek"), count("brook")), (0, 1));
    std::fs::remove_file(dir.join("b.json")).unwrap();
    assert_eq!(count("river"), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}
