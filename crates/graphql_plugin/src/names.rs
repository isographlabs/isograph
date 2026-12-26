use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, EntityName};
use graphql_schema_parser::TypeDefinition;
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_parser::Boolean;
use prelude::{DuplicateKey, Postfix, vacant_entry_if_unique};
use span::{Span, WithSpan};

use crate::schema::Schema;

/// The kinds of names for which iso has different rules.
#[derive(Copy, Clone)]
pub(crate) enum NameKind {
    Entity,
    Selectable,
    Variant,
    Argument,
}

impl NameKind {
    /// `name` with the smallest change that makes it valid in iso.
    fn valid_name(self, name: &str) -> String {
        match self {
            Self::Entity | Self::Variant => with_uppercase_start(name),
            Self::Selectable => name.to_owned(),
            Self::Argument => match name.parse::<Boolean>() {
                Ok(Boolean::True | Boolean::False) => format!("{name}_"),
                Err(_) => name.to_owned(),
            },
        }
    }

    /// Two names of one group are the same name if this is equal for both.
    fn compared_name(self, name: &str) -> String {
        match self {
            Self::Entity | Self::Selectable => name.to_ascii_lowercase(),
            Self::Variant | Self::Argument => name.to_owned(),
        }
    }
}

/// The name in iso for each of `names`. `names` are all names of one group in
/// the schema, such as its types, or the fields of one type. `taken` are the
/// names in iso that something else already has.
///
/// A name that is valid and free does not change. Every other name gets a valid
/// form, with a `_` at the end until it is free. No two results are equal, so a
/// name in iso also leads back to its name in the schema.
pub(crate) fn iso_names<TName: Copy + Ord + Lookup, TIsoName: Copy + From<StringKey> + Lookup>(
    names: impl IntoIterator<Item = TName>,
    kind: NameKind,
    taken: &BTreeSet<TIsoName>,
) -> BTreeMap<TName, TIsoName> {
    let mut taken = taken
        .iter()
        .map(|name| kind.compared_name(name.lookup()))
        .collect::<BTreeSet<_>>();
    let names = names.into_iter().collect::<BTreeSet<_>>();
    let (kept, renamed) = names.into_iter().partition::<Vec<_>, _>(|name| {
        let name = name.lookup();
        kind.valid_name(name) == name && taken.insert(kind.compared_name(name))
    });
    let renamed = renamed.into_iter().map(|name| {
        let mut iso_name = kind.valid_name(name.lookup());
        while !taken.insert(kind.compared_name(iso_name.as_str())) {
            iso_name.push('_');
        }
        (name, iso_name.intern().to::<TIsoName>())
    });
    kept.into_iter()
        .map(|name| (name, name.lookup().intern().to::<TIsoName>()))
        .chain(renamed)
        .collect()
}

/// The items of one group by their names in iso. Of several items with the same
/// name in the schema, it has the first, and `report` receives the others.
pub(crate) fn by_iso_name<
    'a,
    TName: Copy + Ord + Lookup,
    TIsoName: Copy + Ord + From<StringKey> + Lookup,
    TItem,
>(
    items: impl Iterator<Item = (WithSpan<TName>, &'a TItem)>,
    kind: NameKind,
    mut report: impl FnMut(WithSpan<TName>),
) -> BTreeMap<TIsoName, &'a TItem> {
    let mut items_by_name = BTreeMap::new();
    for (name, item) in items {
        match vacant_entry_if_unique(&mut items_by_name, name.item) {
            Ok(entry) => {
                entry.insert(item);
            }
            Err(DuplicateKey(_)) => report(name),
        }
    }
    let names = iso_names(
        items_by_name.keys().copied(),
        kind,
        BTreeSet::new().reference(),
    );
    names
        .into_values()
        .zip(items_by_name.into_values())
        .collect()
}

/// The name of the entity for each type of a schema.
pub(crate) struct EntityNames(BTreeMap<EntityName, EntityName>);

impl EntityNames {
    pub fn new(
        types: impl Iterator<Item = EntityName>,
        built_in_entities: &BTreeSet<EntityName>,
    ) -> Self {
        Self(iso_names(
            types.filter(|type_| built_in_scalar(type_.dereference()).is_none()),
            NameKind::Entity,
            built_in_entities,
        ))
    }

    /// `None` if the schema has no such type, or if it is a built-in scalar.
    pub fn get(&self, type_: EntityName) -> Option<EntityName> {
        self.0.get(type_.reference()).copied()
    }

    /// The name of the entity for a type. If the type has no entity, `errors`
    /// has an error that says why.
    pub fn entity(
        &self,
        schema: &Schema,
        type_: WithSpan<EntityName>,
        errors: &mut Vec<Diagnostic<Span>>,
    ) -> Option<EntityName> {
        if let Some(scalar) = built_in_scalar(type_.item) {
            return scalar.intern().to::<EntityName>().wrap_some();
        }
        if let TypeDefinition::Interface(_) = schema.type_named(type_, errors)? {
            errors.push(Diagnostic::new(
                format!("`{}` is an interface, which has no entity.", type_.item),
                type_.location,
            ));
            return None;
        }
        self.get(type_.item)
    }
}

fn built_in_scalar(name: EntityName) -> Option<&'static str> {
    match name.lookup() {
        "ID" | "String" => "String".wrap_some(),
        "Int" | "Float" => "Number".wrap_some(),
        "Boolean" => "Boolean".wrap_some(),
        _ => None,
    }
}

/// `users` is `Users`, and `_text` is `V_text`.
fn with_uppercase_start(name: &str) -> String {
    let mut name = if name.starts_with('_') {
        format!("V{name}")
    } else {
        name.to_owned()
    };
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    name
}
