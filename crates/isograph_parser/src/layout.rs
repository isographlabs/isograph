use prelude::Postfix;

use crate::Spacing;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    Plain,
    /// No space on either side, unless the neighbor asks for one.
    Tight,
    SpaceBefore,
    SpaceAfter,
    Spaced,
    OwnLine,
    Separator,
    BlankLine,
    /// The space is the one after the comment.
    Comment(Spacing),
    Open(Group),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Inline,
    Block,
    Compact,
    Padded,
}

enum Gap {
    Inline(&'static str),
    Line,
    BlankLine,
}

fn gap(previous: Layout, next: Layout, group: Group) -> Gap {
    use Layout::{
        BlankLine, Close, Comment, Open, OwnLine, Plain, Separator, SpaceAfter, SpaceBefore, Spaced,
    };
    match (previous, next) {
        (Comment(Spacing::SameLine), _) => Gap::Inline(" "),
        (Comment(Spacing::NextLine), _) => Gap::Line,
        (Comment(Spacing::BlankLine), _) => Gap::BlankLine,
        (_, Separator | BlankLine) => Gap::Inline(""),
        (BlankLine, _) if matches!(group, Group::Block) => Gap::BlankLine,
        (OwnLine, _) | (_, OwnLine) => Gap::Line,
        (Open(_) | Separator, _) | (_, Close) if matches!(group, Group::Block) => Gap::Line,
        (Open(_), Close) => Gap::Inline(""),
        (Open(_), _) | (_, Close) if matches!(group, Group::Padded) => Gap::Inline(" "),
        (Separator | BlankLine, _) => Gap::Inline(", "),
        (Open(_), _) | (_, Close | Open(Group::Inline)) | (Spaced, Open(Group::Compact)) => {
            Gap::Inline("")
        }
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded))
        | (Close, Plain) => Gap::Inline(" "),
        _ => Gap::Inline(""),
    }
}

#[derive(Clone, Copy)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

impl LineEnding {
    pub fn of_file(text: &str) -> Self {
        match text.find(['\r', '\n']) {
            Some(i) if text[i..].starts_with("\r\n") => Self::CrLf,
            Some(i) if text[i..].starts_with('\r') => Self::Cr,
            _ => Self::Lf,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Cr => "\r",
        }
    }
}

pub(crate) fn render<'a>(
    mut tokens: impl Iterator<Item = (Layout, &'a str)> + Clone,
    width: usize,
    line_ending: LineEnding,
    initial_indent: &str,
    host_width: Option<usize>,
) -> String {
    let newline = line_ending.as_str();
    let mut out = String::new();
    let mut groups = Vec::new();
    let mut indent = 0;
    let mut previous = None;
    while let Some((layout, text)) = tokens.next() {
        let parent = groups.last().copied().unwrap_or(Group::Block);
        if matches!(layout, Layout::Close)
            && let Some(Group::Block) = groups.pop()
        {
            indent -= 1;
        }
        match previous.map_or(Gap::Inline(""), |previous| gap(previous, layout, parent)) {
            Gap::Inline(separator) => out.push_str(separator),
            line @ (Gap::Line | Gap::BlankLine) => {
                if matches!(line, Gap::BlankLine) {
                    out.push_str(newline);
                }
                out.push_str(newline);
                out.push_str(initial_indent);
                (0..indent).for_each(|_| out.push_str("  "));
            }
        }
        out.push_str(text);
        if let Layout::Open(style) = layout {
            let available = if groups.is_empty() {
                host_width.map_or(0, |host| width.saturating_sub(host))
            } else {
                width
            };
            let group = match style {
                Group::Compact | Group::Padded
                    if matches!(parent, Group::Block)
                        && !fits(out.as_str(), available, style, tokens.clone(), &mut groups) =>
                {
                    Group::Block
                }
                _ => style,
            };
            if matches!(group, Group::Block) {
                indent += 1;
            }
            groups.push(group);
        }
        previous = match (previous, layout) {
            // Without a blank line, a description that ends one item reads as
            // the heading of the next.
            (Some(Layout::OwnLine), Layout::Separator) => Layout::BlankLine,
            _ => layout,
        }
        .wrap_some();
    }
    out
}

// Include the suffix up to the next independent break opportunity.
fn fits<'a>(
    out: &str,
    width: usize,
    first: Group,
    tokens: impl Iterator<Item = (Layout, &'a str)>,
    groups: &mut Vec<Group>,
) -> bool {
    let mut tokens = tokens.peekable();
    if matches!(tokens.peek(), Some((Layout::Close, _))) {
        return true;
    }
    let mut column = out
        .chars()
        .rev()
        .take(width + 1)
        .take_while(|c| !matches!(c, '\r' | '\n'))
        .map(char_width)
        .sum::<usize>();
    let mut previous = Layout::Open(first);
    let depth = groups.len();
    groups.push(first);
    let fits = loop {
        let Some((layout, text)) = tokens.next() else {
            break true;
        };
        let group = groups.last().copied().unwrap_or(Group::Block);
        if matches!(layout, Layout::Close) {
            if groups.len() == depth {
                break true;
            }
            groups.pop();
        }
        match gap(previous, layout, group) {
            Gap::Inline(separator) => column += separator.len(),
            // A description needs a line of its own in the group.
            Gap::Line | Gap::BlankLine => break groups.len() == depth,
        }
        if let Some((prefix, _)) = text.split_once(['\r', '\n']) {
            break groups.len() == depth && column + line_width(prefix) <= width;
        }
        column += line_width(text);
        if column > width {
            break false;
        }
        if groups.len() == depth {
            match layout {
                Layout::Separator | Layout::BlankLine | Layout::Open(Group::Block) => break true,
                Layout::Open(Group::Compact | Group::Padded)
                    if !matches!(tokens.peek(), Some((Layout::Close, _))) =>
                {
                    break true;
                }
                _ => {}
            }
        }
        if let Layout::Open(style) = layout {
            groups.push(style);
        }
        previous = layout;
    };
    groups.truncate(depth);
    fits
}

pub fn line_width(line: &str) -> usize {
    line.chars().map(char_width).sum()
}

fn char_width(c: char) -> usize {
    if c == '\t' { 2 } else { 1 }
}
