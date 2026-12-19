use std::ops::Range;

use iso_types::{
    BooleanLiteral, ConstructorPayload, DeclarationBody, EntityDeclaration, EntityName,
    EntityValue, FloatLiteral, IntegerLiteral, ListValue, PayloadDeclaration, QualifiedVariant,
    RecordEntry, RecordKey, StringLiteral, TypeParameterName, Value, ValueEntry, VariableName,
    VariantDeclaration, VariantName, VariantValue, WrittenType, WrittenValueType,
};
use nonempty::NonEmpty;
use prelude::Postfix;

use crate::brackets::{Group, Item, Token};
use crate::{Bracket, Expectation, ExpectedFound, Found, ParseError, ParseProblem, TokenKind};

/// A position in a sequence of items: the items of the source, or the
/// items between a pair of brackets.
pub(crate) struct Cursor<'a> {
    source: &'a str,
    items: &'a [Item],
    position: usize,
    /// What follows the last item: the closing bracket of the group, or the
    /// end of the input.
    end: Found,
    end_span: Range<usize>,
}

/// Whether a separator follows an item.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Separator {
    Written,
    Absent,
}

enum DeclarationKeyword {
    Entity,
    Struct,
    Enum,
}

impl<'a> Cursor<'a> {
    pub(crate) fn top_level(source: &'a str, items: &'a [Item]) -> Self {
        Cursor {
            source,
            items,
            position: 0,
            end: Found::EndOfInput,
            end_span: source.len()..source.len(),
        }
    }

    fn inside(&self, group: &'a Group) -> Cursor<'a> {
        Cursor {
            source: self.source,
            items: group.items.as_slice(),
            position: 0,
            end: Found::Token(TokenKind::Close(group.bracket)),
            end_span: group.close.clone(),
        }
    }

    fn peek(&self) -> Option<&'a Item> {
        self.items.get(self.position)
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    pub(crate) fn at_end(&self) -> bool {
        self.position == self.items.len()
    }

    /// The error that the next item is not `expected`.
    pub(crate) fn expected(&self, expected: Expectation) -> ParseError {
        let (found, span) = match self.peek() {
            Some(Item::Token(token)) => (Found::Token(token.kind), token.span.clone()),
            Some(Item::Group(group)) => (
                Found::Token(TokenKind::Open(group.bracket)),
                group.open.clone(),
            ),
            None => (self.end, self.end_span.clone()),
        };
        ParseError {
            span,
            problem: ParseProblem::Expected(ExpectedFound { expected, found }),
        }
    }

    /// The next item when it is a token of `kind`, which the cursor then
    /// passes.
    fn take_token(&mut self, kind: TokenKind) -> Option<&'a Token> {
        let token = match self.peek() {
            Some(Item::Token(token)) if token.kind == kind => token,
            _ => return None,
        };
        self.advance();
        token.wrap_some()
    }

    fn take_identifier(&mut self) -> Option<&'a str> {
        let source = self.source;
        self.take_token(TokenKind::Identifier)
            .map(|token| &source[token.span.clone()])
    }

    fn take_group(&mut self, bracket: Bracket) -> Option<&'a Group> {
        let group = match self.peek() {
            Some(Item::Group(group)) if group.bracket == bracket => group,
            _ => return None,
        };
        self.advance();
        group.wrap_some()
    }

    fn skip_line_breaks(&mut self) {
        while self.take_token(TokenKind::LineBreak).is_some() {}
    }

    /// Passes the line breaks and the comma after an item. A second comma
    /// is an error.
    fn separator(&mut self) -> Result<Separator, ParseError> {
        let mut separator = Separator::Absent;
        let mut comma = None;
        loop {
            if self.take_token(TokenKind::LineBreak).is_some() {
                separator = Separator::Written;
            } else if let Some(token) = self.take_token(TokenKind::Comma) {
                if comma.is_some() {
                    return comma_without_item(token).wrap_err();
                }
                comma = token.wrap_some();
                separator = Separator::Written;
            } else {
                return separator.wrap_ok();
            }
        }
    }

    /// The error when the next item is a comma.
    fn leading_comma(&self) -> Result<(), ParseError> {
        match self.peek() {
            Some(Item::Token(token)) if token.kind == TokenKind::Comma => {
                comma_without_item(token).wrap_err()
            }
            _ => ().wrap_ok(),
        }
    }

    /// The items up to the end of the cursor, each separated from the next.
    fn separated<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, ParseError>,
    ) -> Result<Vec<T>, ParseError> {
        self.skip_line_breaks();
        self.leading_comma()?;
        let mut items = Vec::new();
        while !self.at_end() {
            items.push(item(self)?);
            if self.separator()? == Separator::Absent && !self.at_end() {
                return self.expected(Expectation::ItemSeparator).wrap_err();
            }
        }
        items.wrap_ok()
    }

    /// The items after `<` up to `>`, which the cursor then passes.
    fn separated_in_angle_brackets<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, ParseError>,
    ) -> Result<NonEmpty<T>, ParseError> {
        self.skip_line_breaks();
        self.leading_comma()?;
        let mut items = NonEmpty::new(item(self)?);
        loop {
            let separator = self.separator()?;
            if self.take_token(TokenKind::GreaterThan).is_some() {
                return items.wrap_ok();
            }
            if separator == Separator::Absent {
                return self.expected(Expectation::TypeArgumentSeparator).wrap_err();
            }
            items.push(item(self)?);
        }
    }

    /// The one item between the brackets of `group`.
    fn one_inside<T>(
        &self,
        group: &'a Group,
        item: impl FnOnce(&mut Self) -> Result<T, ParseError>,
    ) -> Result<T, ParseError> {
        let mut inside = self.inside(group);
        inside.skip_line_breaks();
        let parsed = item(&mut inside)?;
        inside.skip_line_breaks();
        if !inside.at_end() {
            return inside.expected(Expectation::EndOfGroup).wrap_err();
        }
        parsed.wrap_ok()
    }

    fn name(&mut self, expected: Expectation) -> Result<&'a str, ParseError> {
        self.take_identifier()
            .ok_or_else(|| self.expected(expected))
    }
}

fn comma_without_item(token: &Token) -> ParseError {
    ParseError {
        span: token.span.clone(),
        problem: ParseProblem::CommaWithoutItem,
    }
}

pub(crate) fn declarations(cursor: &mut Cursor) -> Result<Vec<EntityDeclaration>, ParseError> {
    let mut declarations = Vec::new();
    loop {
        cursor.skip_line_breaks();
        if cursor.at_end() {
            return declarations.wrap_ok();
        }
        declarations.push(declaration(cursor)?);
        if !cursor.at_end() && cursor.take_token(TokenKind::LineBreak).is_none() {
            return cursor.expected(Expectation::EndOfDeclaration).wrap_err();
        }
    }
}

fn declaration(cursor: &mut Cursor) -> Result<EntityDeclaration, ParseError> {
    let keyword = match cursor.peek() {
        Some(Item::Token(token)) if token.kind == TokenKind::Identifier => {
            match &cursor.source[token.span.clone()] {
                "entity" => DeclarationKeyword::Entity.wrap_some(),
                "struct" => DeclarationKeyword::Struct.wrap_some(),
                "enum" => DeclarationKeyword::Enum.wrap_some(),
                _ => None,
            }
        }
        _ => None,
    }
    .ok_or_else(|| cursor.expected(Expectation::DeclarationKeyword))?;
    cursor.advance();
    let name = EntityName(cursor.name(Expectation::Name)?.to_string());
    let type_parameters = match cursor.take_token(TokenKind::LessThan) {
        Some(_) => cursor.separated_in_angle_brackets(type_parameter)?.to(),
        None => Vec::new(),
    };
    let body = match keyword {
        DeclarationKeyword::Entity => DeclarationBody::Opaque,
        DeclarationKeyword::Struct => DeclarationBody::Payload(payload_declaration(cursor)?),
        DeclarationKeyword::Enum => {
            let variants = cursor
                .take_group(Bracket::Brace)
                .ok_or_else(|| cursor.expected(Expectation::OpenBrace))?;
            DeclarationBody::Enum(cursor.inside(variants).separated(variant_declaration)?)
        }
    };
    EntityDeclaration {
        name,
        type_parameters,
        body,
    }
    .wrap_ok()
}

fn type_parameter(cursor: &mut Cursor) -> Result<TypeParameterName, ParseError> {
    cursor
        .name(Expectation::Name)
        .map(|name| TypeParameterName(name.to_string()))
}

fn payload_declaration(cursor: &mut Cursor) -> Result<PayloadDeclaration, ParseError> {
    if let Some(group) = cursor.take_group(Bracket::Parenthesis) {
        return cursor
            .one_inside(group, written_type)
            .map(PayloadDeclaration::Wrapper);
    }
    if let Some(group) = cursor.take_group(Bracket::Brace) {
        return cursor
            .inside(group)
            .separated(record_entry)
            .map(PayloadDeclaration::Record);
    }
    cursor.expected(Expectation::Payload).wrap_err()
}

fn record_entry(cursor: &mut Cursor) -> Result<RecordEntry, ParseError> {
    let key = record_key(cursor)?;
    let type_ = written_type(cursor)?;
    RecordEntry { key, type_ }.wrap_ok()
}

/// A key and the colon after it.
fn record_key(cursor: &mut Cursor) -> Result<RecordKey, ParseError> {
    let key = RecordKey(cursor.name(Expectation::Name)?.to_string());
    cursor
        .take_token(TokenKind::Colon)
        .ok_or_else(|| cursor.expected(Expectation::Colon))?;
    key.wrap_ok()
}

fn variant_declaration(cursor: &mut Cursor) -> Result<VariantDeclaration, ParseError> {
    let name = VariantName(cursor.name(Expectation::Name)?.to_string());
    let payload = match cursor.take_group(Bracket::Parenthesis) {
        Some(group) => cursor.one_inside(group, written_type)?.wrap_some(),
        None => None,
    };
    VariantDeclaration { name, payload }.wrap_ok()
}

pub(crate) fn written_type(cursor: &mut Cursor) -> Result<WrittenType, ParseError> {
    let name = EntityName(cursor.name(Expectation::Type)?.to_string());
    let arguments = match cursor.take_token(TokenKind::LessThan) {
        Some(_) => cursor.separated_in_angle_brackets(written_type)?.to(),
        None => Vec::new(),
    };
    WrittenType { name, arguments }.wrap_ok()
}

pub(crate) fn value(cursor: &mut Cursor) -> Result<Value, ParseError> {
    let item = cursor
        .peek()
        .ok_or_else(|| cursor.expected(Expectation::Value))?;
    match item {
        Item::Token(token) => {
            let text = &cursor.source[token.span.clone()];
            let literal = match token.kind {
                TokenKind::Identifier => {
                    cursor.advance();
                    return named_value(cursor, text);
                }
                TokenKind::Integer => Value::Integer(IntegerLiteral(text.to_string())),
                TokenKind::Float => Value::Float(FloatLiteral(text.to_string())),
                TokenKind::String => {
                    Value::String(StringLiteral(text[1..text.len() - 1].to_string()))
                }
                _ => return cursor.expected(Expectation::Value).wrap_err(),
            };
            cursor.advance();
            literal.wrap_ok()
        }
        Item::Group(group) if group.bracket == Bracket::Square => {
            cursor.advance();
            Value::List(ListValue {
                type_: None,
                items: cursor.inside(group).separated(value)?,
            })
            .wrap_ok()
        }
        Item::Group(_) => cursor.expected(Expectation::Value).wrap_err(),
    }
}

/// The value that starts with the name `name`, which the cursor has passed.
fn named_value(cursor: &mut Cursor, name: &str) -> Result<Value, ParseError> {
    let type_arguments = match cursor.take_token(TokenKind::LessThan) {
        Some(_) => cursor
            .separated_in_angle_brackets(written_type)?
            .wrap_some(),
        None => None,
    };
    let entity = |arguments| WrittenValueType {
        name: EntityName(name.to_string()),
        arguments,
    };
    if let Some(group) = cursor.take_group(Bracket::Parenthesis) {
        return Value::Entity(EntityValue {
            entity: entity(type_arguments),
            payload: ConstructorPayload::Wrapped(cursor.one_inside(group, value)?.boxed()),
        })
        .wrap_ok();
    }
    if let Some(group) = cursor.take_group(Bracket::Brace) {
        return Value::Entity(EntityValue {
            entity: entity(type_arguments),
            payload: ConstructorPayload::Record(cursor.inside(group).separated(value_entry)?),
        })
        .wrap_ok();
    }
    if let Some(group) = cursor.take_group(Bracket::Square) {
        return Value::List(ListValue {
            type_: entity(type_arguments).wrap_some(),
            items: cursor.inside(group).separated(value)?,
        })
        .wrap_ok();
    }
    if cursor.take_token(TokenKind::Period).is_some() {
        let variant = VariantName(cursor.name(Expectation::Name)?.to_string());
        let payload = match cursor.take_group(Bracket::Parenthesis) {
            Some(group) => cursor.one_inside(group, value)?.boxed().wrap_some(),
            None => None,
        };
        return Value::Variant(VariantValue {
            variant: QualifiedVariant {
                entity: entity(type_arguments),
                variant,
            },
            payload,
        })
        .wrap_ok();
    }
    match (type_arguments, name) {
        (Some(_), _) => cursor.expected(Expectation::Constructor).wrap_err(),
        (None, "true") => Value::Boolean(BooleanLiteral::True).wrap_ok(),
        (None, "false") => Value::Boolean(BooleanLiteral::False).wrap_ok(),
        (None, _) => Value::Variable(VariableName(name.to_string())).wrap_ok(),
    }
}

fn value_entry(cursor: &mut Cursor) -> Result<ValueEntry, ParseError> {
    let key = record_key(cursor)?;
    let value = value(cursor)?;
    ValueEntry { key, value }.wrap_ok()
}
