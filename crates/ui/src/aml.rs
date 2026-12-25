//! AML, the markup `MLWindow:SetAML` takes:
//! `<P Font="CRB_InterfaceMedium" TextColor="UI_TextHoloBody" Align="Center">..</P>`
//! for paragraphs, `<T Font=.. TextColor=..>..</T>` for inline runs, `<BR/>`
//! for a line break. Attributes inherit from the enclosing element.
//!
//! Any other element takes the same attributes for its text (`FUN_14013f0d0`), and one with a `Link` is drawn in
//! [`LINK_COLOR`] unless it has its own `TextColor`: `<text Link="Location:19398">Ancient Tower</text>`.
//! **PROVISIONAL**: a link cannot be clicked, and `Table`, `tr` and `td` are taken as any other element.
//!
//! Parsed with a lenient tokenizer rather than an XML parser: addon strings
//! contain bare `&`, mixed quotes (`TextColor='%s'`) and unknown tags, and some
//! quest texts close a link with `< /text>` (PROVISIONAL: taken as `</text>`).
//! Text that leaves an element open (`<P Align="Right">0%` with no `</P>`, as `ChallengeLog.lua`'s
//! `DrawTierInfo` passes) draws nothing: the client walks a DOM an XML parser built (`FUN_14013f3c0`), and the real
//! client shows nothing there. **PROVISIONAL**: that the whole text is dropped, not only the open element; the
//! parser itself is not read. Closing tags in the wrong order are still taken.
//! Text that is nothing but blanks between two tags is no text (the parser's `FUN_1401a5420` passes over blanks before it looks
//! what comes): `<T>0% </T> <T>Jump</T>` has the one space inside the first element.
//! **PROVISIONAL**: inline images (`<T Image="..."/>`) are dropped.

/// The colour of an element with a `Link` (the string at `0x140c2c940`).
pub const LINK_COLOR: &str = "ff8080f0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Run {
    pub text: String,
    /// Font name, if any element set one.
    pub font: Option<String>,
    pub color: Option<String>,
    /// The `Link` of the element around it, such as `Location:19398`.
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paragraph {
    pub align: Align,
    pub runs: Vec<Run>,
    /// The `</P>` that ends the line, and the font in force there: the line is at least as high as that font's
    /// (`FUN_140140390`). `None` for a line a `<BR/>` or the text's end ends, `Some(None)` in the document's font.
    pub end: Option<Option<String>>,
}

#[derive(Debug, Clone, Default)]
struct Style {
    font: Option<String>,
    color: Option<String>,
    link: Option<String>,
    align: Align,
}

/// Parse AML into paragraphs. Text outside any `<P>` forms its own paragraphs; an element left open gives none.
pub fn parse(src: &str) -> Vec<Paragraph> {
    let mut out: Vec<Paragraph> = vec![Paragraph::default()];
    let mut stack: Vec<(String, Style)> = vec![(String::new(), Style::default())];
    let mut i = 0;
    let bytes = src.as_bytes();
    let mut text = String::new();

    let flush = |text: &mut String, out: &mut Vec<Paragraph>, style: &Style| {
        if !text.chars().all(|c| matches!(c, ' ' | '\t'..='\r')) {
            out.last_mut().unwrap().runs.push(Run {
                text: decode_entities(text),
                font: style.font.clone(),
                color: style.color.clone(),
                link: style.link.clone(),
            });
        }
        text.clear();
    };

    while i < bytes.len() {
        let starts_tag = bytes[i] == b'<'
            && (bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b'/')
                || src[i + 1..].trim_start().starts_with('/'));
        if starts_tag {
            if let Some(end) = src[i..].find('>') {
                let tag = src[i + 1..i + end].trim_start();
                let style = stack.last().unwrap().1.clone();
                flush(&mut text, &mut out, &style);
                i += end + 1;
                let closing = tag.starts_with('/');
                let self_closing = tag.ends_with('/');
                let body = tag.trim_start_matches('/').trim_end_matches('/');
                let name = body.split_whitespace().next().unwrap_or("").to_ascii_uppercase();
                if closing {
                    if let Some(pos) = stack.iter().rposition(|(n, _)| *n == name) {
                        let font = stack[pos].1.font.clone();
                        stack.truncate(pos.max(1));
                        if name == "P" {
                            out.last_mut().unwrap().end = Some(font);
                            out.push(Paragraph { align: stack.last().unwrap().1.align, ..Paragraph::default() });
                        }
                    }
                    continue;
                }
                match name.as_str() {
                    "BR" => {
                        let align = out.last().unwrap().align;
                        out.push(Paragraph { align, ..Paragraph::default() });
                    }
                    _ => {
                        let mut s = style.clone();
                        let attributes = attributes(body);
                        // The link's colour first, whatever the order: the element's `TextColor` wins.
                        if let Some((_, link)) = attributes.iter().find(|(k, _)| k.eq_ignore_ascii_case("link")) {
                            s.link = Some(link.clone());
                            s.color = Some(LINK_COLOR.to_owned());
                        }
                        for (k, v) in attributes {
                            match k.to_ascii_lowercase().as_str() {
                                "font" => s.font = Some(v),
                                "textcolor" => s.color = Some(v),
                                "align" => {
                                    s.align = match v.to_ascii_lowercase().as_str() {
                                        "center" => Align::Center,
                                        "right" => Align::Right,
                                        _ => Align::Left,
                                    }
                                }
                                _ => {}
                            }
                        }
                        // The start of a paragraph breaks no line (`FUN_14013f3c0`), only its end does (0x14013faa0): one
                        // inside another goes on in the outer one's line.
                        if name == "P" {
                            out.last_mut().unwrap().align = s.align;
                        }
                        if !self_closing {
                            stack.push((name, s));
                        }
                    }
                }
                continue;
            }
        }
        let ch = src[i..].chars().next().unwrap();
        text.push(ch);
        i += ch.len_utf8();
    }
    if stack.len() > 1 {
        log::debug!("markup leaves <{}> open, drawing nothing: {src}", stack.last().unwrap().0);
        return vec![Paragraph::default()];
    }
    let style = stack.last().unwrap().1.clone();
    flush(&mut text, &mut out, &style);
    // Drop the empty line begun by the last `</P>`; the ones that further `</P>`s ended are blank lines
    // (`FUN_140140390`). **PROVISIONAL**: a trailing `<BR/>` counts for nothing.
    while out.len() > 1 && out.last().is_some_and(|p| p.runs.is_empty() && p.end.is_none()) {
        out.pop();
    }
    out
}

/// `Name="v" Other='w'` pairs of a tag body (after the tag name).
fn attributes(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = body.split_once(char::is_whitespace).map_or("", |(_, r)| r);
    while let Some(eq) = rest.find('=') {
        let key = rest[..eq].trim().to_owned();
        let after = rest[eq + 1..].trim_start();
        let Some(q) = after.chars().next() else {
            break;
        };
        if q == '"' || q == '\'' {
            let inner = &after[1..];
            let end = inner.find(q).unwrap_or(inner.len());
            out.push((key, inner[..end].to_owned()));
            rest = inner.get(end + 1..).unwrap_or("");
        } else {
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            out.push((key, after[..end].to_owned()));
            rest = &after[end..];
        }
    }
    out
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        let semi = tail.find(';').filter(|&p| p <= 8);
        let decoded = semi.and_then(|p| match &tail[1..p] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            e if e.starts_with("#x") => u32::from_str_radix(&e[2..], 16).ok().and_then(char::from_u32),
            e if e.starts_with('#') => e[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        });
        match (decoded, semi) {
            (Some(c), Some(p)) => {
                out.push(c);
                rest = &tail[p + 1..];
            }
            _ => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The plain text of AML (runs joined, paragraphs on separate lines).
pub fn plain_text(src: &str) -> String {
    parse(src)
        .iter()
        .map(|p| p.runs.iter().map(|r| r.text.as_str()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_end_of_a_paragraph_breaks_the_line() {
        let lines = |src: &str| -> Vec<String> {
            parse(src).iter().map(|p| p.runs.iter().map(|r| r.text.as_str()).collect()).collect()
        };
        assert_eq!(lines("<P>a</P><P>b</P>"), ["a", "b"]);
        // The inner one goes on in the line, and the outer one's end leaves a blank line.
        assert_eq!(lines("<P>Faction:<P>Dominion</P></P>"), ["Faction:Dominion", ""]);
        assert_eq!(lines("a<P>b</P>c"), ["ab", "c"]);
    }

    #[test]
    fn blanks_between_tags_are_no_text() {
        let runs = |src: &str| -> Vec<Vec<String>> {
            parse(src).iter().map(|p| p.runs.iter().map(|r| r.text.clone()).collect()).collect()
        };
        // The quest tracker's percent of an objective (`QuestTracker_BuildText`, "$1n $2n").
        assert_eq!(runs("<T Font=\"S\">0% </T> <T Font=\"S\">Jump</T>"), [["0% ", "Jump"]]);
        assert_eq!(runs(" <P>a</P>\n\t<P>b</P>\n"), [["a"], ["b"]]);
        assert_eq!(runs("<T>a</T> b <T> </T>"), [["a", " b "]]);
        // A line of blanks is an empty one, in its own font.
        let p = parse("<P>a</P><P Font=\"Big\"> </P>");
        assert_eq!((p.len(), p[1].runs.len(), &p[1].end), (2, 0, &Some(Some("Big".to_owned()))));
        // The blanks an entity or a no-break space writes are text.
        assert_eq!(runs("<T>&nbsp;</T><T>&#32;</T>"), [["\u{a0}", " "]]);
    }

    #[test]
    fn login_realm_message() {
        let p = parse("<T Font=\"CRB_Interface10_B\" TextColor=\"BurntYellow\">Server up\nAll good\n</T>");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].runs[0].font.as_deref(), Some("CRB_Interface10_B"));
        assert_eq!(p[0].runs[0].color.as_deref(), Some("BurntYellow"));
        assert_eq!(p[0].runs[0].text, "Server up\nAll good\n");
    }

    #[test]
    fn paragraphs_inherit_and_align() {
        let p = parse(
            r#"<P Align="Center" Font="CRB_InterfaceMedium" TextColor='ff00ff00'>A <T TextColor="red">B</T> &amp; C</P><P>D<BR/>E</P>tail"#,
        );
        assert_eq!(p.len(), 4, "{p:#?}");
        assert_eq!(p[0].align, Align::Center);
        assert_eq!(p[0].runs.len(), 3);
        assert_eq!(p[0].runs[1].color.as_deref(), Some("red"));
        assert_eq!(p[0].runs[1].font.as_deref(), Some("CRB_InterfaceMedium"));
        assert_eq!(p[0].runs[2].text, " & C");
        assert_eq!(p[1].runs[0].text, "D");
        assert_eq!(p[2].runs[0].text, "E");
        assert_eq!(p[3].runs[0].text, "tail");
        assert_eq!(plain_text("<P>x</P><P>y</P>"), "x\ny");
    }

    #[test]
    fn a_link_takes_its_own_colour() {
        // Quest 3480's summary, in the paragraph QuestLog.lua puts it in.
        let p = parse(
            "<P Font=\"CRB_InterfaceMedium\" TextColor=\"UI_TextHoloBodyCyan\">near the \
             <text Link=\"Location:19398\">Ancient Tower</text>.</P>",
        );
        assert_eq!(p.len(), 1);
        let runs: Vec<_> = p[0].runs.iter().map(|r| (r.text.as_str(), r.color.as_deref(), r.link.as_deref())).collect();
        let cyan = Some("UI_TextHoloBodyCyan");
        let link = ("Ancient Tower", Some(LINK_COLOR), Some("Location:19398"));
        assert_eq!(runs, [("near the ", cyan, None), link, (".", cyan, None)]);
        assert_eq!(p[0].runs[1].font.as_deref(), Some("CRB_InterfaceMedium"));

        let p = parse("<text Link =\"Schematic:7\" TextColor=\"red\">A</text>, <text Link=\"location:1\">B< /text>, C");
        let runs: Vec<_> = p[0].runs.iter().map(|r| (r.text.as_str(), r.color.as_deref())).collect();
        assert_eq!(runs, [("A", Some("red")), (", ", None), ("B", Some(LINK_COLOR)), (", C", None)]);
    }

    #[test]
    fn an_element_left_open_draws_nothing() {
        // `ChallengeLog.lua`'s progress of a challenge with one tier.
        assert_eq!(plain_text("<P Font=\"CRB_InterfaceSmall\" TextColor=\"UI_TextHoloBody\" Align=\"Right\">0%"), "");
        assert_eq!(parse("<P>a</P><P>b"), [Paragraph::default()]);
        assert_eq!(plain_text("<P>a<BR>b</P>"), "a\nb");
    }

    #[test]
    fn lenient_with_bad_input() {
        let p = parse("a < b & c <Unknown>d</Unknown> &#65;");
        assert_eq!(plain_text("a &bogus; b"), "a &bogus; b");
        assert_eq!(p[0].runs.iter().map(|r| r.text.as_str()).collect::<String>(), "a < b & c d A");
    }
}
