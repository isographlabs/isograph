use common_lang_types::{EntityName, VariantName};
use isograph_compiler::{
    ClientId, CompilationProfile, EntityMember, IsographDb, LiteralSpan, MemberName, SelectableKey,
    SelectionParent, entity_for_selection_set_path, item_context,
    selectable_for_selectable_name_path, type_parameter_for_path, variable_for_path,
};
use isograph_parser::{
    EntityNameWrapperParent, IsographResolutionNode, Selection, SelectionItem,
    SelectionNameWrapperParent, SelectionSetPath, ValueKeyNameWrapperParent,
    ValueKeyNameWrapperPath, VariantNameWrapperParent,
};
use prelude::Postfix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ReferenceTarget {
    Entity(EntityName),
    Selectable(SelectableKey),
    Member(EntityMember),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavigationTarget {
    Schema(ReferenceTarget),
    Parameter(LiteralSpan),
}

impl NavigationTarget {
    pub(crate) fn variant(entity: EntityName, name: VariantName) -> Self {
        Self::Schema(ReferenceTarget::Member(EntityMember {
            entity,
            member: MemberName::Variant(name),
        }))
    }
}

pub(crate) fn schema_declaration_name(node: &IsographResolutionNode<'_>) -> Option<span::Span> {
    match node {
        IsographResolutionNode::EntityNameWrapper(name) => match name.parent.reference() {
            EntityNameWrapperParent::EntityDeclaration(entity) => {
                entity.inner.name.location.wrap_some()
            }
            EntityNameWrapperParent::TypeAnnotation(_) => None,
        },
        IsographResolutionNode::SelectableNameWrapper(name) => {
            name.parent.inner.name.location.wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(name) => match name.parent.reference() {
            ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                key.inner.key.location.wrap_some()
            }
            ValueKeyNameWrapperParent::ObjectEntry(_) => None,
        },
        IsographResolutionNode::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Declaration(variant) => {
                variant.inner.name.location.wrap_some()
            }
            VariantNameWrapperParent::Value(_)
            | VariantNameWrapperParent::MatchArm(_)
            | VariantNameWrapperParent::Selection(_) => None,
        },
        _ => None,
    }
}

pub(crate) fn entity_or_selectable_of_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &IsographResolutionNode<'_>,
) -> Option<NavigationTarget> {
    match node {
        IsographResolutionNode::EntityNameWrapper(path) => {
            if let Some(parameter) = type_parameter_for_path(path) {
                return NavigationTarget::Parameter(LiteralSpan(parameter.location)).wrap_some();
            }
            NavigationTarget::Schema(ReferenceTarget::Entity(path.inner.0)).wrap_some()
        }
        IsographResolutionNode::VariantNameWrapper(path) => {
            let entity = match path.parent.reference() {
                VariantNameWrapperParent::Declaration(variant) => {
                    variant.parent.parent.parent.inner.name.item.0
                }
                VariantNameWrapperParent::Value(variant) => variant.inner.entity.item.name.item.0,
                VariantNameWrapperParent::MatchArm(arm) => {
                    isograph_compiler::entity_for_match_arms_path(
                        db,
                        client,
                        arm.parent.parent.reference(),
                    )?
                }
                VariantNameWrapperParent::Selection(variant) => {
                    let parent = item_context(db, client, variant.parent.reference()).ok()?;
                    parent.entity_name()?
                }
            };
            NavigationTarget::variant(entity, path.inner.0).wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(path) => {
            NavigationTarget::Schema(ReferenceTarget::Member(key_member(path))).wrap_some()
        }
        IsographResolutionNode::TypeParameterNameWrapper(path) => {
            NavigationTarget::Parameter(LiteralSpan(path.parent.inner.item.location)).wrap_some()
        }
        IsographResolutionNode::VariableNameWrapper(path) => {
            let variable = variable_for_path(path)?;
            NavigationTarget::Parameter(LiteralSpan(variable.name.location)).wrap_some()
        }
        IsographResolutionNode::SelectableNameWrapper(selectable_name_path) => {
            NavigationTarget::Schema(
                selectable_for_selectable_name_path(db, client, selectable_name_path)
                    .map(ReferenceTarget::Selectable)
                    .ok()?,
            )
            .wrap_some()
        }
        IsographResolutionNode::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                let parent = item_context(db, client, selection.parent.reference()).ok()?;
                selection_target(db, client, parent.reference(), selection.inner)
            }
            SelectionNameWrapperParent::AliasedSelection(selection) => {
                let set = selection.parent.parent.reference();
                match selection.inner.item.item.reference() {
                    SelectionItem::SelectionSet(_) => None,
                    item @ (SelectionItem::Field(_) | SelectionItem::Loadable(_)) => {
                        let field = item.selected_field()?;
                        let parent = entity_for_selection_set_path(db, client, set).ok()?;
                        selection_target(db, client, parent.reference(), field)
                    }
                    SelectionItem::Variant(variant) => {
                        let entity = entity_of_selection_set(db, client, set)?;
                        NavigationTarget::variant(entity, variant.name.item.0).wrap_some()
                    }
                }
            }
        },
        IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::LoadableDeclaration(_)
        | IsographResolutionNode::LoadableKeyword(_)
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
        | IsographResolutionNode::VariableDeclarationSlot(_)
        | IsographResolutionNode::VariableDeclarationList(_)
        | IsographResolutionNode::VariableDeclaration(_)
        | IsographResolutionNode::StringLiteralValueWrapper(_)
        | IsographResolutionNode::NumberValue(_)
        | IsographResolutionNode::BooleanValue(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::SelectionSet(_)
        | IsographResolutionNode::AliasedSelection(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::Wildcard(_)
        | IsographResolutionNode::MatchArms(_)
        | IsographResolutionNode::MatchArm(_)
        | IsographResolutionNode::MatchArmSlot(_)
        | IsographResolutionNode::VariantSelection(_)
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

fn selection_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionParent,
    selection: &Selection,
) -> Option<NavigationTarget> {
    parent
        .key(db, client, selection.name.item.0.unchecked_conversion())
        .ok()
        .map(ReferenceTarget::Selectable)
        .map(NavigationTarget::Schema)
}

pub(crate) fn entity_of_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
) -> Option<EntityName> {
    entity_for_selection_set_path(db, client, set)
        .ok()?
        .entity_name()
}

fn key_member(path: &ValueKeyNameWrapperPath<'_>) -> EntityMember {
    let entity = match path.parent.reference() {
        ValueKeyNameWrapperParent::ObjectEntry(entry) => {
            entry.parent.parent.parent.inner.entity.item.name.item.0
        }
        ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
            key.parent.parent.parent.inner.name.item.0
        }
    };
    EntityMember {
        entity,
        member: MemberName::Key(path.inner.0),
    }
}
