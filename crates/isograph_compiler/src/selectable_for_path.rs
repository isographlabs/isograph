use std::collections::{BTreeMap, HashMap};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName, VariantName};
use indexmap::{IndexSet, set::Slice};
use iso_types::{IsoType, TypeParameterName, root_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    ArgumentListParent, ArgumentPath, ArmPattern, IsographResolutionNode, MatchArmPath, MatchArms,
    MatchArmsPath, ParsedIsoLiteral, SelectableDeclaration, SelectableNameWrapperPath,
    SelectionBodyParent, SelectionItemParent, SelectionPath, SelectionSet, SelectionSetParent,
    SelectionSetPath, TypeAnnotation, VariableDeclaration, items_that_parsed, positioned_items,
};
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::declaration::{invalid_type, unparsed_type};
use crate::field_declaration::{
    field_declaration_diagnostic, field_literal, field_parameters, parent_parameters,
};
use crate::resolve_selection::{
    SelectionDetails, TypeArguments, field_key, field_of_key, record_type, selected_field,
    selection_details,
};
use crate::struct_member::{declaration_of_member, records_annotation};
use crate::type_parameter_for_path::type_parameters_in_scope;
use crate::validation::{ParentType, SelectableKey, no_target_message};
use crate::{
    ClientId, CompilationProfile, IsographDb, Selectable, field_type_parameters, named_type_head,
    selectable_named,
};

/// An unresolved annotation still supplies an outer name for navigation.
#[derive(Clone)]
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

    fn arm_payload<TProfile: CompilationProfile>(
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
                        "The wildcard requires a payload on every unmatched variant.",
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

    fn variant_payload<TProfile: CompilationProfile>(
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

    fn of_declaration<TProfile: CompilationProfile>(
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

    /// The record that a top-level `fn` reads.
    pub fn root() -> Self {
        Self::Typed(root_type())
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

    fn lookup<TProfile: CompilationProfile>(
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

enum SelectionLookup {
    Matched((SelectableKey, BTreeMap<TypeParameterName, IsoType>)),
    Written(SelectableKey),
}

impl SelectionLookup {
    fn key(&self) -> SelectableKey {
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

    fn nested<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        selection: &SelectionPath<'_>,
    ) -> DiagnosticResult<SelectionParent> {
        let key = self.key();
        if let Some(details) = self.details(
            db,
            client,
            type_parameters_in_scope(selection.parent.reference()).as_slice(),
            selection.inner.type_arguments.as_ref(),
        ) && let Some(target) = details.target
        {
            return SelectionParent::Typed(target).wrap_ok();
        }
        let (annotation, parameters) = written_target(db, client, key)?;
        let target = annotation.name.item.0;
        if parameters.contains(
            target
                .unchecked_conversion::<TypeParameterName>()
                .reference(),
        ) {
            return invalid_type().wrap_err();
        }
        if annotation.arguments.is_some() {
            return SelectionParent::Incomplete(target).wrap_ok();
        }
        SelectionParent::written(db, client, target).wrap_ok()
    }
}

/// The type of the records that a selection set under `key` reads, as the
/// declaration writes it, and the type parameters that it can name.
fn written_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<(&TypeAnnotation, IndexSet<TypeParameterName>)> {
    if let Some((_, member)) = declaration_of_member(db, client, key) {
        let annotation =
            records_annotation(member.type_.item.reference()).ok_or_else(invalid_type)?;
        let parameters = field_type_parameters(db, client, key).clone_err()?;
        return (annotation, parameters.parent.iter().copied().collect()).wrap_ok();
    }
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    let annotation = selectable_target(key, literal.item)?;
    (annotation.item.reference(), field_parameters(literal.item)).wrap_ok()
}

/// A step from the record of a declaration to the record of a nested
/// selection.
pub enum RecordStep<'a> {
    Record(&'a SelectionParent),
    Field(SelectableKey),
    Variant((EntityName, VariantName)),
}

/// The record that a selection reads.
pub fn item_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
) -> DiagnosticResult<SelectionParent> {
    item_context_with(db, client, parent, &mut |_| {})
}

/// The record that a selection reads. Visits the steps to it, outermost first,
/// up to the first step that has no answer. The record of a top-level `fn` is
/// not visited.
pub fn item_context_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    item_record(db, client, parent, &mut LiteralRecords::new(), visit)
}

/// The record that the selections of a set read.
pub fn entity_for_selection_set_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'_>,
) -> DiagnosticResult<SelectionParent> {
    selection_set_record(
        db,
        client,
        selection_set_path,
        &mut LiteralRecords::new(),
        &mut |_| {},
    )
}

pub fn entity_for_match_arms_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    arms: &MatchArmsPath<'_>,
) -> Option<EntityName> {
    selection_body_context_with(db, client, arms.parent.reference(), &mut |_| {})
        .ok()?
        .entity_name()
}

/// The record that the body of a field or an arm reads. Visits the steps to it
/// as [`item_context_with`] does.
pub fn selection_body_context_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    body: &SelectionBodyParent<'_>,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    body_record(db, client, body, &mut LiteralRecords::new(), visit)
}

/// The records of the selection sets of one literal that were looked up. The
/// key is the address of the set, which is unique while the parse is alive.
pub struct LiteralRecords(HashMap<*const SelectionSet, DiagnosticResult<SelectionParent>>);

impl LiteralRecords {
    fn new() -> Self {
        Self(HashMap::new())
    }

    /// The record that a selection of the literal reads.
    pub fn item_context<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        parent: &SelectionItemParent<'_>,
    ) -> DiagnosticResult<SelectionParent> {
        item_record(db, client, parent, self, &mut |_| {})
    }

    /// The record that the body of a field or an arm of the literal reads.
    pub fn body_context<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        body: &SelectionBodyParent<'_>,
    ) -> DiagnosticResult<SelectionParent> {
        body_record(db, client, body, self, &mut |_| {})
    }
}

/// Visits each path of a literal with the records of the literal, which are
/// dropped before the borrow of the parse ends.
pub fn for_each_path_with_records(
    parsed: &ParsedIsoLiteral,
    mut visit: impl FnMut(WithSpan<IsographResolutionNode<'_>>, &mut LiteralRecords),
) {
    let mut records = LiteralRecords::new();
    parsed.for_each_path(|path| visit(path, &mut records));
}

fn item_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
    records: &mut LiteralRecords,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    match parent.enclosing_item() {
        Ok(selection) => {
            let set = selection.parent.parent.reference();
            selection_set_record(db, client, set, records, visit)
        }
        Err(_) => SelectionParent::root().wrap_ok(),
    }
}

/// Does not visit the steps to a set that `records` has.
fn selection_set_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
    records: &mut LiteralRecords,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    let key = std::ptr::from_ref(set.inner);
    if let Some(record) = records.0.get(key.reference()) {
        return record.clone();
    }
    let record = new_selection_set_record(db, client, set, records, visit);
    records.0.insert(key, record.clone());
    record
}

fn new_selection_set_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
    records: &mut LiteralRecords,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    let record = match set.parent.reference() {
        SelectionSetParent::SelectableDeclaration(declaration) => {
            SelectionParent::of_declaration(db, client, declaration.inner)
        }
        SelectionSetParent::VariantSelection(selection) => {
            let parent = item_record(db, client, selection.parent.reference(), records, visit)?;
            let name = selection.inner.name.item.0;
            visit_variant(parent.reference(), name, visit);
            parent.require_payload(db, client, name)?
        }
        SelectionSetParent::Item(parent) => return item_record(db, client, parent, records, visit),
        SelectionSetParent::Selection(body) => {
            return body_record(db, client, body, records, visit);
        }
    };
    visit(RecordStep::Record(record.reference()));
    record.wrap_ok()
}

fn body_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    body: &SelectionBodyParent<'_>,
    records: &mut LiteralRecords,
    visit: &mut impl FnMut(RecordStep<'_>),
) -> DiagnosticResult<SelectionParent> {
    let record = match body {
        SelectionBodyParent::MatchArm(arm) => {
            let matched = arm.parent.parent.parent.reference();
            let parent = body_record(db, client, matched, records, visit)?;
            if let ArmPattern::Variant(name) = arm.inner.pattern.item.reference() {
                visit_variant(parent.reference(), name.0, visit);
            }
            parent.arm_payload(db, client, arm)?
        }
        SelectionBodyParent::Field(selection) => {
            let name = selection.inner.name.item.0.unchecked_conversion();
            let lookup = item_record(db, client, selection.parent.reference(), records, visit)?
                .lookup(db, client, name)?;
            visit(RecordStep::Field(lookup.key()));
            lookup.nested(db, client, selection)?
        }
    };
    visit(RecordStep::Record(record.reference()));
    record.wrap_ok()
}

fn visit_variant(
    parent: &SelectionParent,
    name: VariantName,
    visit: &mut impl FnMut(RecordStep<'_>),
) {
    if let Some(entity) = parent.entity_name() {
        visit(RecordStep::Variant((entity, name)));
    }
}

pub fn selection_hover<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> Option<(&'db Selectable, Option<SelectionDetails>)> {
    let name = selection.inner.name.item.0.unchecked_conversion();
    let lookup = item_context(db, client, selection.parent.reference())
        .ok()?
        .lookup(db, client, name)
        .ok()?;
    let selectable = selectable_named(db, client, lookup.key()).as_ref().ok()?;
    let details = lookup.details(
        db,
        client,
        type_parameters_in_scope(selection.parent.reference()).as_slice(),
        selection.inner.type_arguments.as_ref(),
    );
    (selectable, details).wrap_some()
}

/// The field that receives `argument`, its declaration, and its parameter for
/// `argument`.
pub fn parameter_for_argument<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    argument: &ArgumentPath<'_>,
) -> Option<(
    SelectableKey,
    &'db SelectableDeclaration,
    &'db VariableDeclaration,
)> {
    let list = argument.parent.parent.reference();
    let ArgumentListParent::Selection(selection) = list.parent.reference() else {
        return None;
    };
    let location = argument.parent.inner.item.location;
    let index = positioned_items(list.inner.0.as_slice())
        .position(|argument| argument.location == location)?;
    let parent = item_context(db, client, selection.parent.reference()).ok()?;
    let name = selection.inner.name.item.0.unchecked_conversion();
    let field = parent.key(db, client, name).ok()?;
    let declaration = field_literal(db, client, field)?.item;
    let parameters = declaration.variable_definitions.as_ref()?;
    let parameter = positioned_items(parameters.item.0.as_slice()).nth(index)?;
    (field, declaration, parameter.item.reference()).wrap_some()
}

pub(crate) fn selectable_target(
    key: SelectableKey,
    declaration: &SelectableDeclaration,
) -> DiagnosticResult<&WithSpan<TypeAnnotation>> {
    declaration
        .target_type
        .as_ref()
        .ok_or_else(|| Diagnostic::new(no_target_message(key), None))?
        .as_ref()
        .map_err(|()| unparsed_type())
}

pub fn selectable_for_selectable_name_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable_name_path: &SelectableNameWrapperPath<'_>,
) -> DiagnosticResult<SelectableKey> {
    SelectionParent::of_declaration(db, client, selectable_name_path.parent.inner)
        .declaration_key(selectable_name_path.inner.0)
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, DiagnosticResult};
    use intern::string_key::Intern;
    use isograph_parser::{IsographResolutionNode, parse_iso_literal, resolve_offset};
    use prelude::Postfix;
    use span::Span;

    use super::{item_context, selectable_for_selectable_name_path};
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
        let parent = item_context(db, CLIENT, selection.parent.reference())?;
        let key = parent.key(
            db,
            CLIENT,
            selection.inner.name.item.0.unchecked_conversion(),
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
    }

    #[test]
    fn the_selection_of_a_loadable_looks_up_the_selectable_on_root() {
        let db = IsographDb::<TestProfile>::default();
        let page = selectable_named_error(db.reference(), "Root", "page");
        assert!(page.is_some());
        assert_eq!(
            walk_at(db.reference(), "fn() => page", "page", 0).err(),
            page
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
