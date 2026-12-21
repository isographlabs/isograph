# Parameter indices for overlap unification

## Status and changed properties

This document proposes a replacement for apostrophe-based parameter identity. Implementation is not approved. It changes the private unifier from named parameters to integer parameters in disjoint ranges. It also proposes diagnostic witness names `T0`, `T1`, and so forth instead of preserving source names and generating apostrophes. That observable naming change requires owner agreement before implementation.

The public `IsoType` representation, public function names and signatures, entity identity, argument order, one-way matching, parent keys, and the set of overlapping declarations remain unchanged. Returned witnesses remain most-general records up to parameter renaming. The code adds no host-language dependency.

## Why the indices need scope

Each parent receives its own name-to-index map. Both maps allocate from one monotonically increasing counter, so their ranges do not overlap. Repeated names within one parent receive the same index. Identical names in different parents receive different indices. An index therefore identifies a scoped variable without rewriting its name.

For `Result<T, String>` and `Result<Number, T>`, the two parameters receive different indices and the witness is `Result<Number, String>`. A parameter-to-parameter binding retains the smaller index, so earlier parameters take precedence without inferring origin from a string suffix. An occurs check rejects infinite types. Binding edges remain acyclic; following bindings terminates.

The additional private `Term` representation exists because the public `IsoType` stores names. It contains only the entity/parameter distinction already present in `IsoType`; it introduces no new type-system distinction. Conversion traverses both inputs once. This draft owns bound terms and clones them during unification to keep mutation and borrowing explicit. Removing those clones would be a separate ownership optimization, justified by measurement rather than a second identity scheme.

## Naming decision required

The proposed code renders each remaining index as `T{index}`. The diagnostic may therefore show different parameter names from the source. An alternative retains each index’s original source name as presentation metadata, then assigns a unique synthetic name only for collisions. That alternative preserves more diagnostic text but requires an explicit collision policy. Neither policy changes matching. The owner should choose before implementation; the code below specifies the simpler synthetic-name proposal completely.

## Complete production before and proposed after

The production portion of `crates/iso_types/src/matching.rs` follows. Unit-test source is excluded. The before block is the exact production portion at `617e24414`. The after block retains every unchanged public operation and helper, and includes every new definition and call site. Existing tests continue to call public operations; witness-name assertions must follow the approved diagnostic policy.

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
// from crates/iso_types/src/matching.rs (proposed after)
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

#[derive(Clone)]
enum Term {
    Parameter(usize),
    Entity(EntityName, Vec<Term>),
}

fn indexed(type_: &IsoType, parameters: &mut BTreeMap<TypeParameterName, usize>, next: &mut usize) -> Term {
    match type_.kind() {
        TypeKind::Parameter(name) => {
            let index = *parameters.entry(*name).or_insert_with(|| {
                let index = *next;
                *next += 1;
                index
            });
            Term::Parameter(index)
        }
        TypeKind::Entity(entity) => Term::Entity(entity.name, entity.arguments.iter()
            .map(|argument| indexed(argument, parameters, next)).collect()),
    }
}

pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType> {
    let mut next = 0;
    let earlier = indexed(earlier, &mut BTreeMap::new(), &mut next);
    let later = indexed(later, &mut BTreeMap::new(), &mut next);
    let mut unifier = BTreeMap::new();
    unify(&earlier, &later, &mut unifier)?;
    applied(&earlier, &unifier).wrap_some()
}

fn bound<'a>(mut type_: &'a Term, unifier: &'a BTreeMap<usize, Term>) -> &'a Term {
    while let Term::Parameter(index) = type_ {
        let Some(binding) = unifier.get(index) else { break; };
        type_ = binding;
    }
    type_
}

fn occurs_check(index: usize, type_: &Term, unifier: &BTreeMap<usize, Term>) -> Option<()> {
    match bound(type_, unifier) {
        Term::Parameter(other) => (index != *other).then_some(()),
        Term::Entity(_, arguments) => arguments.iter()
            .try_for_each(|argument| occurs_check(index, argument, unifier)),
    }
}

fn bind_type_parameter(index: usize, type_: &Term, unifier: &mut BTreeMap<usize, Term>) -> Option<()> {
    occurs_check(index, type_, unifier)?;
    unifier.insert(index, type_.clone());
    ().wrap_some()
}

fn unify(earlier: &Term, later: &Term, unifier: &mut BTreeMap<usize, Term>) -> Option<()> {
    let earlier = bound(earlier, unifier).clone();
    let later = bound(later, unifier).clone();
    match (&earlier, &later) {
        (Term::Parameter(left), Term::Parameter(right)) if left == right => ().wrap_some(),
        (Term::Parameter(left), Term::Parameter(right)) => {
            let (index, value) = if left > right { (*left, &later) } else { (*right, &earlier) };
            bind_type_parameter(index, value, unifier)
        }
        (_, Term::Parameter(index)) => bind_type_parameter(*index, &earlier, unifier),
        (Term::Parameter(index), _) => bind_type_parameter(*index, &later, unifier),
        (Term::Entity(left, left_arguments), Term::Entity(right, right_arguments)) => {
            if left != right || left_arguments.len() != right_arguments.len() { return None; }
            left_arguments.iter().zip(right_arguments)
                .try_for_each(|(left, right)| unify(left, right, unifier))
        }
    }
}

fn applied(type_: &Term, unifier: &BTreeMap<usize, Term>) -> IsoType {
    match bound(type_, unifier) {
        Term::Parameter(index) => IsoType::parameter(format!("T{index}").intern().to()),
        Term::Entity(name, arguments) => IsoType(TypeKind::Entity(EntityType {
            name: *name,
            arguments: arguments.iter().map(|argument| applied(argument, unifier)).collect(),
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

## Test requirements and integration

- Existing matching and parent-key tests retain their behavior and inputs. The public `match_parent` implementation remains unchanged.
- Same-spelled parameters in separate declarations bind independently. Repeated parameters within one declaration remain equal.
- Generic/specific parents, complementary constraints, nested applications, equal parents, incompatible entity names, and arity mismatches produce the same overlap outcomes as before.
- The existing infinite-type example remains nonoverlapping. Binding chains and repeated equations terminate and preserve constraints.
- Alpha-renaming either input preserves overlap and produces alpha-equivalent witnesses. Tests assert the witness satisfies both original patterns without assuming unrelated names or declaration order.
- A collision case leaves two distinct free parameters, with distinct rendered names under the approved policy. A separate test asserts diagnostic naming only if that naming is the behavior under test.
- Pure helpers receive direct small tests for disjoint allocation, bound-variable traversal, occurs checks, and witness reconstruction. No test is added while the design remains under discussion.

The compiler’s planned `fields_named` memo calls `common_record` when a reader requests field declarations or overlap diagnostics. This replacement changes no demand-driven validation boundary. Source lookup and diagnostic location ownership remain in the compiler; matching remains a pure core operation. The existing pending iso-types design documents must adopt the approved naming policy before source implementation starts.

After approval, the implementer updates the corresponding #1238 commit, runs the existing core unit tests and the new behavior cases, formatting, and Clippy, and obtains an independent exact-head review before publication. Dependent PRs are restacked without unrelated changes. No proposed Rust has been compiled or executed during drafting.
