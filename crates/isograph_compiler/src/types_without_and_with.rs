use common_lang_types::{EntityName, LayerName, VariableName};
use indexmap::IndexSet;
use intern::string_key::Intern;
use iso_types::{CELL, SelectableKey, TypeParameterName, field_key};
use isograph_parser::{
    LayerEntry, LayerNameWrapper, SelectionItemParent, SelectionPath, Unwrap, UnwrapParent,
    UnwrapPath,
};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::check_value::{EnclosingSets, Scope, SelectionOwner};
use crate::enclosing_types::EnclosingType;
use crate::entity_definition::variants_with_type_argument;
use crate::entry_layers::{LayerAtEntry, ParentType};
use crate::field_declaration::{
    ReaderSelectionItem, argument_definitions, declared_parent, reader_selection,
    reader_selection_set, reader_unwrapped, reader_with_unwraps,
};
use crate::plan_layers::{PlanLayers, UnwrapPosition};
use crate::selectable_for_path::{LiteralRecords, item_record};
use crate::type_parameter_for_path::{
    SelectingDeclaration, declarations_around_item, parsed_variables,
};
use crate::{ArgumentDefinition, ClientId, CompilationProfile, HostLanguage, IsographDb};

pub struct TypesWithoutAndWith {
    pub without: String,
    pub with: String,
}

struct ScopeAtPath<'a> {
    owner: SelectionOwner<'a>,
    type_parameters: IndexSet<TypeParameterName>,
    variables: Vec<ArgumentDefinition>,
    parent: ParentType,
}

impl<'a> ScopeAtPath<'a> {
    fn of_item<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        item: &SelectionItemParent<'a>,
    ) -> Option<Self> {
        let mut records = LiteralRecords::new();
        let parent = item_record(db, client, item, &mut records, &mut |_| {}).ok()?;
        let declarations = declarations_around_item(item).collect::<Vec<_>>();
        Self::new(db, client, declarations.as_slice(), parent).wrap_some()
    }

    /// The first declaration is the innermost one.
    fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        declarations: &[SelectingDeclaration<'_, 'a>],
        parent: ParentType,
    ) -> Self {
        let type_parameters = declarations
            .iter()
            .flat_map(|declaration| declaration.declared_type_parameters())
            .map(|parameter| parameter.item.0)
            .collect::<IndexSet<_>>();
        let variables = declarations
            .iter()
            .flat_map(|declaration| parsed_variables(declaration.variable_definitions()));
        Self {
            owner: match declarations.last() {
                Some(SelectingDeclaration::Selectable(field)) => SelectionOwner::Field(field),
                Some(SelectingDeclaration::Loadable(_)) | None => SelectionOwner::Loadable,
            },
            variables: argument_definitions(db, client, type_parameters.as_slice(), variables),
            type_parameters,
            parent,
        }
    }

    fn scope(&self) -> Scope<'_> {
        Scope {
            owner: self.owner,
            type_parameters: self.type_parameters.as_slice(),
            variables: self.variables.as_slice(),
            enclosing_sets: EnclosingSets::EachIsClosed,
        }
    }

    fn types<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        unwrap: EntityName,
        item: &ReaderSelectionItem<VariableName>,
        mut layers: Option<PlanLayers>,
        position: UnwrapPosition,
    ) -> Option<TypesWithoutAndWith> {
        let mut variants = variants_with_type_argument(db, client, unwrap);
        (unwrap == *CELL || variants.next().is_some()).to_option()?;
        let field: Option<SelectableKey> = match self.owner {
            SelectionOwner::Field(field) => {
                let parent = declared_parent(db, client, field).ok()?;
                field_key(field.name.item.0, parent.reference()).wrap_some()
            }
            SelectionOwner::Loadable => None,
        };
        let type_ = |layers: Option<&PlanLayers>, stays| {
            TProfile::HostLanguage::reader_item_type(db, client, field, item, layers, stays).ok()
        };
        let with = type_(layers.as_ref(), None)?;
        if let Some(PlanLayers::Unwrapped(unwrapped)) = layers.as_mut() {
            unwrapped.unwraps.remove(position.index);
        }
        let without = type_(layers.as_ref(), position.wrap_some())?;
        TypesWithoutAndWith { without, with }.wrap_some()
    }
}

pub fn types_without_and_with_unwrap<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    unwrap: &UnwrapPath<'_>,
) -> Option<TypesWithoutAndWith> {
    let ((reader, layers), index, scope) = match unwrap.parent.reference() {
        UnwrapParent::SelectableDeclaration(field) => {
            let field = field.inner;
            let record = declared_parent(db, client, field).ok()?.to();
            let declaration = SelectingDeclaration::Selectable(field);
            let parent = ParentType::of_record(record);
            let scope = ScopeAtPath::new(db, client, &[declaration], parent);
            let set = field.selection_set.as_ref()?.item.reference();
            let unwraps = field.unwraps.iter();
            let parent = scope.parent.reference();
            let reader = reader_with_unwraps(db, client, parent, unwraps.clone(), |parent| {
                reader_selection_set(db, client, scope.scope(), parent, set)
                    .map(|(reader, layers)| (ReaderSelectionItem::SelectionSet(reader), layers))
            });
            (reader.ok()?, index_of_unwrap(unwraps, unwrap)?, scope)
        }
        UnwrapParent::UnwrappedSelection(unwrapped) => {
            let scope = ScopeAtPath::of_item(db, client, unwrapped.parent.reference())?;
            let parent = scope.parent.reference();
            let reader = reader_unwrapped(db, client, scope.scope(), parent, unwrapped.inner);
            let unwraps = unwrapped.inner.unwraps.iter();
            (reader.ok()?, index_of_unwrap(unwraps, unwrap)?, scope)
        }
    };
    let position = UnwrapPosition {
        unwrapped: scope.parent.enclosing_types().place_count(),
        index,
    };
    scope.types(
        db,
        client,
        unwrap.inner.name.item.0,
        reader.reference(),
        layers,
        position,
    )
}

fn index_of_unwrap<'a>(
    mut unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    unwrap: &UnwrapPath<'_>,
) -> Option<usize> {
    unwraps.position(|other| std::ptr::eq(other.item.reference(), unwrap.inner))
}

/// `layer` is the layer of `entry`. `None` if it stays at the field.
pub fn types_without_and_with_entry<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
    entry: &WithSpan<LayerEntry>,
    layer: &LayerAtEntry,
) -> Option<TypesWithoutAndWith> {
    let removed_by = layer.removed_by?;
    let type_name = layer.type_.entity_name()?;
    // Another entry of the field can be for the same unwrap. With a name that
    // no author can write, this entry has an unwrap of its own.
    let name = "".intern().to::<LayerName>();
    let mut selected = selection.inner.clone();
    selected
        .entries
        .iter_mut()
        .find(|other| other.location == entry.location)?
        .item = LayerEntry::Name(LayerNameWrapper(name));
    let mut scope = ScopeAtPath::of_item(db, client, selection.parent.reference())?;
    let of_entry = EnclosingType {
        type_name,
        introduced: name.with_span(entry.location).wrap_some(),
    };
    let position = scope.parent.push_unwrap_beside(removed_by, of_entry);
    let (reader, layers) = reader_selection(
        db,
        client,
        scope.scope(),
        scope.parent.reference(),
        selected.reference(),
    )
    .ok()?;
    scope.types(
        db,
        client,
        type_name,
        ReaderSelectionItem::Field(reader).reference(),
        layers,
        position,
    )
}
