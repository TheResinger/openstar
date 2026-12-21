//! Chat text as the chat manager reads it: the input parse that turns a typed line into text and format records
//! (`FUN_140402720`), the split of a line into the `arMessageSegments` the `ChatMessage` event carries
//! (`FUN_140408850`), and the whitespace split slash commands use (`FUN_14018fbd0`).
//!
//! ## The input parse (`FUN_140402720`)
//!
//! On the `Command` channel (type 1) the text is copied as it is, with no formats. On any other channel the client
//! keeps at most 499 characters (it stops before a character once 499 are kept) and drops each character
//! `FUN_1403e0ae0` calls unprintable ([`is_printable`]) except U+00A0. A `<` followed by a character in `'!'..='n'`
//! is looked up in a jump table (`0x140402b4c` / `0x140402b34`); the tags it knows:
//!
//! - `<!>` closes the open alien and role-play ranges;
//! - `<#>` opens an alien range (format type 1, its value a random seed) or closes the open one; `<*>` the same for
//!   role-play (type 2);
//! - `<A`*hex*`>`, `<Q`*hex*`>`, `<i`*hex*`>`, `<l`*hex*`>` and `<I`*hex*`>` add a link of type 6 (archive article),
//!   5 (quest), 4 (item id), 11 (item store key) or 9 (item guid, all 64 bits; the others keep the low 32) over the
//!   text `[A]` / `[Q]` / `[i]` / `[l]` / `[I]` it writes in place of the tag. The value is up to 16 hex digits
//!   (`0x1404025d0`, upper or lower case), and none at all reads as 0;
//! - `<n>` adds a nav point link (type 10) with the player's nav point (world `+0x7ef0` zone, `+0x7ee0` x, `+0x7ee8`
//!   z) over `[n]`.
//!
//! The index table at `0x140402b4c` (one byte per character from `!`) gives handler 0 for `!`, 1 for `#`, 2 for `*`,
//! 3 for `A` `I` `Q` `i` `l` and 4 for `n`; every other character, `+` and `@` included, is not a tag.
//!
//! Any other `<`, or a known tag without its closing `>`, is kept as text. A range left open ends at 0xffff. The
//! parse reports whether it read the whole input: `ChatChannel:Send` raises `ChatResult` with
//! `ChatChannelResult_TruncatedText` when it did not.
//!
//! ## Segments (`FUN_140408850`)
//!
//! A text with no formats is one segment. Otherwise the characters of each profanity range (type 7) become `#`, every
//! `#` in an alien or profanity range is garbled into random lower-case words ([`garble`]), and the text is cut at every range border: walking the formats by start and by end, each segment covers the text up
//! to the next border and has `bAlien`, `bRolePlay` and `bProfanity` while a range of type 1, 2 or 7 is open over
//! it. A range of start > end, or of type 13 or above, is skipped. A link range that ends where it starts adds an
//! empty segment of its own.
//!
//! **PROVISIONAL / not built**: the link fields `FUN_140409330` gives a segment (`uItem`, `uQuest`,
//! `uArchiveArticle`, `tNavPoint`). The alien range's seed is not the client's random number.

/// The most characters the input parse keeps (`FUN_140402720`: it stops once the text holds `0x1f3`).
pub const MAX_INPUT: usize = 499;

/// `ChatChannel_Command`.
pub const COMMAND_CHANNEL: u32 = 1;

/// The delimiters of slash-command and whisper splits (`DAT_140b47148`, `DAT_140a1e2f0`, `DAT_140b66940`).
pub const WHITESPACE: &[char] = &[' ', '\t', '\r', '\n'];
/// The delimiters between a whisper target's name and realm (`DAT_140b66960`).
pub const REALM_DELIMITERS: &[char] = &['@', '-', '.'];

/// Format types (`ChatFormat.type`, `spec/protocol/_STRUCTS.md`).
pub const ALIEN: u32 = 1;
pub const ROLE_PLAY: u32 = 2;
pub const ITEM_ID: u32 = 4;
pub const QUEST: u32 = 5;
pub const ARCHIVE_ARTICLE: u32 = 6;
pub const PROFANITY: u32 = 7;
pub const ITEM_GUID: u32 = 9;
pub const NAV_POINT: u32 = 10;
pub const ITEM_KEY: u32 = 11;

/// `FUN_1403e0ae0`: whether the input parse keeps a character. Control units (below 0x1f, 0x7f..0x9f), the
/// no-break space 0xa0 (which [`parse_input`] keeps anyway), the soft hyphen 0xad, the line and paragraph separators
/// 0x2028/0x2029, 0xd0a, the byte-order mark 0xfeff, 0xfdd0..0xfdef and 0xfffe/0xffff are dropped; 0x1f itself is
/// kept, as the test is `< 0x1f`.
pub fn is_printable(c: u16) -> bool {
    if c < 0x1f {
        return false;
    }
    let d = c.wrapping_sub(0x7f);
    if d < 0x2f && (0x4002_0000_0001u64 >> d) & 1 != 0 {
        return false;
    }
    // U+2028 / U+2029, the C1 controls, U+0D0A, U+FEFF and U+FFFE / U+FFFF.
    if c.wrapping_add(0xdfd8) < 2 || c.wrapping_sub(0x80) < 0x20 || c == 0xd0a || c > 0xfffd || c == 0xfeff {
        return false;
    }
    // Not U+FDD0..U+FDEF.
    c.wrapping_add(0x230) > 0x1f
}

/// One format record over the parsed text (`0x68` bytes in the client; the body at `+8`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Format {
    pub kind: u32,
    pub start: u16,
    pub end: u16,
    /// The body's value: the alien seed, a link's id or guid.
    pub value: u64,
    /// A nav point link's map zone, x and z.
    pub nav: (u32, f32, f32),
}

/// What [`parse_input`] makes of a line.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parsed {
    /// UTF-16, as the client keeps it.
    pub text: Vec<u16>,
    pub formats: Vec<Format>,
    /// Whether the whole input was read.
    pub complete: bool,
}

impl Parsed {
    pub fn text_string(&self) -> String {
        String::from_utf16_lossy(&self.text)
    }
}

/// `0x1404025d0`: up to 16 hex digits, and how many there were.
fn hex(s: &[u16]) -> (u64, usize) {
    let mut v = 0u64;
    let mut n = 0;
    while n < 16 {
        let d = match s.get(n).copied().unwrap_or(0) {
            c @ 0x30..=0x39 => c - 0x30,
            c @ 0x41..=0x46 => c - 0x41 + 10,
            c @ 0x61..=0x66 => c - 0x61 + 10,
            _ => break,
        };
        v = (v << 4) | u64::from(d);
        n += 1;
    }
    (v, n)
}

/// `FUN_140402720`: the line `text` typed on a channel of type `channel`. `nav` is the player's nav point (zone, x,
/// z) for `<n>`, `seed` gives an alien range's seed.
pub fn parse_input(channel: u32, text: &[u16], nav: (u32, f32, f32), mut seed: impl FnMut() -> u32) -> Parsed {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    let text = &text[..end];
    let mut out = Parsed { complete: true, ..Parsed::default() };
    if text.is_empty() {
        return out;
    }
    if channel == COMMAND_CHANNEL {
        out.text = text.to_vec();
        return out;
    }
    let (mut alien, mut role_play): (Option<usize>, Option<usize>) = (None, None);
    let at = |i: usize| text.get(i).copied().unwrap_or(0);
    let mut i = 0;
    while i < text.len() {
        if out.text.len() >= MAX_INPUT {
            break;
        }
        let c = text[i];
        if !is_printable(c) && c != 0xa0 {
            i += 1;
            continue;
        }
        if c == u16::from(b'<') && at(i + 1).wrapping_sub(0x21) < 0x4e {
            let len = out.text.len() as u16;
            let tag = at(i + 1);
            let closed = at(i + 2) == u16::from(b'>');
            match tag {
                0x21 if closed => {
                    // `<!>`
                    for open in [alien.take(), role_play.take()].into_iter().flatten() {
                        out.formats[open].end = len;
                    }
                    i += 3;
                    continue;
                }
                0x23 | 0x2a if closed => {
                    // `<#>` / `<*>`
                    let (open, kind) = if tag == 0x23 { (&mut alien, ALIEN) } else { (&mut role_play, ROLE_PLAY) };
                    match open.take() {
                        Some(f) => out.formats[f].end = len,
                        None => {
                            let value = if kind == ALIEN { u64::from(seed()) } else { 0 };
                            *open = Some(out.formats.len());
                            out.formats.push(Format { kind, start: len, end: 0xffff, value, nav: (0, 0.0, 0.0) });
                        }
                    }
                    i += 3;
                    continue;
                }
                0x41 | 0x49 | 0x51 | 0x69 | 0x6c => {
                    let (v, n) = hex(&text[i + 2..]);
                    if at(i + 2 + n) == u16::from(b'>') {
                        let kind = match tag {
                            0x41 => ARCHIVE_ARTICLE,
                            0x49 => ITEM_GUID,
                            0x51 => QUEST,
                            0x69 => ITEM_ID,
                            _ => ITEM_KEY,
                        };
                        let value = if kind == ITEM_GUID { v } else { v & 0xffff_ffff };
                        out.text.extend([u16::from(b'['), tag, u16::from(b']')]);
                        let end = out.text.len() as u16;
                        out.formats.push(Format { kind, start: len, end, value, nav: (0, 0.0, 0.0) });
                        i += 3 + n;
                        continue;
                    }
                }
                0x6e if closed => {
                    // `<n>`
                    out.text.extend([u16::from(b'['), tag, u16::from(b']')]);
                    let end = out.text.len() as u16;
                    out.formats.push(Format { kind: NAV_POINT, start: len, end, value: 0, nav });
                    i += 3;
                    continue;
                }
                _ => {}
            }
        }
        out.text.push(c);
        i += 1;
    }
    out.complete = i >= text.len();
    out
}

/// One of `arMessageSegments`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub text: String,
    pub alien: bool,
    pub role_play: bool,
    pub profanity: bool,
}

/// Whether `FUN_140409330` gives a zero-length range's segment its link fields, so that the segment is added: the
/// item id, quest, archive article and nav point links always; the item records (types 8, 9, 11) only for an
/// item the client holds, which nothing here does yet.
fn adds_link_segment(kind: u32) -> bool {
    matches!(kind, ITEM_ID | QUEST | ARCHIVE_ARTICLE | NAV_POINT)
}

/// The client's random numbers (`FUN_1401ae310`, vtable 0x140b5ef60): a linear congruential generator.
struct Lcg(u32);

impl Lcg {
    /// `+0x18` (0x1401ae3a0): the next state.
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x19660d).wrapping_add(0x3c6e_f35f);
        self.0
    }

    /// `+0x40` (`FUN_1401ae280`): a whole number from `lo` to `hi`, from `+0x30`'s `state / 2^32`.
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        let u = f64::from(self.next()) * 2.328_306_436_538_696_3e-10;
        (u * (f64::from(hi) - f64::from(lo) + 1.0)) as i32 + lo
    }
}

/// `FUN_140408850`'s garble: each profanity range's characters become `#`, then every `#` inside an alien or
/// profanity range becomes a random lower-case letter, words of 3 to 12 letters (re-drawn at each character) split
/// by spaces. The generator is seeded with the last such range's value (the clock when the line came in), so a
/// line keeps its garble however often it is read.
fn garble(text: &mut [u16], formats: &[Format]) {
    let len = text.len();
    let mut marked = vec![false; len];
    let mut seed = 0u32;
    for f in formats.iter().filter(|f| f.kind == ALIEN || f.kind == PROFANITY) {
        seed = f.value as u32;
        for i in (f.start as usize)..(f.end as usize).min(len) {
            if f.kind == PROFANITY {
                text[i] = u16::from(b'#');
            }
            marked[i] = true;
        }
    }
    if !marked.contains(&true) {
        return;
    }
    let mut rng = Lcg(seed);
    let mut run = 0;
    for (c, &m) in text.iter_mut().zip(&marked) {
        if *c == u16::from(b'#') && m {
            run += 1;
            if run < rng.range(3, 12) {
                *c = u16::from(b'a') + rng.range(0, 25) as u16;
            } else {
                run = 0;
                *c = u16::from(b' ');
            }
        } else if *c == u16::from(b' ') {
            run = 0;
        }
    }
}

/// `FUN_140408850`: the segments of a parsed text (module docs).
pub fn segments(text: &[u16], formats: &[Format]) -> Vec<Segment> {
    let seg = |t: &[u16], counts: &[i64; 13]| Segment {
        text: String::from_utf16_lossy(t),
        alien: counts[ALIEN as usize] != 0,
        role_play: counts[ROLE_PLAY as usize] != 0,
        profanity: counts[PROFANITY as usize] != 0,
    };
    if formats.is_empty() {
        return vec![seg(text, &[0; 13])];
    }
    let mut text = text.to_vec();
    garble(&mut text, formats);
    let len = text.len();
    let valid = |f: &Format| f.start <= f.end && f.kind < 13;
    let mut by_start: Vec<usize> = (0..formats.len()).collect();
    by_start.sort_by_key(|&i| formats[i].start);
    let mut by_end: Vec<usize> = (0..formats.len()).collect();
    by_end.sort_by_key(|&i| formats[i].end);
    let (mut si, mut ei) = (0, 0);
    let mut counts = [0i64; 13];
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let mut next = len;
        while si < by_start.len() {
            let f = &formats[by_start[si]];
            if valid(f) {
                if pos < f.start as usize {
                    next = next.min(f.start as usize);
                    break;
                }
                counts[f.kind as usize] += 1;
            }
            si += 1;
        }
        while ei < by_end.len() {
            let f = &formats[by_end[ei]];
            if valid(f) {
                if pos < f.end as usize {
                    next = next.min(f.end as usize);
                    break;
                }
                counts[f.kind as usize] -= 1;
                if f.start == f.end && adds_link_segment(f.kind) {
                    out.push(seg(&[], &counts));
                }
            }
            ei += 1;
        }
        let done = next >= len;
        let end = next.min(len);
        out.push(seg(&text[pos.min(end)..end], &counts));
        if done {
            return out;
        }
        pos = next;
    }
}

/// `FUN_14018fbd0`: the first run of non-delimiters in `s` and what follows it after the delimiters; `None` (the
/// client leaves both outputs as they were) when `s` is all delimiters.
pub fn split_first<'a>(s: &'a str, delimiters: &[char]) -> Option<(&'a str, &'a str)> {
    let start = s.find(|c| !delimiters.contains(&c))?;
    let end = s[start..].find(|c| delimiters.contains(&c)).map_or(s.len(), |e| start + e);
    let rest = s[end..].find(|c| !delimiters.contains(&c)).map_or("", |r| &s[end + r..]);
    Some((&s[start..end], rest))
}

/// The key `FUN_14018e2c0` compares commands by: case-insensitive (ASCII, and a table for the rest, taken here as
/// the character's single-character lower case).
pub fn fold(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii() {
                c.to_ascii_lowercase()
            } else {
                let mut l = c.to_lowercase();
                match (l.next(), l.next()) {
                    (Some(l), None) => l,
                    _ => c,
                }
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

    fn parse(channel: u32, s: &str) -> Parsed {
        parse_input(channel, &w(s), (7, 1.0, 2.0), || 99)
    }

    #[test]
    fn printable() {
        assert!(is_printable(u16::from(b'a')) && is_printable(0x1f) && is_printable(0xa0 + 1));
        for c in [0x0a, 0x09, 0x7f, 0x85, 0xad, 0x2028, 0xfeff, 0xfffe, 0xfdd0, 0xfdef] {
            assert!(!is_printable(c), "{c:x}");
        }
        assert!(is_printable(0xfdf0));
    }

    #[test]
    fn command_channel_copies_the_text() {
        let p = parse(COMMAND_CHANNEL, "a\tb<#>");
        assert_eq!((p.text_string().as_str(), p.formats.len(), p.complete), ("a\tb<#>", 0, true));
    }

    #[test]
    fn drops_unprintable_and_keeps_unknown_tags() {
        let p = parse(4, "a\tb <P Font=\"x\">c</P> <#");
        assert_eq!(p.text_string(), "ab <P Font=\"x\">c</P> <#");
        assert!(p.formats.is_empty() && p.complete);
    }

    #[test]
    fn tags_make_formats() {
        let p = parse(4, "x<#>al<*>rp<!>y<Q1F>z<I0123456789abcdef><n><A>");
        assert_eq!(p.text_string(), "xalrpy[Q]z[I][n][A]");
        let f = &p.formats;
        assert_eq!((f[0].kind, f[0].start, f[0].end, f[0].value), (ALIEN, 1, 5, 99));
        assert_eq!((f[1].kind, f[1].start, f[1].end), (ROLE_PLAY, 3, 5));
        assert_eq!((f[2].kind, f[2].start, f[2].end, f[2].value), (QUEST, 6, 9, 0x1f));
        assert_eq!((f[3].kind, f[3].value), (ITEM_GUID, 0x0123_4567_89ab_cdef));
        assert_eq!((f[4].kind, f[4].nav), (NAV_POINT, (7, 1.0, 2.0)));
        assert_eq!((f[5].kind, f[5].value, f[5].start, f[5].end), (ARCHIVE_ARTICLE, 0, 16, 19));
        // An open range runs to 0xffff.
        assert_eq!(parse(4, "<#>a").formats[0].end, 0xffff);
    }

    #[test]
    fn stops_at_499_characters() {
        let long = "a".repeat(600);
        let p = parse(4, &long);
        assert_eq!((p.text.len(), p.complete), (MAX_INPUT, false));
        assert!(parse(4, &"a".repeat(499)).complete);
    }

    #[test]
    fn segments_cut_at_range_borders() {
        assert_eq!(
            segments(&w("plain"), &[]),
            vec![Segment { text: "plain".into(), alien: false, role_play: false, profanity: false }]
        );
        let p = parse(4, "a<#>bb<*>c<!>d");
        let s = segments(&p.text, &p.formats);
        let flags: Vec<_> = s.iter().map(|s| (s.text.as_str(), s.alien, s.role_play)).collect();
        assert_eq!(flags, [("a", false, false), ("bb", true, false), ("c", true, true), ("d", false, false)]);
        // An open range runs to the end of the text.
        let p = parse(4, "<#>xy");
        let s = segments(&p.text, &p.formats);
        assert_eq!(s.iter().map(|s| (s.text.as_str(), s.alien)).collect::<Vec<_>>(), [("xy", true)]);
    }

    #[test]
    fn profanity_ranges_are_masked() {
        let f = Format { kind: PROFANITY, start: 1, end: 3, value: 0, nav: (0, 0.0, 0.0) };
        let s = segments(&w("abcd"), &[f]);
        let got: Vec<_> = s.iter().map(|s| (s.text.as_str(), s.profanity)).collect();
        // The range garbles to what the generator, seeded with its value, draws.
        let mut rng = Lcg(0);
        let mut want = String::new();
        let mut run = 0;
        for _ in 0..2 {
            run += 1;
            if run < rng.range(3, 12) {
                want.push(char::from(b'a' + rng.range(0, 25) as u8));
            } else {
                run = 0;
                want.push(' ');
            }
        }
        assert_eq!(got, [("a", false), (want.as_str(), true), ("d", false)]);
        assert!(want.chars().all(|c| c.is_ascii_lowercase() || c == ' '));
    }

    #[test]
    fn the_generator_is_the_clients() {
        let mut rng = Lcg(0);
        assert_eq!(rng.next(), 0x3c6e_f35f);
        assert_eq!(rng.next(), 0x3c6e_f35f_u32.wrapping_mul(0x19660d).wrapping_add(0x3c6e_f35f));
        // 0x3c6ef35f / 2^32 * 10 = 2.36 -> 3 + 2.
        assert_eq!(Lcg(0).range(3, 12), 5);
    }

    #[test]
    fn garble_is_seeded_by_the_range_and_spares_other_hashes() {
        let f = |value| Format { kind: PROFANITY, start: 0, end: 8, value, nav: (0, 0.0, 0.0) };
        let a = segments(&w("badwords #tag"), &[f(1234)]);
        let b = segments(&w("badwords #tag"), &[f(1234)]);
        let c = segments(&w("badwords #tag"), &[f(98765)]);
        assert_eq!(a, b);
        assert_ne!(a[0].text, c[0].text);
        assert_eq!(a[1].text, " #tag");
    }

    #[test]
    fn split() {
        assert_eq!(split_first("  say  hello there ", WHITESPACE), Some(("say", "hello there ")));
        assert_eq!(split_first("w", WHITESPACE), Some(("w", "")));
        assert_eq!(split_first(" \t", WHITESPACE), None);
        assert_eq!(split_first("Last@Realm", REALM_DELIMITERS), Some(("Last", "Realm")));
    }
}
