# Parameter indices for overlap unification

Upstream compares scalar, union and plural types recursively in `../isograph/crates/isograph_schema/src/validate_argument_types.rs:54-114`. In i2, two generic parents can match the same record even when neither matches the other. For example, `Result<T, String>` and `Result<Number, T>` overlap on `Result<Number, String>`. Each declaration binds its own `T`.

## Scope and output

`common_record` returns the most general finite record that both parents match, or `None` when no such record exists. It assigns free parameters the names `T0`, `T1` and so on in order of first occurrence in the result. The overlap of `Result<T, U>` and `Result<V, Option<T>>` is `Result<T0, Option<T1>>`. Renaming either parent's parameters preserves the reported record.

The public signatures, `IsoType`, one-way matching, parent keys, entity identity, argument order and set of overlapping declarations stay the same. Only overlap witnesses change their parameter names.

## Algorithm

`parent_key` and `common_record` share `key_of`. Each parent has its own map from parameter name to position. The public key and the earlier parent start at zero. The later parent starts at the number of distinct parameters in the earlier one. Repeated occurrences in one parent have one position.

`unify` follows bindings with `bound` and pairs equal entities' arguments in order. It binds the larger of two distinct free positions to the smaller. For an entity and a free position, it binds the position to the entity. `bind_type_parameter` borrows each replacement from one of the two keys. `occurs_check` rejects a replacement that reaches the position being bound. Its visited set belongs to one proposed binding because the next binding changes the graph. `applied` walks the earlier key under the substitution and assigns names only to the free positions it encounters.

## Integration limit for step 38

Before `fields_named` uses `common_record` for diagnostics, the compiler needs a way to report a large finite witness without fully expanding it. Each pair of bindings `Xi = Result<Yi, Yi>` and `Yi = Result<Xi+1, Xi+1>` quadruples the number of occurrences of the next parameter. The visited set bounds one occurs check. The exact `IsoType` result still owns every occurrence, and comparing bound entities can also repeat work. Step 38 must handle a large finite overlap and distinguish it from an infinite type.

## Production code

The before block copies the production code of `crates/iso_types/src/matching.rs` at `622c04abe` verbatim. The after block changes the unifier and witness construction, removes the name rewrite and its `Lookup` import, and adds the offset to `key_of`.

```rust
// from crates/iso_types/src/matching.rs (before)
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityName, EntityType, IsoType, TypeKind, TypeParameterName};

/// The bindings that make the parent equal to the record. Only the parent's
/// type parameters can bind, and each has a single binding.
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let mut bindings = BTreeMap::new();
    bind(parent, record, &mut bindings)?;
    bindings.wrap_some()
}

fn bind(
    pattern: &IsoType,
    record: &IsoType,
    bindings: &mut BTreeMap<TypeParameterName, IsoType>,
) -> Option<()> {
    match (pattern.kind(), record.kind()) {
        (TypeKind::Parameter(name), _) => match bindings.entry(name.dereference()) {
            Entry::Occupied(bound) => (bound.get() == record).to_option(),
            Entry::Vacant(slot) => {
                slot.insert(record.clone());
                ().wrap_some()
            }
        },
        (TypeKind::Entity(pattern), TypeKind::Entity(record)) => {
            matching_arguments(pattern, record)?
                .try_for_each(|(pattern, record)| bind(pattern, record, bindings))
        }
        (TypeKind::Entity(_), TypeKind::Parameter(_)) => None,
    }
}

fn matching_arguments<'a>(
    left: &'a EntityType,
    right: &'a EntityType,
) -> Option<impl Iterator<Item = (&'a IsoType, &'a IsoType)>> {
    if left.name != right.name || left.arguments.len() != right.arguments.len() {
        return None;
    }
    left.arguments
        .iter()
        .zip(right.arguments.iter())
        .wrap_some()
}

/// The most general record that both parents match. The earlier parent's
/// parameters keep their names. A later parameter keeps its name unless the
/// record also contains an earlier parameter of that name, in which case
/// the later parameter takes an apostrophe.
pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType> {
    // An apostrophe cannot occur in a source identifier.
    let mut later = later.clone();
    rename_parameters(&mut later, |name| format!("{name}'").intern().to());
    let mut unifier = BTreeMap::new();
    unify(earlier, later.reference(), &mut unifier)?;

    let mut names = BTreeSet::new();
    let mut record = applied(earlier, unifier.reference(), &mut names);
    rename_parameters(&mut record, |name| {
        if let Some(original) = name.lookup().strip_suffix('\'') {
            let original = original.intern().to::<TypeParameterName>();
            if !names.contains(original.reference()) {
                return original;
            }
        }
        name
    });
    record.wrap_some()
}

fn rename_parameters(
    type_: &mut IsoType,
    rename: impl Fn(TypeParameterName) -> TypeParameterName + Copy,
) {
    match &mut type_.0 {
        TypeKind::Parameter(name) => *name = rename(name.dereference()),
        TypeKind::Entity(entity) => entity
            .arguments
            .iter_mut()
            .for_each(|argument| rename_parameters(argument, rename)),
    }
}

fn unify<'a>(
    earlier: &'a IsoType,
    later: &'a IsoType,
    unifier: &mut BTreeMap<TypeParameterName, &'a IsoType>,
) -> Option<()> {
    let earlier = bound(earlier, unifier);
    let later = bound(later, unifier);
    match (earlier.kind(), later.kind()) {
        (TypeKind::Parameter(left), TypeKind::Parameter(right)) if left == right => ().wrap_some(),
        // Following a binding can put a later parameter on the left.
        (TypeKind::Parameter(name), TypeKind::Parameter(_)) if name.lookup().ends_with('\'') => {
            bind_type_parameter(name.dereference(), later, unifier)
        }
        (_, TypeKind::Parameter(name)) => bind_type_parameter(name.dereference(), earlier, unifier),
        (TypeKind::Parameter(name), _) => bind_type_parameter(name.dereference(), later, unifier),
        (TypeKind::Entity(earlier), TypeKind::Entity(later)) => matching_arguments(earlier, later)?
            .try_for_each(|(earlier, later)| unify(earlier, later, unifier)),
    }
}

fn bound<'a>(
    mut type_: &'a IsoType,
    unifier: &BTreeMap<TypeParameterName, &'a IsoType>,
) -> &'a IsoType {
    while let TypeKind::Parameter(name) = type_.kind()
        && let Some(binding) = unifier.get(name)
    {
        type_ = binding;
    }
    type_
}

fn bind_type_parameter<'a>(
    name: TypeParameterName,
    type_: &'a IsoType,
    unifier: &mut BTreeMap<TypeParameterName, &'a IsoType>,
) -> Option<()> {
    occurs_check(name, type_, unifier)?;
    unifier.insert(name, type_);
    ().wrap_some()
}

/// Binding a parameter to a type containing it would require an infinite type.
fn occurs_check(
    name: TypeParameterName,
    type_: &IsoType,
    unifier: &BTreeMap<TypeParameterName, &IsoType>,
) -> Option<()> {
    match bound(type_, unifier).kind() {
        TypeKind::Parameter(other) => (name != other.dereference()).to_option(),
        TypeKind::Entity(entity) => entity
            .arguments
            .iter()
            .try_for_each(|argument| occurs_check(name, argument, unifier)),
    }
}

/// The record and its free parameters after following all bindings.
fn applied(
    type_: &IsoType,
    unifier: &BTreeMap<TypeParameterName, &IsoType>,
    names: &mut BTreeSet<TypeParameterName>,
) -> IsoType {
    match bound(type_, unifier).kind() {
        TypeKind::Parameter(name) => {
            names.insert(name.dereference());
            IsoType::parameter(name.dereference())
        }
        TypeKind::Entity(entity) => IsoType(TypeKind::Entity(EntityType {
            name: entity.name,
            arguments: entity
                .arguments
                .iter()
                .map(|argument| applied(argument, unifier, names))
                .collect(),
        })),
    }
}

/// The parent with type parameters numbered in order of first occurrence.
pub fn parent_key(parent: &IsoType) -> ParentKey {
    key_of(parent, &mut BTreeMap::new())
}

fn key_of(type_: &IsoType, positions: &mut BTreeMap<TypeParameterName, usize>) -> ParentKey {
    match type_.kind() {
        TypeKind::Entity(entity) => ParentKey::Entity(ParentKeyEntity {
            name: entity.name,
            arguments: entity
                .arguments
                .iter()
                .map(|argument| key_of(argument, positions))
                .collect(),
        }),
        TypeKind::Parameter(name) => {
            let next = positions.len();
            ParentKey::Position(
                positions
                    .entry(name.dereference())
                    .or_insert(next)
                    .dereference(),
            )
        }
    }
}

/// Parents that differ only in their type parameter names have the same key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParentKey {
    Entity(ParentKeyEntity),
    Position(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParentKeyEntity {
    pub name: EntityName,
    pub arguments: Vec<ParentKey>,
}

/// The types on which the field can be selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKeyKind<'a> {
    EveryType,
    /// Every application of this entity, including a bare name like User.
    General(EntityName),
    /// Only applications with these types or repeated positions.
    Specific(&'a ParentKeyEntity),
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_> {
        match self {
            ParentKey::Position(_) => ParentKeyKind::EveryType,
            ParentKey::Entity(entity) => {
                let mut seen = BTreeSet::new();
                if entity.arguments.iter().all(|argument| {
                    matches!(argument, ParentKey::Position(position) if seen.insert(position))
                }) {
                    ParentKeyKind::General(entity.name)
                } else {
                    ParentKeyKind::Specific(entity)
                }
            }
        }
    }
}

```

```rust
// from crates/iso_types/src/matching.rs (after)
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityName, EntityType, IsoType, TypeKind, TypeParameterName};

/// The bindings that make the parent equal to the record. Only the parent's
/// type parameters can bind, and each has a single binding.
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let mut bindings = BTreeMap::new();
    bind(parent, record, &mut bindings)?;
    bindings.wrap_some()
}

fn bind(
    pattern: &IsoType,
    record: &IsoType,
    bindings: &mut BTreeMap<TypeParameterName, IsoType>,
) -> Option<()> {
    match (pattern.kind(), record.kind()) {
        (TypeKind::Parameter(name), _) => match bindings.entry(name.dereference()) {
            Entry::Occupied(bound) => (bound.get() == record).to_option(),
            Entry::Vacant(slot) => {
                slot.insert(record.clone());
                ().wrap_some()
            }
        },
        (TypeKind::Entity(pattern), TypeKind::Entity(record)) => {
            matching_arguments(pattern, record)?
                .try_for_each(|(pattern, record)| bind(pattern, record, bindings))
        }
        (TypeKind::Entity(_), TypeKind::Parameter(_)) => None,
    }
}

fn matching_arguments<'a>(
    left: &'a EntityType,
    right: &'a EntityType,
) -> Option<impl Iterator<Item = (&'a IsoType, &'a IsoType)>> {
    if left.name != right.name || left.arguments.len() != right.arguments.len() {
        return None;
    }
    left.arguments
        .iter()
        .zip(right.arguments.iter())
        .wrap_some()
}

/// The most general finite record that both parents match. Its free
/// parameters are T0, T1, … in order of first occurrence.
pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType> {
    let mut positions = BTreeMap::new();
    let earlier = key_of(earlier, &mut positions, 0);
    let later = key_of(later, &mut BTreeMap::new(), positions.len());
    let mut unifier = BTreeMap::new();
    unify(earlier.reference(), later.reference(), &mut unifier)?;
    applied(
        earlier.reference(),
        unifier.reference(),
        &mut BTreeMap::new(),
    )
    .wrap_some()
}

fn unify<'a>(
    earlier: &'a ParentKey,
    later: &'a ParentKey,
    unifier: &mut BTreeMap<usize, &'a ParentKey>,
) -> Option<()> {
    let earlier = bound(earlier, unifier);
    let later = bound(later, unifier);
    match (earlier, later) {
        (ParentKey::Position(left), ParentKey::Position(right)) if left == right => ().wrap_some(),
        (ParentKey::Position(left), ParentKey::Position(right)) if left > right => {
            bind_type_parameter(left.dereference(), later, unifier)
        }
        (_, ParentKey::Position(position)) => {
            bind_type_parameter(position.dereference(), earlier, unifier)
        }
        (ParentKey::Position(position), _) => {
            bind_type_parameter(position.dereference(), later, unifier)
        }
        (ParentKey::Entity(left), ParentKey::Entity(right)) => {
            if left.name != right.name || left.arguments.len() != right.arguments.len() {
                return None;
            }
            left.arguments
                .iter()
                .zip(right.arguments.iter())
                .try_for_each(|(left, right)| unify(left, right, unifier))
        }
    }
}

fn bound<'a>(mut type_: &'a ParentKey, unifier: &BTreeMap<usize, &'a ParentKey>) -> &'a ParentKey {
    while let ParentKey::Position(position) = type_
        && let Some(binding) = unifier.get(position)
    {
        type_ = binding;
    }
    type_
}

fn bind_type_parameter<'a>(
    position: usize,
    type_: &'a ParentKey,
    unifier: &mut BTreeMap<usize, &'a ParentKey>,
) -> Option<()> {
    occurs_check(position, type_, unifier, &mut BTreeSet::new())?;
    unifier.insert(position, type_);
    ().wrap_some()
}

/// A binding that reaches its own position requires an infinite type.
/// Repeated positions share one subtree for the duration of this check.
fn occurs_check(
    position: usize,
    type_: &ParentKey,
    unifier: &BTreeMap<usize, &ParentKey>,
    visited: &mut BTreeSet<usize>,
) -> Option<()> {
    match type_ {
        ParentKey::Position(other) => {
            if position == other.dereference() {
                return None;
            }
            if let Some(binding) = unifier.get(other)
                && visited.insert(other.dereference())
            {
                return occurs_check(position, binding, unifier, visited);
            }
            ().wrap_some()
        }
        ParentKey::Entity(entity) => entity
            .arguments
            .iter()
            .try_for_each(|argument| occurs_check(position, argument, unifier, visited)),
    }
}

fn applied(
    type_: &ParentKey,
    unifier: &BTreeMap<usize, &ParentKey>,
    names: &mut BTreeMap<usize, TypeParameterName>,
) -> IsoType {
    match bound(type_, unifier) {
        ParentKey::Position(position) => {
            let next = names.len();
            let name = names
                .entry(position.dereference())
                .or_insert_with(|| format!("T{next}").intern().to());
            IsoType::parameter(name.dereference())
        }
        ParentKey::Entity(entity) => IsoType(TypeKind::Entity(EntityType {
            name: entity.name,
            arguments: entity
                .arguments
                .iter()
                .map(|argument| applied(argument, unifier, names))
                .collect(),
        })),
    }
}

/// The parent with type parameters numbered in order of first occurrence.
pub fn parent_key(parent: &IsoType) -> ParentKey {
    key_of(parent, &mut BTreeMap::new(), 0)
}

fn key_of(
    type_: &IsoType,
    positions: &mut BTreeMap<TypeParameterName, usize>,
    offset: usize,
) -> ParentKey {
    match type_.kind() {
        TypeKind::Entity(entity) => ParentKey::Entity(ParentKeyEntity {
            name: entity.name,
            arguments: entity
                .arguments
                .iter()
                .map(|argument| key_of(argument, positions, offset))
                .collect(),
        }),
        TypeKind::Parameter(name) => {
            let next = offset + positions.len();
            ParentKey::Position(
                positions
                    .entry(name.dereference())
                    .or_insert(next)
                    .dereference(),
            )
        }
    }
}

/// Parents that differ only in their type parameter names have the same key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParentKey {
    Entity(ParentKeyEntity),
    Position(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParentKeyEntity {
    pub name: EntityName,
    pub arguments: Vec<ParentKey>,
}

/// The types on which the field can be selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKeyKind<'a> {
    EveryType,
    /// Every application of this entity, including a bare name like User.
    General(EntityName),
    /// Only applications with these types or repeated positions.
    Specific(&'a ParentKeyEntity),
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_> {
        match self {
            ParentKey::Position(_) => ParentKeyKind::EveryType,
            ParentKey::Entity(entity) => {
                let mut seen = BTreeSet::new();
                if entity.arguments.iter().all(|argument| {
                    matches!(argument, ParentKey::Position(position) if seen.insert(position))
                }) {
                    ParentKeyKind::General(entity.name)
                } else {
                    ParentKeyKind::Specific(entity)
                }
            }
        }
    }
}
```
