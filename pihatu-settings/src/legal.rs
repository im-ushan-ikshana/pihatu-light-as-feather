//! The legal texts, which are the files in the project's root, and just enough Markdown to show
//! them: Studio does, and so does the website, whose pages `tests/site.rs` writes.

pub const TERMS: &str = include_str!("../../TERMS.md");
pub const PRIVACY: &str = include_str!("../../PRIVACY.md");
pub const LICENCE: &str = include_str!("../../LICENSE");

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// 1 for the title, 2 for a section, and so on.
    Heading(usize, String),
    Paragraph(String),
    /// An entry of a list.
    Item(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span<'a> {
    Plain(&'a str),
    Strong(&'a str),
    Emphasis(&'a str),
    Code(&'a str),
    Link { text: &'a str, to: &'a str },
}

impl<'a> Span<'a> {
    pub fn text(self) -> &'a str {
        match self {
            Self::Plain(text) | Self::Strong(text) | Self::Emphasis(text) | Self::Code(text) => {
                text
            }
            Self::Link { text, .. } => text,
        }
    }
}

pub fn blocks(markdown: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    // Whether the next line goes on with the last block.
    let mut open = false;
    for line in markdown.lines().map(str::trim_end) {
        let text = line.trim_start();
        let level = text.bytes().take_while(|&b| b == b'#').count();
        if text.is_empty() {
            open = false;
        } else if level > 0 {
            blocks.push(Block::Heading(level, text[level..].trim().to_owned()));
            open = false;
        } else if let Some(item) = text.strip_prefix("- ") {
            blocks.push(Block::Item(item.to_owned()));
            open = true;
        } else if let (true, Some(Block::Paragraph(last) | Block::Item(last))) =
            (open, blocks.last_mut())
        {
            last.push(' ');
            last.push_str(text);
        } else {
            blocks.push(Block::Paragraph(text.to_owned()));
            open = true;
        }
    }
    blocks
}

pub fn spans(text: &str) -> Vec<Span<'_>> {
    let mut spans = Vec::new();
    let (mut rest, mut plain) = (text, 0);
    while plain < rest.len() {
        let Some((span, length)) = marked(&rest[plain..]) else {
            plain += rest[plain..].chars().next().map_or(1, char::len_utf8);
            continue;
        };
        if plain > 0 {
            spans.push(Span::Plain(&rest[..plain]));
        }
        spans.push(span);
        rest = &rest[plain + length..];
        plain = 0;
    }
    if !rest.is_empty() {
        spans.push(Span::Plain(rest));
    }
    spans
}

/// What starts right here, if anything does, and how long it is with its marks.
fn marked(text: &str) -> Option<(Span<'_>, usize)> {
    let between = |mark: &str| {
        let inner = text.strip_prefix(mark)?;
        let inner = &inner[..inner.find(mark)?];
        (!inner.is_empty() && !inner.starts_with(' '))
            .then_some((inner, inner.len() + 2 * mark.len()))
    };
    if let Some((inner, length)) = between("**") {
        return Some((Span::Strong(inner), length));
    }
    if let Some((inner, length)) = between("*") {
        return Some((Span::Emphasis(inner), length));
    }
    if let Some((inner, length)) = between("`") {
        return Some((Span::Code(inner), length));
    }
    let (inner, after) = text.strip_prefix('[')?.split_once("](")?;
    let (to, _) = after.split_once(')')?;
    (!inner.contains(']')).then_some((Span::Link { text: inner, to }, inner.len() + to.len() + 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_what_the_texts_use() {
        let read = blocks("# A\n\nOne\ntwo.\n- x\n  y\n- z\n\n## B\n");
        let text = |text: &str| text.to_owned();
        assert_eq!(
            read,
            [
                Block::Heading(1, text("A")),
                Block::Paragraph(text("One two.")),
                Block::Item(text("x y")),
                Block::Item(text("z")),
                Block::Heading(2, text("B")),
            ]
        );
        assert_eq!(
            spans("Say **yes** to `x*y`, [ශ්‍රී](a.md) *now* 2 * 3"),
            [
                Span::Plain("Say "),
                Span::Strong("yes"),
                Span::Plain(" to "),
                Span::Code("x*y"),
                Span::Plain(", "),
                Span::Link {
                    text: "ශ්‍රී",
                    to: "a.md"
                },
                Span::Plain(" "),
                Span::Emphasis("now"),
                Span::Plain(" 2 * 3"),
            ]
        );
        for odd in ["**", "*", "[a](", "[a]", "`", "", "a ** b **"] {
            let back: String = spans(odd).iter().map(|span| span.text()).collect();
            assert_eq!(back, odd);
        }
    }

    #[test]
    fn nothing_is_left_unread() {
        for text in [TERMS, PRIVACY, LICENCE] {
            assert!(blocks(text).len() > 3);
            for unknown in ["```", "\n|", "\n>", "\n1. ", "![", "<"] {
                assert!(
                    !text.contains(unknown),
                    "{unknown:?} would be shown as it is"
                );
            }
        }
    }
}
