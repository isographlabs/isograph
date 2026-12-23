use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName, VariantName};
use indexmap::set::Slice;
use iso_types::{IsoType, TypeParameterName};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    ArmPattern, LoadableDeclaration, MatchArmPath, MatchArms, MatchArmsPath, SelectableDeclaration,
    SelectableNameWrapperParent, SelectableNameWrapperPath, Selection, SelectionBodyParent,
    SelectionSetParent, SelectionSetPath, TypeAnnotation, items_that_parsed,
};
use prelude::Postfix;
use span::WithSpan;

use crate::field_declaration::{
    field_declaration_diagnostic, field_literal, field_parameters, parent_parameters,
};
use crate::resolve_selection::{
    SelectionDetails, TypeArguments, field_key, field_of_key, record_type, selected_field,
    selection_details,
};
use crate::validation::{ParentType, SelectableKey, SelectionSetOnFieldWithoutTargetError};
use crate::{
    ClientId, CompilationProfile, IsographDb, Selectable, TargetTypeError, named_type_head,
    selectable_named,
};

/// An unresolved annotation still supplies an outer name for navigation.
pub enum SelectionParent {
    Typed(IsoType),
    Written(EntityName),
    Incomplete(EntityName),
}

fn concrete_entity(ty: &IsoType) -> Option<&iso_types::EntityType> {
    let IsoType::Entity(entity) = ty else {
        return None;
    };
    entity
        .arguments()
        .iter()
        .try_for_each(|argument| concrete_entity(argument).map(|_| ()))?;
    entity.wrap_some()
}

impl SelectionParent {
    pub fn entity_name(&self) -> Option<EntityName> {
        match self {
            Self::Typed(ty) => ty.entity_name(),
            Self::Written(name) | Self::Incomplete(name) => name.dereference().wrap_some(),
        }
    }

    fn require_payload<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: VariantName,
    ) -> DiagnosticResult<Self> {
        self.variant_payload(db, client, name).ok_or_else(|| {
            Diagnostic::new(format!("Cannot resolve the payload of `{name}`."), None)
        })
    }

    pub fn arm_payload<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        arm: &MatchArmPath<'_>,
    ) -> DiagnosticResult<Self> {
        match arm.inner.pattern.item.reference() {
            ArmPattern::Variant(name) => self.require_payload(db, client, name.0),
            ArmPattern::Wildcard(_) => self
                .wildcard_payload(db, client, arm.parent.parent.inner)
                .ok_or_else(|| {
                    Diagnostic::new(
                        "The wildcard requires a payload on every unmatched variant.".to_owned(),
                        None,
                    )
                }),
        }
    }

    fn wildcard_payload<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        arms: &MatchArms,
    ) -> Option<Self> {
        let entity = crate::declaration::constructor_shape(db, client, self.entity_name()?)
            .as_ref()
            .ok()?;
        let ConstructorShape::Enum(MemberNames::Complete(names)) = entity.shape.reference() else {
            return None;
        };
        let named = items_that_parsed(arms.0.reference())
            .filter_map(|arm| match arm.item.pattern.item.reference() {
                ArmPattern::Variant(name) => name.0.wrap_some(),
                ArmPattern::Wildcard(_) => None,
            })
            .collect::<std::collections::BTreeSet<_>>();
        crate::resolve_selection::wildcard_payload(names, named.reference())
            .ok()
            .map(Self::Typed)
    }

    pub fn variant_payload<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        variant: VariantName,
    ) -> Option<Self> {
        if let Self::Typed(parent) = self {
            let parent = ParentType {
                type_: parent,
                type_source: None,
            };
            let (_, payload) = crate::resolve_selection::resolve_variant(
                db,
                client,
                parent,
                variant,
                &mut |_| {},
            )?;
            return payload.map(Self::Typed);
        }
        let member = crate::EntityMember {
            entity: self.entity_name()?,
            member: crate::MemberName::Variant(variant),
        };
        let (_, crate::MemberType::Variant((_, Some(ty)))) =
            crate::member_type(db, client, member).as_ref()?
        else {
            return None;
        };
        let IsoType::Entity(record) = ty else {
            return None;
        };
        if let Some(concrete) = concrete_entity(ty) {
            return Self::Typed(IsoType::Entity(concrete.clone())).wrap_some();
        }
        Self::Incomplete(record.name()).wrap_some()
    }

    pub fn of_declaration<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: &SelectableDeclaration,
    ) -> Self {
        Self::of_annotation(
            db,
            client,
            parent_parameters(field).as_slice(),
            field.parent_type.reference(),
        )
    }

    pub fn of_loadable<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        loadable: &LoadableDeclaration,
    ) -> Self {
        Self::of_annotation(db, client, Slice::new(), loadable.parent_type.reference())
    }

    fn of_annotation<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        parameters: &Slice<TypeParameterName>,
        annotation: &WithSpan<TypeAnnotation>,
    ) -> Self {
        let name = annotation.item.name.item.0;
        match record_type(db, client, parameters, annotation) {
            Ok(record) => Self::Typed(record),
            Err(_) if annotation.item.arguments.is_some() || !parameters.is_empty() => {
                Self::Incomplete(name)
            }
            Err(_) => Self::written(db, client, name),
        }
    }

    fn written<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Self {
        if named_type_head(db, client, entity).is_ok_and(|head| head.apply(Vec::new()).is_err()) {
            Self::Incomplete(entity)
        } else {
            Self::Written(entity)
        }
    }

    fn declaration_key(&self, name: SelectableName) -> DiagnosticResult<SelectableKey> {
        match self {
            Self::Typed(record) => field_key(name, record).wrap_ok(),
            Self::Written(entity) => SelectableKey::bare(entity.dereference(), name).wrap_ok(),
            Self::Incomplete(entity) => Diagnostic::new(
                format!("The parent type of field `{entity}.{name}` could not be resolved."),
                None,
            )
            .wrap_err(),
        }
    }

    pub fn key<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> DiagnosticResult<SelectableKey> {
        self.lookup(db, client, name).map(|lookup| lookup.key())
    }

    pub fn lookup<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> DiagnosticResult<SelectionLookup> {
        if let Self::Typed(record) = self {
            if let Some(matched) = selected_field(db, client, record, name) {
                return SelectionLookup::Matched(matched).wrap_ok();
            }
            let key = field_key(name, record);
            if field_of_key(db, client, key).is_some() {
                return field_declaration_diagnostic(key).wrap_err();
            }
            return SelectionLookup::Written(key).wrap_ok();
        }
        self.declaration_key(name).map(SelectionLookup::Written)
    }
}

pub enum SelectionLookup {
    Matched((SelectableKey, BTreeMap<TypeParameterName, IsoType>)),
    Written(SelectableKey),
}

impl SelectionLookup {
    pub fn key(&self) -> SelectableKey {
        match self {
            Self::Matched((key, _)) | Self::Written(key) => key.dereference(),
        }
    }

    fn details<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        scope: &Slice<TypeParameterName>,
        type_arguments: Option<&TypeArguments>,
    ) -> Option<SelectionDetails> {
        let Self::Matched((key, bindings)) = self else {
            return None;
        };
        selection_details(db, client, scope, key, bindings, type_arguments)
    }

    pub fn nested<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: &SelectableDeclaration,
        selection: &Selection,
    ) -> DiagnosticResult<SelectionParent> {
        let key = self.key();
        if let Some(details) = self.details(
            db,
            client,
            field_parameters(field).as_slice(),
            selection.type_arguments.as_ref(),
        ) && let Some(target) = details.target
        {
            return SelectionParent::Typed(target).wrap_ok();
        }
        let literal =
            field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
        let declaration = literal.item;
        let annotation = selectable_target(key, declaration)?;
        let target = annotation.item.name.item.0;
        if field_parameters(declaration).contains(
            target
                .unchecked_conversion::<TypeParameterName>()
                .reference(),
        ) {
            return TargetTypeError::Invalid.to::<Diagnostic>().wrap_err();
        }
        if annotation.item.arguments.is_some() {
            return SelectionParent::Incomplete(target).wrap_ok();
        }
        SelectionParent::written(db, client, target).wrap_ok()
    }
}

pub fn selectable_for_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
    selection: &Selection,
) -> DiagnosticResult<SelectableKey> {
    let parent = entity_for_selection_set_path(db, client, set)?;
    parent.key(db, client, selection.name.item.0.unchecked_conversion())
}

pub fn entity_for_selection_set_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'_>,
) -> DiagnosticResult<SelectionParent> {
    selection_context(db, client, selection_set_path).map(|(_, parent)| parent)
}

fn selection_context<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'a>,
) -> DiagnosticResult<(&'a SelectableDeclaration, SelectionParent)> {
    match selection_set_path.parent.reference() {
        SelectionSetParent::SelectableDeclaration(declaration) => (
            declaration.inner,
            SelectionParent::of_declaration(db, client, declaration.inner),
        )
            .wrap_ok(),
        SelectionSetParent::VariantSelection(selection) => {
            let (field, parent) =
                selection_context(db, client, selection.parent.parent.parent.reference())?;
            let name = selection.inner.name.item.0;
            let payload = parent.require_payload(db, client, name)?;
            (field, payload).wrap_ok()
        }
        SelectionSetParent::AliasedSelection(selection) => {
            selection_context(db, client, selection.parent.parent.reference())
        }
        SelectionSetParent::Selection(body) => selection_body_context(db, client, body),
    }
}

pub fn entity_for_match_arms_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    arms: &MatchArmsPath<'_>,
) -> Option<EntityName> {
    selection_body_context(db, client, arms.parent.reference())
        .ok()?
        .1
        .entity_name()
}

fn selection_body_context<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    body: &SelectionBodyParent<'a>,
) -> DiagnosticResult<(&'a SelectableDeclaration, SelectionParent)> {
    match body {
        SelectionBodyParent::MatchArm(arm) => {
            let (field, parent) =
                selection_body_context(db, client, arm.parent.parent.parent.reference())?;
            let payload = parent.arm_payload(db, client, arm)?;
            (field, payload).wrap_ok()
        }
        SelectionBodyParent::Field(selection) => {
            let (field, parent) =
                selection_context(db, client, selection.parent.parent.parent.reference())?;
            let lookup = parent.lookup(
                db,
                client,
                selection.inner.name.item.0.unchecked_conversion(),
            )?;
            (field, lookup.nested(db, client, field, selection.inner)?).wrap_ok()
        }
    }
}

pub fn selection_hover<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
    selection: &Selection,
) -> Option<(&'db Selectable, Option<SelectionDetails>)> {
    let (field, parent) = selection_context(db, client, set).ok()?;
    let lookup = parent
        .lookup(db, client, selection.name.item.0.unchecked_conversion())
        .ok()?;
    let selectable = selectable_named(db, client, lookup.key()).as_ref().ok()?;
    let details = lookup.details(
        db,
        client,
        field_parameters(field).as_slice(),
        selection.type_arguments.as_ref(),
    );
    (selectable, details).wrap_some()
}

pub fn loadable_hover<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    loadable: &LoadableDeclaration,
) -> Option<(&'db Selectable, Option<SelectionDetails>)> {
    let parent = SelectionParent::of_loadable(db, client, loadable);
    let lookup = parent.lookup(db, client, loadable.name.item.0).ok()?;
    let selectable = selectable_named(db, client, lookup.key()).as_ref().ok()?;
    let details = lookup.details(db, client, Slice::new(), loadable.type_arguments.as_ref());
    (selectable, details).wrap_some()
}

pub(crate) fn selectable_target(
    key: SelectableKey,
    declaration: &SelectableDeclaration,
) -> DiagnosticResult<&WithSpan<TypeAnnotation>> {
    declaration
        .target_type
        .as_ref()
        .ok_or_else(|| {
            Diagnostic::new(SelectionSetOnFieldWithoutTargetError(key).to_string(), None)
        })?
        .as_ref()
        .map_err(|()| TargetTypeError::Unparsed.to())
}

pub fn selectable_for_selectable_name_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable_name_path: &SelectableNameWrapperPath<'_>,
) -> DiagnosticResult<SelectableKey> {
    let name = selectable_name_path.inner.0;
    match selectable_name_path.parent.reference() {
        SelectableNameWrapperParent::LoadableDeclaration(loadable) => {
            SelectionParent::of_loadable(db, client, loadable.inner).key(db, client, name)
        }
        SelectableNameWrapperParent::SelectableDeclaration(field) => {
            SelectionParent::of_declaration(db, client, field.inner).declaration_key(name)
        }
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, DiagnosticResult};
    use intern::string_key::Intern;
    use isograph_parser::{IsographResolutionNode, parse_iso_literal, resolve_offset};
    use prelude::Postfix;
    use span::Span;

    use super::{selectable_for_selectable_name_path, selectable_for_selection};
    use crate::test_profile::{CLIENT, TestProfile};
    use crate::{IsographDb, Selectable, SelectableKey, selectable_named};

    fn walk_at(
        db: &IsographDb<TestProfile>,
        text: &str,
        needle: &str,
        nth: usize,
    ) -> DiagnosticResult<Selectable> {
        let (start, _) = text
            .match_indices(needle)
            .nth(nth)
            .expect("the fixture contains the needle");
        let parsed = parse_iso_literal(text);
        assert_eq!(parsed.errors, vec![], "for literal {text:?}");
        let start = start as u32;
        let node = resolve_offset(parsed.reference(), Span::new(start, start + 1))
            .expect("the fixture parses to an item");
        let IsographResolutionNode::SelectionNameWrapper(selection_name_path) = node else {
            panic!("expected {needle:?} to resolve to a selection name, got {node}");
        };
        let isograph_parser::SelectionNameWrapperParent::Selection(selection) =
            selection_name_path.parent
        else {
            panic!("the fixture selects a field");
        };
        let key = selectable_for_selection(
            db,
            CLIENT,
            selection.parent.parent.parent.reference(),
            selection.inner,
        )?;
        selectable_named(db, CLIENT, key).clone()
    }

    fn declaration_name_at(
        db: &IsographDb<TestProfile>,
        text: &str,
        needle: &str,
    ) -> DiagnosticResult<Selectable> {
        let start = text.find(needle).expect("the fixture contains the needle") as u32;
        let parsed = parse_iso_literal(text);
        assert_eq!(parsed.errors, vec![], "for literal {text:?}");
        let node = resolve_offset(parsed.reference(), Span::new(start, start + 1))
            .expect("the fixture parses to an item");
        let IsographResolutionNode::SelectableNameWrapper(selectable_name_path) = node else {
            panic!("expected {needle:?} to resolve to a selectable name, got {node}");
        };
        let key =
            selectable_for_selectable_name_path(db, CLIENT, selectable_name_path.reference())?;
        selectable_named(db, CLIENT, key).clone()
    }

    fn selectable_named_error(
        db: &IsographDb<TestProfile>,
        entity: &str,
        selectable: &str,
    ) -> Option<Diagnostic> {
        selectable_named(
            db,
            CLIENT,
            SelectableKey::bare(entity.intern().to(), selectable.intern().to()),
        )
        .clone()
        .err()
    }

    #[test]
    fn a_declaration_name_looks_up_the_selectable_on_its_parent_type() {
        let db = IsographDb::<TestProfile>::default();
        let pet_x = selectable_named_error(db.reference(), "Pet", "x");
        assert!(pet_x.is_some());
        assert_eq!(
            declaration_name_at(db.reference(), "field Pet.x { id }", "x {").err(),
            pet_x
        );
        assert_eq!(
            declaration_name_at(db.reference(), "loadable Query.X", "X").err(),
            selectable_named_error(db.reference(), "Query", "X")
        );
    }

    #[test]
    fn a_top_level_selection_looks_up_the_declarations_parent_type() {
        let db = IsographDb::<TestProfile>::default();
        let id = selectable_named_error(db.reference(), "Pet", "id");
        assert!(id.is_some());
        assert_eq!(
            walk_at(db.reference(), "field Pet.fullName { id }", "id", 0).err(),
            id
        );
    }

    #[test]
    fn a_nested_selection_looks_up_its_parent_selection_first() {
        let db = IsographDb::<TestProfile>::default();
        let text = "field Pet.fullName { owner { name } }";
        let owner = selectable_named_error(db.reference(), "Pet", "owner");
        assert_eq!(walk_at(db.reference(), text, "name", 0).err(), owner);
        assert_eq!(walk_at(db.reference(), text, "owner", 0).err(), owner);
    }

    #[test]
    fn an_aliased_selection_looks_up_the_declarations_parent_type() {
        let db = IsographDb::<TestProfile>::default();
        let text = "field Pet.fullName { b: bar }";
        let bar = selectable_named_error(db.reference(), "Pet", "bar");
        assert_eq!(walk_at(db.reference(), text, "bar", 0).err(), bar);
    }
}
