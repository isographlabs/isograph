use crate::reference_index::{DeclaredTypeParameter, ReferenceTarget};
use common_lang_types::DiagnosticResult;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, Entity, EntityMember, IsographDb, MemberName,
    Selectable, SelectableKey, entity_definitions, entity_named, selectable_definitions,
    selectable_for_selectable_name_path, selectable_for_selection_path,
};
use isograph_parser::{
    EntityDeclaration, EntityNameWrapperParent, IsographResolutionNode, TypeAnnotationParent,
    TypeAnnotationPath, TypeArgumentListParent, TypeParameterListParent, ValueKeyNameWrapperParent,
    VariantNameWrapperParent, WrappedTypeParent,
};
use prelude::{ErrClone, Postfix};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EntityOrSelectable {
    Entity(Entity),
    Selectable(Selectable),
}

impl EntityOrSelectable {
    pub(crate) fn definition(&self) -> Option<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity.definition,
            EntityOrSelectable::Selectable(selectable) => selectable.definition.wrap_some(),
        }
    }

    /// Every definition of the item's name, in source order.
    pub(crate) fn definitions<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Vec<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity_definitions(db, client, entity.name)
                .filter_map(|entity| entity.definition)
                .collect(),
            EntityOrSelectable::Selectable(selectable) => {
                selectable_definitions(db, client, selectable.parent_entity, selectable.name)
                    .iter()
                    .flat_map(|definitions| {
                        definitions.iter().map(|selectable| selectable.definition)
                    })
                    .collect()
            }
        }
    }

    pub(crate) fn reference_target(&self) -> ReferenceTarget {
        match self {
            EntityOrSelectable::Entity(entity) => ReferenceTarget::Entity(entity.name),
            EntityOrSelectable::Selectable(selectable) => {
                ReferenceTarget::Selectable(SelectableKey {
                    entity: selectable.parent_entity,
                    selectable: selectable.name,
                })
            }
        }
    }
}

pub(crate) enum NavigationTarget<'a> {
    Schema(DiagnosticResult<EntityOrSelectable>),
    TypeParameter(DeclaredTypeParameter<'a>),
    Member(EntityMember),
}

pub(crate) fn entity_or_selectable_of_node<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &IsographResolutionNode<'a>,
) -> Option<NavigationTarget<'a>> {
    match node {
        IsographResolutionNode::EntityNameWrapper(path) => {
            if let EntityNameWrapperParent::TypeAnnotation(annotation) = path.parent.reference()
                && let Some(declaration) = payload_declaration(annotation)
                && let Some(parameter) =
                    DeclaredTypeParameter::named(declaration, path.inner.0.unchecked_conversion())
            {
                return NavigationTarget::TypeParameter(parameter).wrap_some();
            }
            NavigationTarget::Schema(
                entity_named(db, client, path.inner.0)
                    .clone_err()
                    .copied()
                    .map(EntityOrSelectable::Entity),
            )
            .wrap_some()
        }
        IsographResolutionNode::VariantNameWrapper(path) => {
            let entity = match path.parent.reference() {
                VariantNameWrapperParent::Declaration(variant) => {
                    variant.parent.parent.parent.inner.name.item.0
                }
                VariantNameWrapperParent::Value(variant) => variant.inner.entity.item.name.item.0,
            };
            NavigationTarget::Member(EntityMember {
                entity,
                member: MemberName::Variant(path.inner.0),
            })
            .wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(path) => {
            let entity = match path.parent.reference() {
                ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                    entry.parent.parent.parent.inner.entity.item.name.item.0
                }
                ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                    key.parent.parent.parent.inner.name.item.0
                }
            };
            NavigationTarget::Member(EntityMember {
                entity,
                member: MemberName::Key(path.inner.0),
            })
            .wrap_some()
        }
        IsographResolutionNode::TypeParameterNameWrapper(path) => {
            match path.parent.parent.parent.reference() {
                TypeParameterListParent::EntityDeclaration(declaration) => {
                    DeclaredTypeParameter::named(declaration.inner, path.inner.0)
                        .map(NavigationTarget::TypeParameter)
                }
                TypeParameterListParent::SelectableDeclaration(_) => None,
            }
        }
        IsographResolutionNode::SelectableNameWrapper(selectable_name_path) => {
            NavigationTarget::Schema(
                selectable_for_selectable_name_path(db, client, selectable_name_path)
                    .map(EntityOrSelectable::Selectable),
            )
            .wrap_some()
        }
        IsographResolutionNode::SelectionNameWrapper(selection_name_path) => {
            NavigationTarget::Schema(
                selectable_for_selection_path(db, client, selection_name_path.parent.reference())
                    .map(EntityOrSelectable::Selectable),
            )
            .wrap_some()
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
        | IsographResolutionNode::NumberValue(_)
        | IsographResolutionNode::BooleanValue(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::SelectionSet(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::IsographFieldDirectiveList(_)
        | IsographResolutionNode::IsographFieldDirective(_)
        | IsographResolutionNode::IsographDirectiveNameWrapper(_)
        | IsographResolutionNode::EntityValue(_)
        | IsographResolutionNode::VariantValue(_)
        | IsographResolutionNode::WrappedValue(_)
        | IsographResolutionNode::PayloadValue(_)
        | IsographResolutionNode::PayloadValueSlot(_)
        | IsographResolutionNode::ListLiteral(_)
        | IsographResolutionNode::ListLiteralValue(_)
        | IsographResolutionNode::ListLiteralValueSlot(_)
        | IsographResolutionNode::UnclosedAngle(_)
        | IsographResolutionNode::TypeParameterList(_)
        | IsographResolutionNode::TypeParameterSlot(_)
        | IsographResolutionNode::TypeArgumentList(_)
        | IsographResolutionNode::TypeArgumentSlot(_)
        | IsographResolutionNode::TypeAnnotation(_)
        | IsographResolutionNode::WrappedType(_)
        | IsographResolutionNode::WrappedTypeItemSlot(_)
        | IsographResolutionNode::WrappedTypeItem(_)
        | IsographResolutionNode::RecordDeclaration(_)
        | IsographResolutionNode::RecordKeyDeclarationSlot(_)
        | IsographResolutionNode::RecordKeyDeclaration(_)
        | IsographResolutionNode::VariantList(_)
        | IsographResolutionNode::VariantDeclarationSlot(_)
        | IsographResolutionNode::VariantDeclaration(_) => None,
    }
}

fn payload_declaration<'a>(annotation: &TypeAnnotationPath<'a>) -> Option<&'a EntityDeclaration> {
    match annotation.parent.reference() {
        TypeAnnotationParent::TypeArgumentSlot(slot) => match slot.parent.parent.reference() {
            TypeArgumentListParent::TypeAnnotation(annotation) => payload_declaration(annotation),
            TypeArgumentListParent::Selection(_)
            | TypeArgumentListParent::EntrypointDeclaration(_) => None,
        },
        TypeAnnotationParent::RecordKeyDeclaration(key) => {
            key.parent.parent.parent.inner.wrap_some()
        }
        TypeAnnotationParent::WrappedTypeItem(item) => {
            match item.parent.parent.parent.reference() {
                WrappedTypeParent::Struct(declaration) => declaration.inner.wrap_some(),
                WrappedTypeParent::Variant(variant) => {
                    variant.parent.parent.parent.inner.wrap_some()
                }
            }
        }
        TypeAnnotationParent::EntrypointDeclaration(_)
        | TypeAnnotationParent::SelectableDeclaration(_)
        | TypeAnnotationParent::VariableDeclaration(_)
        | TypeAnnotationParent::Entity(_)
        | TypeAnnotationParent::Variant(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{EntityName, RelativePathToSourceFile};
    use intern::string_key::Intern;
    use isograph_compiler::{DefinitionLocation, Entity, FileSpan, Selectable, SelectableKind};
    use prelude::Postfix;
    use span::Span;

    use super::EntityOrSelectable;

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
        let entity = EntityOrSelectable::Entity(Entity {
            name: "Pet".intern().to(),
            keyword: isograph_compiler::EntityKeyword::Entity,
            description: None,
            definition: entity_definition.wrap_some(),
        });
        let selectable = EntityOrSelectable::Selectable(Selectable {
            name: "owner".intern().to(),
            parent_entity: "Pet".intern().to(),
            description: None,
            definition: selectable_definition,
            kind: SelectableKind::To("User".intern().to::<EntityName>().wrap_some()),
        });
        assert_eq!(entity.definition(), entity_definition.wrap_some());
        assert_eq!(selectable.definition(), selectable_definition.wrap_some());
    }
}
