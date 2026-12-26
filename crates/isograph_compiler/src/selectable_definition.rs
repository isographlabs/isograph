use common_lang_types::{DescriptionValue, DiagnosticResult, EntityName, SelectableName};
use iso_types::{ARRAY, EntityType, IsoType, TypeParameterName};
use isograph_parser::{
    EntityDeclaration, IsoLiteralItem, IsographFieldDirectiveList, RecordKeyDeclaration,
    SelectableDeclaration, SelectionSet, TypeAnnotation, TypeParameterList,
    VariableDeclarationList, canonical_entity_name, canonical_header, canonical_type,
    canonical_type_parameters, every_item,
};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::declaration::unparsed_type;
use crate::directive_set::written_description;
use crate::entity_definition::declared_type_parameters;
use crate::field_declaration::parent_parameters;
use crate::resolve_selection::record_type;
use crate::schema::declared_keys;
use crate::{ClientId, CompilationProfile, FieldOwner, IsographDb};

/// A definition of a selectable. Its text is the parent and the name as they
/// are written, like `Edge<T>.node`.
#[derive(Clone, Copy, Debug, derive_more::Display)]
#[display("{}.{}", self.parent_text(), self.name().item)]
pub enum SelectableDefinition<'db> {
    /// A `field` literal.
    Field(&'db SelectableDeclaration),
    /// A member of a `struct`.
    Member((&'db EntityDeclaration, &'db RecordKeyDeclaration)),
}

/// The function that constructs the value of a selectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableFunction {
    /// The function that the project passes to the `field` literal.
    Attached,
    /// The function of a `field` that no `iso` call contains. A plugin has it.
    Provided,
    /// Reads the member. Its value is the record of a nested selection.
    SelectMember,
    /// Reads the member. Each item of its value is a record.
    SelectListMember,
}

/// The definitions in a literal, in its order. A struct with an error can
/// define a name twice.
pub(crate) fn definitions_in_item(
    item: &IsoLiteralItem,
) -> impl Iterator<Item = SelectableDefinition<'_>> {
    let (field, entity) = match item {
        IsoLiteralItem::Selectable(field) => (SelectableDefinition::Field(field).wrap_some(), None),
        IsoLiteralItem::Entity(entity) => (None, entity.wrap_some()),
        IsoLiteralItem::Loadable(_) => (None, None),
    };
    let members = entity.into_iter().flat_map(|entity| {
        declared_keys(entity).map(move |key| SelectableDefinition::Member((entity, key)))
    });
    field.into_iter().chain(members)
}

impl<'db> SelectableDefinition<'db> {
    pub fn name(self) -> WithSpan<SelectableName> {
        match self {
            Self::Field(field) => field.name.item.0.with_span(field.name.location),
            Self::Member((_, member)) => member
                .key
                .item
                .0
                .unchecked_conversion::<SelectableName>()
                .with_span(member.key.location),
        }
    }

    /// Describes this definition in the error of a later one.
    pub(crate) fn earlier_declaration_text(self) -> &'static str {
        match self {
            Self::Field(_) => "The earlier declaration, a `field` literal.",
            Self::Member(_) => "The earlier declaration, a member of a struct.",
        }
    }

    pub fn parent_name(self) -> EntityName {
        match self {
            Self::Field(field) => field.parent_name().item.0,
            Self::Member((entity, _)) => entity.name.item.0,
        }
    }

    /// The parent as it is written. Its type arguments are not read.
    pub(crate) fn owner(self) -> FieldOwner {
        let name = self.parent_name();
        let parameter = name.unchecked_conversion::<TypeParameterName>();
        match self {
            Self::Field(_) if parent_parameters(self).contains(parameter.reference()) => {
                FieldOwner::EveryType
            }
            Self::Field(_) | Self::Member(_) => FieldOwner::Entity(name),
        }
    }

    /// The type of the parent. Its type parameters stay parameters.
    pub(crate) fn parent<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<IsoType> {
        match self {
            Self::Field(field) => record_type(
                db,
                client,
                parent_parameters(self).as_slice(),
                field.parent_type.reference(),
            ),
            Self::Member((entity, _)) => {
                let parameters = declared_type_parameters(entity).map_err(|()| unparsed_type())?;
                IsoType::Entity(EntityType::declared(
                    entity.name.item.0,
                    parameters.reference(),
                ))
                .wrap_ok()
            }
        }
    }

    /// The parent as it is written, like `Edge<T>`.
    pub fn parent_text(self) -> String {
        match self {
            Self::Field(field) => canonical_type(field.parent_type.item.reference()),
            Self::Member((entity, _)) => canonical_entity_name(entity),
        }
    }

    /// The type parameters of the parent, the parent and the name, like
    /// `field<T> Edge<T>.node`.
    pub(crate) fn header(self) -> String {
        match self {
            Self::Field(field) => canonical_header(field),
            Self::Member(_) => {
                let parameters = self
                    .parent_type_parameters()
                    .and_then(Result::ok)
                    .map_or_else(String::new, canonical_type_parameters);
                format!(
                    "field{parameters} {}.{}",
                    self.parent_text(),
                    self.name().item
                )
            }
        }
    }

    /// `Err` when the list did not parse.
    pub(crate) fn parent_type_parameters(self) -> Option<Result<&'db TypeParameterList, ()>> {
        match self {
            Self::Field(field) => boxed_type_parameters(field.parent_type_parameters.as_ref()),
            Self::Member((entity, _)) => entity.type_parameters.as_ref().map(|list| {
                list.as_ref()
                    .ok()
                    .map(|list| list.item.reference())
                    .ok_or(())
            }),
        }
    }

    /// The type parameters after the name. `Err` when the list did not parse.
    pub(crate) fn type_parameters(self) -> Option<Result<&'db TypeParameterList, ()>> {
        match self {
            Self::Field(field) => boxed_type_parameters(field.type_parameters.as_ref()),
            Self::Member(_) => None,
        }
    }

    pub(crate) fn variable_definitions(self) -> Option<&'db WithSpan<VariableDeclarationList>> {
        match self {
            Self::Field(field) => field.variable_definitions.as_ref(),
            Self::Member(_) => None,
        }
    }

    /// The type after `to`, or the type of the member. `Err` when it did not
    /// parse.
    pub(crate) fn type_(self) -> Option<Result<&'db WithSpan<TypeAnnotation>, ()>> {
        match self {
            Self::Field(field) => field
                .target_type
                .as_ref()
                .map(|target| target.as_ref().ok().ok_or(())),
            Self::Member((_, member)) => member.type_.reference().wrap_ok().wrap_some(),
        }
    }

    /// The type of the records that a nested selection reads. `Err` when it did
    /// not parse.
    pub(crate) fn target_type(self) -> Option<Result<&'db WithSpan<TypeAnnotation>, ()>> {
        match self {
            Self::Field(_) => self.type_(),
            Self::Member((_, member)) => list_item_type(member)
                .unwrap_or_else(|| member.type_.reference().wrap_ok())
                .wrap_some(),
        }
    }

    pub(crate) fn directive_set(self) -> Option<&'db WithSpan<IsographFieldDirectiveList>> {
        match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Member((_, member)) => member.directive_set.as_ref(),
        }
    }

    pub(crate) fn description(self) -> Option<DescriptionValue> {
        let directive_set = match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Member((_, member)) => member.directive_set.as_ref(),
        };
        written_description(directive_set)
    }

    pub(crate) fn selection_set(self) -> Option<&'db WithSpan<SelectionSet>> {
        match self {
            Self::Field(field) => field.selection_set.as_ref(),
            Self::Member(_) => None,
        }
    }
}

fn boxed_type_parameters(
    list: Option<&Result<WithSpan<Box<TypeParameterList>>, ()>>,
) -> Option<Result<&TypeParameterList, ()>> {
    list.map(|list| list.as_ref().ok().map(|list| list.item.as_ref()).ok_or(()))
}

/// `X` if the type of the member is `Array<X>`. `Err` when it did not parse.
pub(crate) fn list_item_type(
    member: &RecordKeyDeclaration,
) -> Option<Result<&WithSpan<TypeAnnotation>, ()>> {
    if member.type_.item.name.item.0 == *ARRAY {
        only_type_argument(member.type_.reference())
            .ok_or(())
            .wrap_some()
    } else {
        None
    }
}

/// `X` of `Array<X>`.
fn only_type_argument(annotation: &WithSpan<TypeAnnotation>) -> Option<&WithSpan<TypeAnnotation>> {
    let list = annotation.item.arguments.as_ref()?.as_ref().ok()?;
    let arguments = every_item(list.item.0.iter())?;
    let [argument] = arguments.as_slice() else {
        return None;
    };
    argument.dereference().wrap_some()
}
