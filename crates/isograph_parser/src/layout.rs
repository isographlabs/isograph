#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    Plain,
    SpaceBefore,
    SpaceAfter,
    Spaced,
    OwnLine,
    Separator,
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
    None,
    Space,
    Line,
}

fn gap(previous: Layout, next: Layout, group: Group) -> Gap {
    use Layout::{Close, Open, OwnLine, Separator, SpaceAfter, SpaceBefore, Spaced};
    match (previous, next) {
        (_, Separator) => Gap::None,
        (OwnLine, _) | (_, OwnLine) => Gap::Line,
        (Open(_) | Separator, _) | (_, Close) if matches!(group, Group::Block) => Gap::Line,
        (Open(_), Close) => Gap::None,
        (Open(_), _) | (_, Close) if matches!(group, Group::Padded) => Gap::Space,
        (Separator, _) => Gap::Space,
        (Open(_), _) | (_, Close | Open(Group::Inline)) => Gap::None,
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded)) => Gap::Space,
        _ => Gap::None,
    }
}

pub(crate) fn render<'a>(
    mut tokens: impl Iterator<Item = (Layout, &'a str)> + Clone,
    width: usize,
) -> String {
    let mut out = String::new();
    let mut groups = Vec::new();
    let mut indent = 1;
    let mut previous = Layout::OwnLine;
    while let Some((layout, text)) = tokens.next() {
        let parent = groups.last().copied().unwrap_or(Group::Block);
        if matches!(layout, Layout::Close)
            && let Some(Group::Block) = groups.pop()
        {
            indent -= 1;
        }
        match gap(previous, layout, parent) {
            Gap::None => {}
            Gap::Space => out.push(' '),
            Gap::Line => {
                out.push('\n');
                (0..indent).for_each(|_| out.push_str("  "));
            }
        }
        out.push_str(text);
        if let Layout::Open(style) = layout {
            let group = match style {
                Group::Compact | Group::Padded
                    if matches!(parent, Group::Block)
                        && !fits(out.as_str(), width, style, tokens.clone(), &mut groups) =>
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
        previous = layout;
    }
    out.push('\n');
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
        .take_while(|c| *c != '\n')
        .count();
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
            Gap::None => {}
            Gap::Space => column += 1,
            Gap::Line => break true,
        }
        if let Some((prefix, _)) = text.split_once(['\r', '\n']) {
            break groups.len() == depth && column + prefix.chars().count() <= width;
        }
        column += text.chars().count();
        if column > width {
            break false;
        }
        if groups.len() == depth {
            match layout {
                Layout::Separator | Layout::Open(Group::Block) => break true,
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
