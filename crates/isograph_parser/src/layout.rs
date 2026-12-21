#[derive(Clone, Copy)]
pub(crate) enum Layout {
    Plain,
    SpaceBefore,
    SpaceAfter,
    Spaced,
    OwnLine,
    Separator,
    Open(Group),
    Close,
    ClosePadded,
}

#[derive(Clone, Copy)]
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
    use Layout::{Close, ClosePadded, Open, OwnLine, Separator, SpaceAfter, SpaceBefore, Spaced};
    match (previous, next) {
        (_, Separator) => Gap::None,
        (OwnLine, _) | (_, OwnLine) => Gap::Line,
        (Open(_) | Separator, _) | (_, Close | ClosePadded) if matches!(group, Group::Block) => {
            Gap::Line
        }
        (Open(_), Close | ClosePadded) => Gap::None,
        (Open(Group::Padded) | Separator, _) | (_, ClosePadded) => Gap::Space,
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
        if matches!(layout, Layout::Close | Layout::ClosePadded)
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
                        && !fits(out.as_str(), width, layout, tokens.clone()) =>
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
    mut previous: Layout,
    tokens: impl Iterator<Item = (Layout, &'a str)>,
) -> bool {
    let mut column = out
        .chars()
        .rev()
        .take(width + 1)
        .take_while(|c| *c != '\n')
        .count();
    let mut depth = 1;
    for (layout, text) in tokens {
        if matches!(layout, Layout::Close | Layout::ClosePadded) {
            if depth == 0 || (depth == 1 && matches!(previous, Layout::Open(_))) {
                break;
            }
            depth -= 1;
        }
        match gap(previous, layout, Group::Inline) {
            Gap::None => {}
            Gap::Space => column += 1,
            Gap::Line => break,
        }
        column += text.chars().count();
        if column > width || text.contains(['\r', '\n']) {
            return false;
        }
        if depth == 0
            && matches!(
                layout,
                Layout::Separator | Layout::Open(Group::Block | Group::Compact | Group::Padded)
            )
        {
            break;
        }
        if matches!(layout, Layout::Open(_)) {
            depth += 1;
        }
        previous = layout;
    }
    true
}
