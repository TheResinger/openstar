//! The client's word filter (`DAT_140c65890`): the profanity list of `WordFilter.tbl` and the search that finds its
//! words in a text. The chat manager runs it over each received line (`FUN_140402f20`, `crate::chat_inbound`) and
//! marks every hit with a profanity range (format type 7), which the segments turn into `#` (`crate::chat_text`).
//!
//! ## Loading (`FUN_1403e0b60`)
//!
//! Each `WordFilter.tbl` row of the client's language (`languageId`, the argument, read from
//! `*(int *)(*DAT_140c7aac0 + 8)`; 0 would take every row) is added with its `userTextFilterClassEnum` and
//! `wordFilterTypeEnum` (`FUN_14079c5f0`). The rows' languages are 1 English, 2 German and 3 French (the words
//! themselves); Openstar reads the en-US texts, so it loads language 1. `deploymentRegionEnum` is not read.
//!
//! The filter holds three sets (`+0x08`, `+0x40`, `+0x78`, `FUN_14079bb60`), one per class: a word of class 0 goes
//! into set 0, class 1 into sets 1 and 0, class 2 into sets 2, 1 and 0; any other class adds nothing. A set is a hash
//! of plain words and a list of patterns. By type:
//!
//! - 0, or 5 and above: a plain word (`FUN_14079c550` → `FUN_14079bd20`); a word already there is not added again.
//! - 1: the word is itself a pattern; 2: `^\Q`*word*`\E` (it starts the word); 3: `\Q`*word*`\E$` (it ends the
//!   word); 4: `\Q`*word*`\E` (the word holds it) (`FUN_14079c260` quotes it, `DAT_1409fa3dc` `^`, `DAT_1409fa444`
//!   `$`). The patterns compile with options `0x201` (caseless, ungreedy; `FUN_14079b890` → `FUN_14090f320`).
//!
//! ## Search (`FUN_14079c490` → `FUN_14079be70`)
//!
//! The search names a set (chat uses 2). It walks the text: at a character that is an ASCII letter or digit a word
//! starts, and runs while the characters are letters ([`is_letter`], `FUN_1403e09d0`) or digits, up to a space, tab,
//! line feed, carriage return or anything else. The word is looked up among the set's plain words without regard to
//! case (hash `FUN_14079b9e0` and compare `FUN_14079bac0` fold both sides): on a hit the range is kept and the walk
//! moves on by one character only, so the rest of the word is looked at again. On a miss the set's patterns are
//! tried over the word alone; the first that matches keeps the range. Either way the walk then moves past the word.
//! Any other character moves it on by one.
//!
//! **PROVISIONAL**: case folding uses Rust's simple lower case where the client looks characters at or above 0x80 up
//! in its own table (`0x140a41a80` → `0x140a40af0`, 0x3d1 entries), and the patterns' caseless match (PCRE, which
//! without its Unicode option only folds characters below 0x100) folds the same way. A type-1 row would need the
//! pattern engine: none of the shipped rows is of that type, and one is not loaded (logged).

use std::collections::HashSet;

/// The set the chat manager searches (`FUN_140402f20` passes 2).
pub const CHAT: usize = 2;
/// The language the en-US client loads (`WordFilter.tbl` `languageId`).
pub const ENGLISH: u32 = 1;

/// One `WordFilter.tbl` row.
#[derive(Debug, Clone, PartialEq)]
pub struct WordFilterRow {
    /// `filter`.
    pub word: String,
    /// `userTextFilterClassEnum`: which sets take it.
    pub class: u32,
    /// `languageId`.
    pub language: u32,
    /// `wordFilterTypeEnum`.
    pub kind: u32,
}

/// A literal pattern, folded.
#[derive(Debug, Clone, PartialEq)]
enum Pattern {
    StartsWith(Vec<u16>),
    EndsWith(Vec<u16>),
    Contains(Vec<u16>),
}

impl Pattern {
    fn matches(&self, word: &[u16]) -> bool {
        match self {
            Pattern::StartsWith(p) => word.starts_with(p),
            Pattern::EndsWith(p) => word.ends_with(p),
            Pattern::Contains(p) => p.is_empty() || word.windows(p.len()).any(|w| w == p.as_slice()),
        }
    }
}

#[derive(Debug, Clone, Default)]
struct WordSet {
    words: HashSet<Vec<u16>>,
    patterns: Vec<Pattern>,
}

/// The loaded filter.
#[derive(Debug, Clone, Default)]
pub struct WordFilter {
    sets: [WordSet; 3],
}

/// A profanity hit: the word's first UTF-16 unit and its length.
pub type Hit = (usize, usize);

impl WordFilter {
    /// The rows of `language` (0 for all), added in row order (`FUN_1403e0b60`).
    pub fn from_rows<'a>(rows: impl IntoIterator<Item = &'a WordFilterRow>, language: u32) -> WordFilter {
        let mut f = WordFilter::default();
        for r in rows.into_iter().filter(|r| language == 0 || r.language == language) {
            f.add(&r.word, r.class, r.kind);
        }
        f
    }

    /// `FUN_14079c5f0`.
    pub fn add(&mut self, word: &str, class: u32, kind: u32) {
        let sets = match class {
            0 => 0..1,
            1 => 0..2,
            2 => 0..3,
            _ => return,
        };
        let folded = fold(&word.encode_utf16().collect::<Vec<_>>());
        let pattern = match kind {
            2 => Some(Pattern::StartsWith(folded.clone())),
            3 => Some(Pattern::EndsWith(folded.clone())),
            4 => Some(Pattern::Contains(folded.clone())),
            1 => {
                log::debug!("word filter: pattern row {word:?} not loaded (no pattern engine)");
                return;
            }
            _ => None,
        };
        for s in &mut self.sets[sets] {
            match &pattern {
                Some(p) => s.patterns.push(p.clone()),
                None => {
                    s.words.insert(folded.clone());
                }
            }
        }
    }

    /// Whether nothing is loaded.
    pub fn is_empty(&self) -> bool {
        self.sets.iter().all(|s| s.words.is_empty() && s.patterns.is_empty())
    }

    /// The hits in `text` among set `set` (`FUN_14079be70`), in the order found. The text ends at its first 0.
    pub fn find(&self, set: usize, text: &[u16]) -> Vec<Hit> {
        let Some(s) = self.sets.get(set) else { return Vec::new() };
        let n = text.iter().position(|&c| c == 0).unwrap_or(text.len());
        let mut hits = Vec::new();
        let mut pos = 0;
        while pos < n {
            let c = text[pos];
            if !is_ascii_alnum(c) {
                pos += 1;
                continue;
            }
            let len = text[pos..n].iter().take_while(|&&c| is_letter(c) || is_digit(c)).count();
            let word = fold(&text[pos..pos + len]);
            if s.words.contains(&word) {
                hits.push((pos, len));
                pos += 1;
                continue;
            }
            if s.patterns.iter().any(|p| p.matches(&word)) {
                hits.push((pos, len));
            }
            pos += len;
        }
        hits
    }
}

fn is_digit(c: u16) -> bool {
    (u16::from(b'0')..=u16::from(b'9')).contains(&c)
}

fn is_ascii_alnum(c: u16) -> bool {
    c < 0x80 && (c as u8).is_ascii_alphanumeric()
}

/// `FUN_1403e09d0`: an ASCII letter, or one of the Latin-1 and Latin Extended letters the client lists.
pub fn is_letter(c: u16) -> bool {
    matches!(
        c,
        0x41..=0x5a
            | 0x61..=0x7a
            | 0xc0..=0xc2
            | 0xc4
            | 0xc6..=0xcf
            | 0xd1..=0xd4
            | 0xd6
            | 0xd9..=0xdd
            | 0xdf..=0xe2
            | 0xe4
            | 0xe6..=0xef
            | 0xf1..=0xf4
            | 0xf6
            | 0xf9..=0xfd
            | 0xff
            | 0x152
            | 0x153
            | 0x178
    )
}

/// The fold both sides of a lookup go through (module docs).
fn fold(s: &[u16]) -> Vec<u16> {
    s.iter()
        .map(|&c| {
            if c < 0x80 {
                return u16::from((c as u8).to_ascii_lowercase());
            }
            let Some(ch) = char::from_u32(u32::from(c)) else { return c };
            let mut lower = ch.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) if (l as u32) < 0x10000 => l as u16,
                _ => c,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    fn row(word: &str, class: u32, kind: u32) -> WordFilterRow {
        WordFilterRow { word: word.into(), class, language: ENGLISH, kind }
    }

    fn filter() -> WordFilter {
        let rows = [
            row("darn", 2, 0),
            row("heck", 2, 0),
            row("dotcom", 2, 3),
            row("frak", 2, 4),
            row("meh", 0, 0),
            WordFilterRow { word: "zut".into(), class: 2, language: 3, kind: 0 },
        ];
        WordFilter::from_rows(&rows, ENGLISH)
    }

    #[test]
    fn plain_words_match_whole_words_without_regard_to_case() {
        let f = filter();
        assert_eq!(f.find(CHAT, &w("oh DARN it")), [(3, 4)]);
        // Part of a longer word is not the word.
        assert_eq!(f.find(CHAT, &w("darnit")), []);
        // Punctuation ends a word.
        assert_eq!(f.find(CHAT, &w("heck, darn!")), [(0, 4), (6, 4)]);
    }

    #[test]
    fn classes_nest_and_other_languages_are_left_out() {
        let f = filter();
        // Class 0 is only in set 0, which every class's words are in.
        assert_eq!(f.find(CHAT, &w("meh")), []);
        assert_eq!(f.find(0, &w("meh darn")), [(0, 3), (4, 4)]);
        assert_eq!(f.find(CHAT, &w("zut")), []);
    }

    #[test]
    fn patterns_match_inside_the_word_and_mark_all_of_it() {
        let f = filter();
        assert_eq!(f.find(CHAT, &w("go to spamdotcom now")), [(6, 10)]);
        assert_eq!(f.find(CHAT, &w("dotcomspam")), []);
        assert_eq!(f.find(CHAT, &w("MotherFRAKker")), [(0, 13)]);
    }

    #[test]
    fn a_word_starts_on_an_ascii_letter_or_digit() {
        let f = filter();
        // An accented letter continues a word but does not start one: "éheck" is not looked at from the é, and
        // the walk then finds "heck" one character on.
        assert_eq!(f.find(CHAT, &w("\u{e9}heck")), [(1, 4)]);
        assert_eq!(f.find(CHAT, &w("x\u{e9}heck")), []);
        assert_eq!(f.find(CHAT, &w("2darn")), []);
    }

    #[test]
    fn a_plain_hit_looks_at_the_rest_of_the_word_again() {
        let mut f = WordFilter::default();
        f.add("abc", 2, 0);
        f.add("bc", 2, 0);
        assert_eq!(f.find(CHAT, &w("abc")), [(0, 3), (1, 2)]);
    }
}
