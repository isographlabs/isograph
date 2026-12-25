use common_lang_types::{DescriptionValue, DiagnosticResult, EntityName, SelectableName};
use iso_types::IsoType;
use isograph_parser::{
    IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, SelectionSet,
    TypeAnnotation, TypeParameterList, VariableDeclarationList, canonical_header, canonical_type,
};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::field_declaration::parent_parameters;
use crate::resolve_selection::{field_key, record_type};
use crate::{ClientId, CompilationProfile, IsographDb, SelectableKey};

/// A definition of a selectable.
#[derive(Clone, Copy, Debug)]
pub enum SelectableDefinition<'db> {
    /// A `field` literal.
    Field(&'db SelectableDeclaration),
}

impl<'db> SelectableDefinition<'db> {
    pub(crate) fn of_item(item: &'db IsoLiteralItem) -> Option<Self> {
        match item {
            IsoLiteralItem::Selectable(declaration) => Self::Field(declaration).wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Loadable(_) => None,
        }
    }

    pub fn name(self) -> WithSpan<SelectableName> {
        let Self::Field(field) = self;
        field.name.item.0.with_span(field.name.location)
    }

    pub fn parent_name(self) -> EntityName {
        let Self::Field(field) = self;
        field.parent_name().item.0
    }

    /// The key of the field whose definition this is. `parent` is the type of
    /// the parent, or `None` when it does not resolve. The key then has the
    /// name of the parent without type arguments.
    pub(crate) fn key(self, parent: Option<&IsoType>) -> SelectableKey {
        let name = self.name().item;
        parent.map_or_else(
            || SelectableKey::bare(self.parent_name(), name),
            |parent| field_key(name, parent),
        )
    }

    /// The type of the parent. Its type parameters stay parameters.
    pub(crate) fn parent<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<IsoType> {
        let Self::Field(field) = self;
        record_type(
            db,
            client,
            parent_parameters(self).as_slice(),
            field.parent_type.reference(),
        )
    }

    /// The parent as it is written, like `Edge<T>`.
    pub fn parent_text(self) -> String {
        let Self::Field(field) = self;
        canonical_type(field.parent_type.item.reference())
    }

    /// The type parameters of the parent, the parent and the name, like
    /// `field<T> Edge<T>.node`.
    pub(crate) fn header(self) -> String {
        let Self::Field(field) = self;
        canonical_header(field)
    }

    /// `Err` when the list did not parse.
    pub(crate) fn parent_type_parameters(self) -> Option<Result<&'db TypeParameterList, ()>> {
        let Self::Field(field) = self;
        type_parameter_list(field.parent_type_parameters.as_ref())
    }

    /// The type parameters after the name. `Err` when the list did not parse.
    pub(crate) fn type_parameters(self) -> Option<Result<&'db TypeParameterList, ()>> {
        let Self::Field(field) = self;
        type_parameter_list(field.type_parameters.as_ref())
    }

    pub(crate) fn variable_definitions(self) -> Option<&'db WithSpan<VariableDeclarationList>> {
        let Self::Field(field) = self;
        field.variable_definitions.as_ref()
    }

    /// The type after `to`. `Err` when it did not parse.
    pub(crate) fn target_type(self) -> Option<Result<&'db WithSpan<TypeAnnotation>, ()>> {
        let Self::Field(field) = self;
        field
            .target_type
            .as_ref()
            .map(|target| target.as_ref().ok().ok_or(()))
    }

    pub(crate) fn directive_set(self) -> Option<&'db WithSpan<IsographFieldDirectiveList>> {
        let Self::Field(field) = self;
        field.directive_set.as_ref()
    }

    pub(crate) fn description(self) -> Option<DescriptionValue> {
        let Self::Field(field) = self;
        field.description.map(|description| description.item.0)
    }

    pub(crate) fn selection_set(self) -> Option<&'db WithSpan<SelectionSet>> {
        let Self::Field(field) = self;
        field.selection_set.as_ref()
    }
}

fn type_parameter_list(
    list: Option<&Result<WithSpan<Box<TypeParameterList>>, ()>>,
) -> Option<Result<&TypeParameterList, ()>> {
    list.map(|list| list.as_ref().ok().map(|list| list.item.as_ref()).ok_or(()))
}
