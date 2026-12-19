use common_lang_types::{DiagnosticResult, EntityName};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, Entity, EntityMember, IsographDb,
    LiteralSource, LiteralSpan, MemberName, NamedType, ReferenceTarget, Selectable, SelectableKey,
    SelectionResolution, entity_definitions, member_definitions, named_type,
    selectable_definitions, selectable_for_selectable_name_path, selectable_named,
    selection_resolution,
};
use isograph_parser::{
    EntityNameWrapperParent, EntityNameWrapperPath, IsographResolutionNode, TypeAnnotationParent,
    TypeAnnotationPath, TypeArgumentListParent, TypeParameterList, ValueKeyNameWrapperParent,
    VariantNameWrapperParent, WrappedTypeParent,
};
use prelude::{ErrClone, Postfix};
use span::{Span, WithSpan};

use crate::hover::file_span_of_literal_span;
use crate::markdown::{LiteralId, document_iso_literal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityOrSelectable {
    Entity(Entity),
    Selectable(Selectable),
    /// The name of a selection.
    Selection(Box<SelectedField>),
    /// A built-in type, which no literal declares.
    BuiltIn(EntityName),
    /// A type parameter, at the span of its declaration in the literal of
    /// the name.
    TypeParameter(LiteralSpan),
    /// A variant or a record key that a value names.
    Member(EntityMember),
}

/// The field that a selection resolves to, and its resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectedField {
    pub(crate) selectable: Selectable,
    pub(crate) resolution: SelectionResolution,
}

/// An item that a literal declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Declared<'a> {
    Entity(&'a Entity),
    /// A field without an error, and its key.
    Selectable((&'a Selectable, SelectableKey)),
}

impl EntityOrSelectable {
    /// `None` for an item that no literal declares by name, and for a field
    /// whose declaration has an error.
    pub(crate) fn declared(&self) -> Option<Declared<'_>> {
        match self {
            EntityOrSelectable::Entity(entity) => Declared::Entity(entity).wrap_some(),
            EntityOrSelectable::Selectable(selectable) => selectable
                .key
                .map(|key| Declared::Selectable((selectable, key))),
            EntityOrSelectable::Selection(selected) => {
                Declared::Selectable((selected.selectable.reference(), selected.resolution.field))
                    .wrap_some()
            }
            EntityOrSelectable::BuiltIn(_)
            | EntityOrSelectable::TypeParameter(_)
            | EntityOrSelectable::Member(_) => None,
        }
    }

    /// Every definition of the item's name, in source order. `literal_id`
    /// is the literal of the name that resolved to the item.
    pub(crate) fn definitions<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        literal_id: LiteralId,
    ) -> Vec<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity_definitions(db, client, entity.name)
                .iter()
                .flat_map(|definitions| definitions.iter().map(|entity| entity.definition))
                .collect(),
            EntityOrSelectable::Selectable(selectable) => match selectable.key {
                Some(key) => selectable_definitions(db, client, key)
                    .iter()
                    .flat_map(|definitions| {
                        definitions.iter().map(|selectable| selectable.definition)
                    })
                    .collect(),
                None => selectable.definition.wrap_vec(),
            },
            EntityOrSelectable::Selection(selected) => {
                selectable_definitions(db, client, selected.resolution.field)
                    .iter()
                    .flat_map(|definitions| {
                        definitions.iter().map(|selectable| selectable.definition)
                    })
                    .collect()
            }
            EntityOrSelectable::BuiltIn(_) => Vec::new(),
            EntityOrSelectable::Member(member) => {
                member_definitions(db, client, member.dereference()).clone()
            }
            EntityOrSelectable::TypeParameter(span) => {
                file_span_of_literal_span(db, literal_id, span.dereference())
                    .map(|span| DefinitionLocation {
                        path: literal_id.path,
                        span,
                    })
                    .into_iter()
                    .collect()
            }
        }
    }
}

impl Declared<'_> {
    pub(crate) fn definition(&self) -> DefinitionLocation {
        match self {
            Declared::Entity(entity) => entity.definition,
            Declared::Selectable((selectable, _)) => selectable.definition,
        }
    }

    pub(crate) fn reference_target(&self) -> ReferenceTarget {
        match self {
            Declared::Entity(entity) => ReferenceTarget::Entity(entity.name),
            Declared::Selectable((_, key)) => ReferenceTarget::Selectable(key.dereference()),
        }
    }
}

/// `node` is a node of the literal of `literal_id`.
pub(crate) fn entity_or_selectable_of_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    node: &IsographResolutionNode<'_>,
) -> Option<DiagnosticResult<EntityOrSelectable>> {
    match node {
        IsographResolutionNode::EntityNameWrapper(entity_name_path) => {
            match type_parameter_declaration(entity_name_path) {
                Some(declaration) => EntityOrSelectable::TypeParameter(LiteralSpan(declaration))
                    .wrap_ok()
                    .wrap_some(),
                None => named_type(db, client, entity_name_path.inner.0)
                    .clone_err()
                    .map(|named| match named.dereference() {
                        NamedType::Entity(entity) => EntityOrSelectable::Entity(entity),
                        NamedType::BuiltIn(name) => EntityOrSelectable::BuiltIn(name),
                    })
                    .wrap_some(),
            }
        }
        IsographResolutionNode::SelectableNameWrapper(selectable_name_path) => {
            selectable_for_selectable_name_path(
                db,
                client,
                LiteralSource {
                    path: literal_id.path,
                    literal_start: document_iso_literal(db, literal_id)
                        .as_ref()?
                        .iso_literal_start_index,
                },
                selectable_name_path,
            )
            .map(EntityOrSelectable::Selectable)
            .wrap_some()
        }
        IsographResolutionNode::SelectionNameWrapper(selection_name_path) => {
            selection_resolution(db, client, selection_name_path.parent.reference())
                .and_then(|resolution| {
                    EntityOrSelectable::Selection(
                        SelectedField {
                            selectable: selectable_named(db, client, resolution.field)
                                .clone_err()?
                                .clone(),
                            resolution,
                        }
                        .boxed(),
                    )
                    .wrap_ok()
                })
                .wrap_some()
        }
        IsographResolutionNode::VariantNameWrapper(variant_name_path) => {
            match variant_name_path.parent.reference() {
                VariantNameWrapperParent::Value(value) => {
                    EntityOrSelectable::Member(EntityMember {
                        entity: value.inner.entity.item.name.item.0,
                        member: MemberName::Variant(variant_name_path.inner.0),
                    })
                    .wrap_ok()
                    .wrap_some()
                }
                VariantNameWrapperParent::Declaration(_) => None,
            }
        }
        IsographResolutionNode::ValueKeyNameWrapper(key_name_path) => {
            match key_name_path.parent.reference() {
                ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                    EntityOrSelectable::Member(EntityMember {
                        entity: entry.parent.parent.parent.inner.entity.item.name.item.0,
                        member: MemberName::Key(key_name_path.inner.0),
                    })
                    .wrap_ok()
                    .wrap_some()
                }
                ValueKeyNameWrapperParent::RecordKeyDeclaration(_) => None,
            }
        }
        IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::EntrypointDeclaration(_)
        | IsographResolutionNode::SelectableDeclaration(_)
        | IsographResolutionNode::Description(_)
        | IsographResolutionNode::UnparsedChunkItems(_)
        | IsographResolutionNode::ChunkedLevel(_)
        | IsographResolutionNode::ChunkedGroup(_)
        | IsographResolutionNode::Chunk(_)
        | IsographResolutionNode::ChunkSeparator(_)
        | IsographResolutionNode::NonBracketToken(_)
        | IsographResolutionNode::OpenBracket(_)
        | IsographResolutionNode::CloseBracket(_)
        | IsographResolutionNode::ArgumentSlot(_)
        | IsographResolutionNode::ObjectEntrySlot(_)
        | IsographResolutionNode::ArgumentList(_)
        | IsographResolutionNode::ObjectLiteral(_)
        | IsographResolutionNode::Argument(_)
        | IsographResolutionNode::ObjectEntry(_)
        | IsographResolutionNode::VariableNameWrapper(_)
        | IsographResolutionNode::VariableDeclarationSlot(_)
        | IsographResolutionNode::VariableDeclarationList(_)
        | IsographResolutionNode::VariableDeclaration(_)
        | IsographResolutionNode::StringLiteralValueWrapper(_)
        | IsographResolutionNode::IntegerValue(_)
        | IsographResolutionNode::BooleanValue(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::SelectionSet(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::IsographFieldDirectiveList(_)
        | IsographResolutionNode::IsographFieldDirective(_)
        | IsographResolutionNode::IsographDirectiveNameWrapper(_)
        | IsographResolutionNode::ListLiteral(_)
        | IsographResolutionNode::ListLiteralValue(_)
        | IsographResolutionNode::ListItems(_)
        | IsographResolutionNode::FloatValue(_)
        | IsographResolutionNode::ValueType(_)
        | IsographResolutionNode::EntityValue(_)
        | IsographResolutionNode::WrappedValue(_)
        | IsographResolutionNode::PayloadValueSlot(_)
        | IsographResolutionNode::PayloadValue(_)
        | IsographResolutionNode::VariantValue(_)
        | IsographResolutionNode::TypeAnnotation(_)
        | IsographResolutionNode::TypeArgumentList(_)
        | IsographResolutionNode::TypeArgumentSlot(_)
        | IsographResolutionNode::TypeParameterList(_)
        | IsographResolutionNode::TypeParameterSlot(_)
        | IsographResolutionNode::TypeParameterNameWrapper(_)
        | IsographResolutionNode::WrappedType(_)
        | IsographResolutionNode::WrappedTypeItemSlot(_)
        | IsographResolutionNode::WrappedTypeItem(_)
        | IsographResolutionNode::RecordDeclaration(_)
        | IsographResolutionNode::RecordKeyDeclarationSlot(_)
        | IsographResolutionNode::RecordKeyDeclaration(_)
        | IsographResolutionNode::VariantList(_)
        | IsographResolutionNode::VariantDeclarationSlot(_)
        | IsographResolutionNode::VariantDeclaration(_)
        | IsographResolutionNode::ListLiteralValueSlot(_) => None,
    }
}

/// The span of the declaration of the type parameter that `name` names,
/// when `name` is in a type and a type parameter of its declaration has
/// that name.
fn type_parameter_declaration(name: &EntityNameWrapperPath<'_>) -> Option<Span> {
    let EntityNameWrapperParent::TypeAnnotation(annotation) = name.parent.reference() else {
        return None;
    };
    type_parameter_lists(annotation)
        .into_iter()
        .flatten()
        .flat_map(|list| list.item.slots.iter())
        .filter_map(|slot| slot.item.as_ref().ok())
        .map(|parsed| parsed.item.reference())
        .find(|parameter| parameter.item.0.lookup() == name.inner.0.lookup())
        .map(|parameter| parameter.location)
}

/// The type parameter lists of the declaration that holds `annotation`.
/// Empty for a type in a value, in a selection and in an entrypoint, whose
/// type parameters no reader checks yet.
fn type_parameter_lists<'a>(
    annotation: &TypeAnnotationPath<'a>,
) -> [Option<&'a WithSpan<TypeParameterList>>; 2] {
    match annotation.parent.reference() {
        TypeAnnotationParent::SelectableDeclaration(declaration) => [
            declaration.inner.parent_type_parameters.as_ref(),
            declaration.inner.type_parameters.as_ref(),
        ],
        TypeAnnotationParent::VariableDeclaration(variable) => {
            let declaration = variable.parent.parent.parent.inner;
            [
                declaration.parent_type_parameters.as_ref(),
                declaration.type_parameters.as_ref(),
            ]
        }
        TypeAnnotationParent::RecordKeyDeclaration(key) => [
            key.parent.parent.parent.inner.type_parameters.as_ref(),
            None,
        ],
        TypeAnnotationParent::WrappedTypeItem(item) => {
            let declaration = match item.parent.parent.parent.reference() {
                WrappedTypeParent::Struct(declaration) => declaration.inner,
                WrappedTypeParent::Variant(variant) => variant.parent.parent.parent.inner,
            };
            [declaration.type_parameters.as_ref(), None]
        }
        TypeAnnotationParent::TypeArgumentSlot(slot) => match slot.parent.parent.reference() {
            TypeArgumentListParent::TypeAnnotation(outer) => type_parameter_lists(outer),
            TypeArgumentListParent::ValueType(_)
            | TypeArgumentListParent::Selection(_)
            | TypeArgumentListParent::EntrypointDeclaration(_) => [None, None],
        },
        TypeAnnotationParent::EntrypointDeclaration(_) => [None, None],
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{
        DefinitionLocation, Entity, FieldOwner, FileSpan, ParentPattern, Selectable, SelectableKey,
        SelectableKind,
    };
    use prelude::Postfix;
    use span::Span;

    use super::Declared;

    fn location(path: &str, start: u32, end: u32) -> DefinitionLocation {
        DefinitionLocation {
            path: path.intern().to::<RelativePathToSourceFile>(),
            span: FileSpan(Span::new(start, end)),
        }
    }

    #[test]
    fn the_definition_is_the_items_own() {
        let entity_definition = location("src/Pet.ts", 5, 8);
        let selectable_definition = location("src/Pet.ts", 20, 25);
        let entity = Entity {
            name: "Pet".intern().to(),
            definition: entity_definition,
        };
        let selectable = Selectable {
            name: "owner".intern().to(),
            parent_entity: "Pet".intern().to(),
            description: None,
            definition: selectable_definition,
            kind: SelectableKind::Opaque,
            key: None,
        };
        let key = SelectableKey {
            entity: FieldOwner::Entity("Pet".intern().to()),
            selectable: "owner".intern().to(),
            parent: ParentPattern::General,
        };
        assert_eq!(
            Declared::Entity(entity.reference()).definition(),
            entity_definition
        );
        assert_eq!(
            Declared::Selectable((selectable.reference(), key)).definition(),
            selectable_definition
        );
    }
}
