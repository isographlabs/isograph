use common_lang_types::{Diagnostic, LiteralSpan};
use intern::string_key::Intern;
use nonempty::NonEmpty;
use prelude::Postfix;
use safe_peekable::{IntoSafePeekable, Peek, SafePeekable};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::layout::{Group, Layout};
use crate::{
    BracketKind, ChunkContentItem, ChunkedGroup, ChunkedLevel, Expectation, ExpectedFound, Found,
    IsographSemanticToken, NonBracketToken, NonBracketTokenKind, RecordedToken, SlotEnd,
};

type ChunkContents<'a> = &'a NonEmpty<WithSpan<ChunkContentItem>>;

#[derive(Clone)]
enum ContentIter<'a> {
    Slice(std::slice::Iter<'a, WithSpan<ChunkContentItem>>),
    Chunk(ChunkItems<'a>),
}

#[derive(Clone)]
struct ChunkItems<'a> {
    items: <ChunkContents<'a> as IntoIterator>::IntoIter,
    /// The chunk on the next line, whose items follow.
    next_line: Option<ChunkContents<'a>>,
}

impl<'a> Iterator for ChunkItems<'a> {
    type Item = &'a WithSpan<ChunkContentItem>;

    fn next(&mut self) -> Option<Self::Item> {
        self.items.next().or_else(|| {
            self.items = self.next_line.take()?.into_iter();
            self.items.next()
        })
    }
}

/// Whether a string at the start of the next line belongs to the item.
#[derive(Clone, Copy)]
pub(crate) enum NextLine {
    /// The rest of the item, which has no description on its own line.
    PartOfItem,
    ItsOwnItem,
}

impl<'a> Iterator for ContentIter<'a> {
    type Item = &'a WithSpan<ChunkContentItem>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            ContentIter::Slice(iter) => iter.next(),
            ContentIter::Chunk(iter) => iter.next(),
        }
    }
}

pub(crate) enum GroupKind {
    Parenthesis,
    Bracket,
    Angle,
    Brace,
    SelectionSet,
    Record,
}

impl GroupKind {
    fn delimiters(self, children: &ChunkedLevel) -> (BracketKind, IsographSemanticToken, Group) {
        use IsographSemanticToken as Token;
        match self {
            Self::Parenthesis => (BracketKind::Parenthesis, Token::Parenthesis, Group::Compact),
            Self::Bracket => (BracketKind::Bracket, Token::Bracket, Group::Compact),
            Self::Angle => (BracketKind::Angle, Token::AngleBracket, Group::Inline),
            Self::SelectionSet if children.0.is_empty() => {
                (BracketKind::Brace, Token::Brace, Group::Padded)
            }
            Self::Brace | Self::SelectionSet => (BracketKind::Brace, Token::Brace, Group::Block),
            Self::Record => (BracketKind::Brace, Token::Brace, Group::Padded),
        }
    }
}

/// What stands before the next item.
#[derive(Clone, Copy)]
enum Previous<'a> {
    Start(u32),
    Item(&'a WithSpan<ChunkContentItem>),
}

impl Previous<'_> {
    fn end(self) -> u32 {
        match self {
            Self::Start(offset) => offset,
            Self::Item(item) => item.location.end,
        }
    }
}

/// An unclosed bracket has an error of its own.
fn is_unclosed(item: &ChunkContentItem) -> Option<()> {
    matches!(
        item,
        ChunkContentItem::Group(ChunkedGroup { closing: None, .. })
            | ChunkContentItem::UnclosedAngle(_)
    )
    .to_option()
}

impl SlotEnd {
    /// The end of a slot whose last item is `item`.
    pub(crate) fn after(item: &ChunkContentItem) -> Self {
        match is_unclosed(item) {
            Some(()) => Self::UnclosedBracket,
            None => Self::Separator,
        }
    }
}

pub(crate) struct ItemCursor<'a> {
    items: SafePeekable<ContentIter<'a>>,
    previous: Previous<'a>,
    /// A part that the grammar accepts in front of the next item and that is
    /// not there.
    optional: Option<Expectation>,
    next_line: NextLine,
    text: &'a str,
    tokens: &'a mut Vec<RecordedToken>,
    errors: &'a mut Vec<Diagnostic<LiteralSpan>>,
}

pub(crate) struct CursorPeek<'c, 'a> {
    peek: Peek<'c, &'a WithSpan<ChunkContentItem>>,
    previous: &'c mut Previous<'a>,
    optional: &'c mut Option<Expectation>,
    tokens: &'c mut Vec<RecordedToken>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct TokenText<'a> {
    pub location: Span,
    // This is the whole literal, and `location` indexes into it.
    text: &'a str,
}

impl<'a> TokenText<'a> {
    pub(crate) fn text(self) -> &'a str {
        &self.text[self.location.as_usize_range()]
    }

    pub(crate) fn exclude_ends(self, n: u32) -> TokenText<'a> {
        TokenText {
            location: Span::new(self.location.start + n, self.location.end - n),
            text: self.text,
        }
    }

    pub(crate) fn interned<T: From<intern::string_key::StringKey>>(self) -> WithSpan<T> {
        self.text().intern().to::<T>().with_span(self.location)
    }
}

pub(crate) struct ChunkStream<'a>(ItemCursor<'a>);

impl<'a> ChunkStream<'a> {
    pub(crate) fn new(
        contents: &'a [WithSpan<ChunkContentItem>],
        text: &'a str,
        tokens: &'a mut Vec<RecordedToken>,
        errors: &'a mut Vec<Diagnostic<LiteralSpan>>,
    ) -> Self {
        Self::from_iter(
            ContentIter::Slice(contents.iter()),
            Previous::Start(match contents.first() {
                Some(item) => item.location.start,
                None => 0,
            }),
            text,
            tokens,
            errors,
        )
    }

    fn from_iter(
        items: ContentIter<'a>,
        previous: Previous<'a>,
        text: &'a str,
        tokens: &'a mut Vec<RecordedToken>,
        errors: &'a mut Vec<Diagnostic<LiteralSpan>>,
    ) -> Self {
        ChunkStream(ItemCursor {
            previous,
            optional: None,
            next_line: NextLine::PartOfItem,
            items: items.safe_peekable(),
            text,
            tokens,
            errors,
        })
    }

    pub(crate) fn cursor(&mut self) -> &mut ItemCursor<'a> {
        &mut self.0
    }

    pub(crate) fn tokens(&mut self) -> &mut Vec<RecordedToken> {
        self.0.tokens
    }

    pub(crate) fn next_line(&self) -> NextLine {
        self.0.next_line
    }

    pub(crate) fn require_end(&mut self) -> Result<(), ()> {
        self.0.items.peek().map_or(().wrap_ok(), |_| ().wrap_err())
    }

    pub(crate) fn remaining_contents(&mut self) -> Option<NonEmpty<WithSpan<ChunkContentItem>>> {
        let first = self.0.items.next()?;
        NonEmpty {
            head: first.clone(),
            tail: self.0.items.by_ref().cloned().collect(),
        }
        .wrap_some()
    }
}

impl<'a> ItemCursor<'a> {
    pub(crate) fn consume_line_breaks(&mut self) {
        while let Some(peek) = self.peek() {
            match peek.view().item.reference() {
                ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::LineBreak)) => {
                    peek.advance();
                }
                _ => break,
            }
        }
    }

    pub(crate) fn tokens(&mut self) -> &mut Vec<RecordedToken> {
        self.tokens
    }

    pub(crate) fn peek_kind_after_next(&mut self) -> Option<&'a ChunkContentItem> {
        self.peek_kinds_after_next().next()
    }

    pub(crate) fn peek_kinds_after_next(
        &mut self,
    ) -> impl Iterator<Item = &'a ChunkContentItem> + use<'a> {
        self.items.after_next().map(|item| item.item.reference())
    }

    pub(crate) fn peek(&mut self) -> Option<CursorPeek<'_, 'a>> {
        CursorPeek {
            peek: self.items.peek()?,
            previous: &mut self.previous,
            optional: &mut self.optional,
            tokens: self.tokens,
        }
        .wrap_some()
    }

    pub(crate) fn consume_keyword(
        &mut self,
        word: &'static str,
        token: IsographSemanticToken,
    ) -> Option<Span> {
        let text = self.text;
        let peek = self.peek()?;
        let item = peek.view();
        if !matches!(
            item.item,
            ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Identifier))
        ) || &text[item.location.as_usize_range()] != word
        {
            return None;
        }
        peek.commit(token).location.wrap_some()
    }

    pub(crate) fn consume_token_if(
        &mut self,
        kind: NonBracketTokenKind,
        token: IsographSemanticToken,
    ) -> Option<TokenText<'a>> {
        let peek = self.peek()?;
        match peek.view().item.reference() {
            ChunkContentItem::NonBracket(found) if found.0 == kind => {}
            _ => return None,
        }
        let location = peek.commit(token).location;
        TokenText {
            location,
            text: self.text,
        }
        .wrap_some()
    }

    /// An item has one description, so a string on the line after it is an item
    /// of its own.
    pub(crate) fn consume_description_token(
        &mut self,
        kind: NonBracketTokenKind,
    ) -> Option<TokenText<'a>> {
        let after = self.items.after_next();
        let description = self.consume_token_if(kind, IsographSemanticToken::Description)?;
        if let ContentIter::Chunk(ChunkItems {
            items,
            next_line: Some(_),
        }) = after
        {
            let own_line = ChunkItems {
                items,
                next_line: None,
            };
            self.items = ContentIter::Chunk(own_line).safe_peekable();
            self.next_line = NextLine::ItsOwnItem;
        }
        description.wrap_some()
    }

    pub(crate) fn consume_group_if<R>(
        &mut self,
        kind: GroupKind,
        parse_inside: impl FnOnce(&mut Self, &'a WithSpan<ChunkedLevel>) -> R,
    ) -> Option<WithSpan<R>> {
        let peek = self.peek()?;
        let item = peek.view();
        let ChunkContentItem::Group(group) = item.item.reference() else {
            return None;
        };
        let (kind, token, style) = kind.delimiters(group.children.item.reference());
        if group.opening.item.0 != kind {
            return None;
        }
        let location = item.location;
        let children = group.children.reference();
        peek.advance();
        self.tokens.push(RecordedToken::with_layout(
            token,
            group.opening.location,
            Layout::Open(style),
        ));
        let inside = parse_inside(self, children);
        if let Some(closing) = group.closing {
            self.tokens.push(RecordedToken::with_layout(
                token,
                closing.location,
                Layout::Close,
            ));
        }
        inside.with_span(location).wrap_some()
    }

    pub(crate) fn accepts(&mut self, optional: Expectation) {
        self.optional = optional.wrap_some();
    }

    /// The end of a slot that ends behind the last consumed item.
    pub(crate) fn slot_end(&self) -> SlotEnd {
        match self.previous {
            Previous::Start(_) => SlotEnd::Separator,
            Previous::Item(item) => SlotEnd::after(item.item.reference()),
        }
    }

    /// Reports nothing right behind an unclosed bracket, which holds everything
    /// after it.
    pub(crate) fn report_error(&mut self, error: Diagnostic<LiteralSpan>) {
        if let Previous::Item(item) = self.previous
            && is_unclosed(item.item.reference()).is_some()
        {
            return;
        }
        self.errors.push(error);
    }

    pub(crate) fn report_leftover(
        &mut self,
        expected: Expectation,
        first: &WithSpan<ChunkContentItem>,
    ) {
        if is_unclosed(first.item.reference()).is_some()
            || self
                .errors
                .last()
                .is_some_and(|error| error.location.0 == first.location)
        {
            return;
        }
        self.report_error(self.expected_at(expected, first));
    }

    pub(crate) fn stream_chunk<'c>(
        &'c mut self,
        contents: ChunkContents<'c>,
        next_line: Option<ChunkContents<'c>>,
    ) -> ChunkStream<'c> {
        ChunkStream::from_iter(
            ContentIter::Chunk(ChunkItems {
                items: contents.into_iter(),
                next_line,
            }),
            Previous::Start(contents.first().location.start),
            self.text,
            self.tokens,
            self.errors,
        )
    }

    pub(crate) fn expected(&mut self, expected: Expectation) -> Diagnostic<LiteralSpan> {
        match self.items.peek() {
            None => Diagnostic::new(
                ExpectedFound::new(expected, Found::EndOfChunk).to_string(),
                LiteralSpan(self.end_span()),
            ),
            Some(peek) => {
                let item = peek.view().dereference();
                self.expected_at(expected, item)
            }
        }
    }

    fn expected_at(
        &self,
        expected: Expectation,
        item: &WithSpan<ChunkContentItem>,
    ) -> Diagnostic<LiteralSpan> {
        let expected_found = ExpectedFound {
            optional: self.optional,
            expected,
            found: Found::from(item.item.reference()),
        };
        Diagnostic::new(expected_found.to_string(), LiteralSpan(item.location))
    }

    pub(crate) fn require_token(
        &mut self,
        kind: NonBracketTokenKind,
        token: IsographSemanticToken,
    ) -> Result<TokenText<'a>, ()> {
        self.consume_token_if(kind, token).ok_or(())
    }

    pub(crate) fn require_group<R>(
        &mut self,
        kind: GroupKind,
        parse_inside: impl FnOnce(&mut Self, &'a WithSpan<ChunkedLevel>) -> R,
    ) -> Result<WithSpan<R>, ()> {
        self.consume_group_if(kind, parse_inside).ok_or(())
    }

    pub(crate) fn spanning<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, Diagnostic<LiteralSpan>>,
    ) -> Result<WithSpan<T>, Diagnostic<LiteralSpan>> {
        let start = match self.items.peek() {
            Some(peek) => peek.view().location.start,
            None => self.previous.end(),
        };
        let before = self.previous.end();
        let value = parse(self)?;
        let end = self.previous.end();
        let span = if end == before {
            Span::new(before, before)
        } else {
            Span::new(start, end)
        };
        value.with_span(span).wrap_ok()
    }

    /// The empty span after the last consumed item that is not a line break.
    fn end_span(&self) -> Span {
        let consumed = &self.text[..self.previous.end() as usize];
        let end = consumed.trim_end().len();
        Span::from_usize(end, end)
    }
}

impl<'c, 'a> CursorPeek<'c, 'a> {
    pub(crate) fn view(&self) -> &'a WithSpan<ChunkContentItem> {
        self.peek.view().dereference()
    }

    fn take_item(self) -> (&'c mut Vec<RecordedToken>, &'a WithSpan<ChunkContentItem>) {
        let item = self.peek.commit();
        *self.previous = Previous::Item(item);
        *self.optional = None;
        (self.tokens, item)
    }

    pub(crate) fn advance(self) -> &'a WithSpan<ChunkContentItem> {
        self.take_item().1
    }

    pub(crate) fn commit(self, token: IsographSemanticToken) -> &'a WithSpan<ChunkContentItem> {
        let (tokens, item) = self.take_item();
        let span = match item.item.reference() {
            ChunkContentItem::NonBracket(_) => item.location,
            ChunkContentItem::UnclosedAngle(opening) => opening.0,
            ChunkContentItem::Group(group) => group.opening.location,
        };
        tokens.push(RecordedToken::new(token, span));
        item
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, LiteralSpan};
    use prelude::Postfix;
    use span::{Span, WithGenericLocation, WithSpan};

    use super::{ChunkStream, GroupKind, RecordedToken, TokenText};
    use crate::{
        BracketKind, ChunkedRoot, DeclarationOrReference, Expectation, Found,
        IsographSemanticToken, NonBracketTokenKind, OpenBracket, chunk, match_brackets,
        parsed_items::span_of, tokenize,
    };

    fn chunked(text: &str) -> WithSpan<ChunkedRoot> {
        let (brackets, bracket_errors) = match_brackets(tokenize(text), text.len() as u32);
        assert!(bracket_errors.is_empty(), "for literal {text:?}");
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![], "for literal {text:?}");
        tree
    }

    fn token_text<'a>(text: &'a str, pattern: &str) -> TokenText<'a> {
        TokenText {
            location: span_of(text, pattern),
            text,
        }
    }

    fn expected(expectation: Expectation, found: Found, span: Span) -> Diagnostic<LiteralSpan> {
        Diagnostic::new(
            crate::parsed_items::expected(expectation, found),
            LiteralSpan(span),
        )
    }

    fn token(kind: NonBracketTokenKind) -> Expectation {
        Expectation::Token(kind)
    }

    fn stream_of<'a>(
        tree: &'a WithSpan<crate::ChunkedRoot>,
        text: &'a str,
        tokens: &'a mut Vec<RecordedToken>,
        errors: &'a mut Vec<Diagnostic<LiteralSpan>>,
    ) -> ChunkStream<'a> {
        ChunkStream::new(tree.item.0.as_slice(), text, tokens, errors)
    }

    #[test]
    fn consume_token_if_matches_the_next_identifier_and_skips_the_wrong_kind() {
        let text = "foo bar";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(
            cursor.consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            token_text(text, "foo").wrap_some(),
        );
        assert_eq!(
            cursor.consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period),
            None
        );
        assert_eq!(
            cursor.consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            token_text(text, "bar").wrap_some(),
        );
        assert_eq!(
            cursor.consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            None
        );
    }

    #[test]
    fn consume_group_if_matches_a_brace_group_and_skips_a_token_or_the_wrong_bracket() {
        let text = "foo { bar }";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(cursor.consume_group_if(GroupKind::Brace, |_, _| ()), None);
        assert_eq!(
            cursor.consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            token_text(text, "foo").wrap_some(),
        );
        assert_eq!(
            cursor.consume_group_if(GroupKind::Parenthesis, |_, _| ()),
            None
        );
        let group = cursor
            .consume_group_if(GroupKind::Brace, |_, _| ())
            .expect("the next item is a brace group");
        assert_eq!(group.location, span_of(text, "{ bar }"));
        assert_eq!(cursor.consume_group_if(GroupKind::Brace, |_, _| ()), None);
    }

    #[test]
    fn require_token_and_require_group_are_consume_or_err() {
        let text = "{ bar } foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(
            cursor.require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            ().wrap_err(),
        );
        let group = cursor
            .require_group(GroupKind::Brace, |_, _| ())
            .expect("the first item is a brace group");
        assert_eq!(group.location, span_of(text, "{ bar }"));
        assert_eq!(
            cursor.require_group(GroupKind::Brace, |_, _| ()),
            ().wrap_err(),
        );
        assert_eq!(
            cursor.require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            token_text(text, "foo").wrap_ok(),
        );
        assert_eq!(
            cursor.require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            ().wrap_err(),
        );
    }

    #[test]
    fn expected_names_the_next_item_or_end_of_chunk() {
        let text = "foo { bar }";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(
            cursor.expected(token(NonBracketTokenKind::Period)),
            expected(
                token(NonBracketTokenKind::Period),
                Found::Token(NonBracketTokenKind::Identifier),
                span_of(text, "foo")
            ),
        );
        cursor
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        assert_eq!(
            cursor.expected(token(NonBracketTokenKind::Identifier)),
            expected(
                token(NonBracketTokenKind::Identifier),
                Found::Group(OpenBracket(BracketKind::Brace)),
                span_of(text, "{ bar }")
            ),
        );
        cursor
            .consume_group_if(GroupKind::Brace, |_, _| ())
            .expect("the group is present");
        let group_end = span_of(text, "{ bar }").end;
        assert_eq!(
            cursor.expected(token(NonBracketTokenKind::Identifier)),
            expected(
                token(NonBracketTokenKind::Identifier),
                Found::EndOfChunk,
                Span::new(group_end, group_end)
            ),
        );
    }

    #[test]
    fn expected_at_the_start_of_an_unconsumed_chunk_uses_the_first_item_start() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        cursor
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        assert_eq!(
            cursor.expected(Expectation::Separator(BracketKind::Parenthesis)),
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::EndOfChunk,
                Span::new(span_of(text, "foo").end, span_of(text, "foo").end)
            ),
        );
    }

    #[test]
    fn require_end_is_ok_only_on_an_empty_remainder() {
        let text = "foo bar";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        assert_eq!(stream.require_end(), ().wrap_err());
        stream
            .cursor()
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        assert_eq!(stream.require_end(), ().wrap_err());
        stream
            .cursor()
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("bar is present");
        assert_eq!(stream.require_end(), ().wrap_ok());
    }

    #[test]
    fn remaining_contents_is_none_at_end_and_clones_the_unread_items() {
        let text = "foo bar baz";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        assert_eq!(
            stream.remaining_contents().map(|items| items.len()),
            3.wrap_some()
        );
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        stream
            .cursor()
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        match stream.remaining_contents() {
            Some(remaining) => {
                assert_eq!(remaining.len(), 2);
                assert_eq!(remaining.first().location, span_of(text, "bar"));
                assert_eq!(remaining.last().location, span_of(text, "baz"));
            }
            None => panic!("expected unread items after foo"),
        }
        assert_eq!(stream.remaining_contents(), None);
    }

    #[test]
    fn spanning_covers_what_the_closure_advanced_past() {
        let text = "foo bar";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let spanned = stream
            .cursor()
            .spanning(|cursor| {
                cursor
                    .require_token(
                        NonBracketTokenKind::Identifier,
                        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    )
                    .map_err(|()| cursor.expected(token(NonBracketTokenKind::Identifier)))?;
                cursor
                    .require_token(
                        NonBracketTokenKind::Identifier,
                        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    )
                    .map_err(|()| cursor.expected(token(NonBracketTokenKind::Identifier)))?;
                ().wrap_ok()
            })
            .expect("both identifiers are present");
        assert_eq!(
            spanned.location,
            Span::join(span_of(text, "foo"), span_of(text, "bar")),
        );
    }

    #[test]
    fn spanning_on_an_empty_cursor_is_zero_width_at_previous_end() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        stream
            .cursor()
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        let spanned = stream
            .cursor()
            .spanning(|_cursor| ().wrap_ok())
            .expect("an empty spanning succeeds");
        let foo_end = span_of(text, "foo").end;
        assert_eq!(spanned.location, Span::new(foo_end, foo_end));
    }

    #[test]
    fn spanning_does_not_advance_when_the_closure_errors_without_consuming() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let error = stream
            .cursor()
            .spanning::<()>(|cursor| {
                cursor
                    .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
                    .map_err(|()| cursor.expected(token(NonBracketTokenKind::Period)))?;
                ().wrap_ok()
            })
            .expect_err("period is not present");
        assert_eq!(
            error,
            expected(
                token(NonBracketTokenKind::Period),
                Found::Token(NonBracketTokenKind::Identifier),
                span_of(text, "foo")
            ),
        );
        assert_eq!(
            stream.cursor().consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
            ),
            token_text(text, "foo").wrap_some(),
        );
    }

    #[test]
    fn token_text_is_the_source_slice() {
        let text = "foo bar";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        let foo = cursor
            .consume_token_if(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .expect("foo is present");
        assert_eq!(foo.text(), "foo");
        assert_eq!(foo.location, span_of(text, "foo"));
    }

    #[test]
    fn a_lone_group_is_the_whole_chunk() {
        let text = "{ bar }";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        assert_eq!(stream.require_end(), ().wrap_err());
        stream
            .cursor()
            .require_group(GroupKind::Brace, |_, _| ())
            .expect("the chunk is a brace group");
        assert_eq!(stream.require_end(), ().wrap_ok());
        assert_eq!(stream.remaining_contents(), None);
    }

    #[test]
    fn require_token_records_the_role_the_caller_passed() {
        for (text, token) in [
            ("fn", IsographSemanticToken::Keyword),
            (
                "Query",
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
            ),
            (
                "foo",
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            ),
            (
                "id",
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Reference),
            ),
            (
                "Foo",
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
            ),
        ] {
            let tree = chunked(text);
            let mut tokens = Vec::new();
            let mut errors = Vec::new();
            {
                let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
                assert_eq!(
                    stream
                        .cursor()
                        .require_token(NonBracketTokenKind::Identifier, token),
                    token_text(text, text).wrap_ok(),
                    "for literal {text:?}",
                );
            }
            assert_eq!(
                tokens
                    .iter()
                    .map(|token| token.semantic)
                    .collect::<Vec<_>>(),
                WithGenericLocation::new(token, span_of(text, text).wrap_some()).wrap_vec()
            );
        }
    }

    #[test]
    fn require_token_records_nothing_when_the_kind_does_not_match() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(
                stream
                    .cursor()
                    .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period),
                ().wrap_err(),
            );
        }
        assert_eq!(tokens, vec![]);
    }

    #[test]
    fn consume_token_if_records_nothing_when_the_kind_does_not_match() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(
                stream
                    .cursor()
                    .consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period),
                None,
            );
        }
        assert_eq!(tokens, vec![]);
    }

    #[test]
    fn alias_colon_name_records_field_name_colon_field_name() {
        let text = "alias: name";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            let cursor = stream.cursor();
            assert_eq!(
                cursor.consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                ),
                token_text(text, "alias").wrap_some(),
            );
            assert_eq!(
                cursor.consume_token_if(NonBracketTokenKind::Colon, IsographSemanticToken::Colon),
                token_text(text, ":").wrap_some(),
            );
            assert_eq!(
                cursor.consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                ),
                token_text(text, "name").wrap_some(),
            );
        }
        assert_eq!(
            tokens
                .iter()
                .map(|token| token.semantic)
                .collect::<Vec<_>>(),
            vec![
                WithGenericLocation::new(
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    span_of(text, "alias").wrap_some()
                ),
                WithGenericLocation::new(
                    IsographSemanticToken::Colon,
                    span_of(text, ":").wrap_some()
                ),
                WithGenericLocation::new(
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    span_of(text, "name").wrap_some()
                ),
            ],
        );
    }

    #[test]
    fn consume_group_if_records_the_open_and_the_close() {
        for text in ["{ bar }", "{}"] {
            let tree = chunked(text);
            let mut tokens = Vec::new();
            let mut errors = Vec::new();
            {
                let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
                stream
                    .cursor()
                    .consume_group_if(GroupKind::Brace, |_, _| ())
                    .expect("the chunk is a brace group");
            }
            assert_eq!(
                tokens
                    .iter()
                    .map(|token| token.semantic)
                    .collect::<Vec<_>>(),
                vec![
                    WithGenericLocation::new(
                        IsographSemanticToken::Brace,
                        span_of(text, "{").wrap_some()
                    ),
                    WithGenericLocation::new(
                        IsographSemanticToken::Brace,
                        span_of(text, "}").wrap_some()
                    ),
                ],
                "for literal {text:?}",
            );
        }
    }

    #[test]
    fn require_group_err_records_nothing() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(
                stream.cursor().require_group(GroupKind::Brace, |_, _| ()),
                ().wrap_err(),
            );
        }
        assert_eq!(tokens, vec![]);
    }

    #[test]
    fn expected_does_not_record() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            stream.cursor().expected(token(NonBracketTokenKind::Period));
        }
        assert_eq!(tokens, vec![]);
    }

    #[test]
    fn advance_records_nothing() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            let peek = stream.cursor().peek().expect("foo is present");
            assert_eq!(peek.advance().location, span_of(text, "foo"));
        }
        assert_eq!(tokens, vec![]);
    }

    #[test]
    fn peek_without_commit_records_nothing() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            let peek = stream.cursor().peek().expect("foo is present");
            assert_eq!(peek.view().location, span_of(text, "foo"));
        }
        assert_eq!(tokens, vec![]);
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(
                stream.cursor().consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                ),
                token_text(text, "foo").wrap_some(),
            );
        }
        assert_eq!(
            tokens
                .iter()
                .map(|token| token.semantic)
                .collect::<Vec<_>>(),
            WithGenericLocation::new(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                span_of(text, "foo").wrap_some()
            )
            .wrap_vec(),
        );
    }

    #[test]
    fn report_error_appends_to_the_vec() {
        let text = "foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let error = Diagnostic::new("an error", LiteralSpan(span_of(text, "foo")));
        stream.cursor().report_error(error.clone());
        assert_eq!(errors, error.wrap_vec());
        assert_eq!(tokens, vec![]);
    }
}
