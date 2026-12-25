use common_lang_types::{DescriptionValue, DiagnosticResult, EntityName, SelectableName};
use iso_types::{IsoType, TypeParameterName};
use isograph_parser::{
    IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, SelectionSet,
    TypeAnnotation, TypeParameterList, VariableDeclarationList, canonical_header, canonical_type,
};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::directive_set::written_description;
use crate::field_declaration::parent_parameters;
use crate::resolve_selection::record_type;
use crate::{ClientId, CompilationProfile, FieldOwner, IsographDb};

/// A definition of a selectable. Its text is the parent and the name as they
/// are written, like `Edge<T>.node`.
#[derive(Clone, Copy, Debug, derive_more::Display)]
#[display("{}.{}", self.parent_text(), self.name().item)]
pub enum SelectableDefinition<'db> {
    /// A `field` literal.
    Field(&'db SelectableDeclaration),
}

/// The definitions in a literal, in its order.
pub(crate) fn definitions_in_item(
    item: &IsoLiteralItem,
) -> impl Iterator<Item = SelectableDefinition<'_>> {
    match item {
        IsoLiteralItem::Selectable(field) => SelectableDefinition::Field(field).wrap_some(),
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Loadable(_) => None,
    }
    .into_iter()
}

impl<'db> SelectableDefinition<'db> {
    pub fn name(self) -> WithSpan<SelectableName> {
        let Self::Field(field) = self;
        field.name.item.0.with_span(field.name.location)
    }

    pub(crate) fn parent_name(self) -> EntityName {
        let Self::Field(field) = self;
        field.parent_name().item.0
    }

    /// The parent as it is written. Its type arguments are not read.
    pub(crate) fn owner(self) -> FieldOwner {
        let name = self.parent_name();
        let parameter = name.unchecked_conversion::<TypeParameterName>();
        if parent_parameters(self).contains(parameter.reference()) {
            FieldOwner::EveryType
        } else {
            FieldOwner::Entity(name)
        }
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
    pub(crate) fn type_(self) -> Option<Result<&'db WithSpan<TypeAnnotation>, ()>> {
        let Self::Field(field) = self;
        field
            .target_type
            .as_ref()
            .map(|target| target.as_ref().ok().ok_or(()))
    }

    /// The type of the records that a nested selection reads. `Err` when it did
    /// not parse.
    pub(crate) fn target_type(self) -> Option<Result<&'db WithSpan<TypeAnnotation>, ()>> {
        self.type_()
    }

    pub(crate) fn directive_set(self) -> Option<&'db WithSpan<IsographFieldDirectiveList>> {
        let Self::Field(field) = self;
        field.directive_set.as_ref()
    }

    pub(crate) fn description(self) -> Option<DescriptionValue> {
        let Self::Field(field) = self;
        written_description(field.directive_set.as_ref())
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
