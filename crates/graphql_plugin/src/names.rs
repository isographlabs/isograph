use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, EntityName};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use iso_types::{BOOLEAN, NUMBER, STRING};
use isograph_parser::Boolean;
use prelude::Postfix;
use span::{Span, WithSpan};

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
fn iso_names<TName: Copy + Ord + Lookup, TIsoName: Copy + From<StringKey> + Lookup>(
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
/// name in the schema, it has the last, and each one after the first is an
/// error.
pub(crate) fn by_iso_name<
    'a,
    TName: Copy + Ord + Lookup,
    TIsoName: Copy + Ord + From<StringKey> + Lookup,
    TItem,
>(
    items: impl Iterator<Item = (WithSpan<TName>, &'a TItem)>,
    kind: NameKind,
    errors: &mut Vec<Diagnostic<Span>>,
) -> BTreeMap<TIsoName, &'a TItem> {
    let mut items_by_name = BTreeMap::new();
    for (name, item) in items {
        if items_by_name.insert(name.item, item).is_some() {
            errors.push(Diagnostic::new(
                format!("`{}` is defined more than once.", name.item.lookup()),
                name.location,
            ));
        }
    }
    let names = iso_names(
        items_by_name.keys().copied(),
        kind,
        BTreeSet::new().reference(),
    );
    items_by_name
        .into_iter()
        .map(|(name, item)| (names[name.reference()], item))
        .collect()
}

/// The name of the entity for each of `types`, and for each standard scalar.
pub(crate) fn entity_names(
    types: impl Iterator<Item = EntityName>,
    built_in_entities: &BTreeSet<EntityName>,
) -> BTreeMap<EntityName, EntityName> {
    let standard_scalars = [
        ("Boolean", BOOLEAN),
        ("Float", NUMBER),
        ("ID", STRING),
        ("Int", NUMBER),
        ("String", STRING),
    ]
    .map(|(scalar, entity)| {
        (
            scalar.intern().to::<EntityName>(),
            entity.intern().to::<EntityName>(),
        )
    })
    .to::<BTreeMap<_, _>>();
    let types = types.filter(|type_| !standard_scalars.contains_key(type_));
    let mut names = iso_names(types, NameKind::Entity, built_in_entities);
    names.extend(standard_scalars);
    names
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
