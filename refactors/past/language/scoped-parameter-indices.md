# Parameter indices for parent matching

Upstream compares scalar, union and plural types recursively in `../isograph/crates/isograph_schema/src/validate_argument_types.rs:54-114`. Upstream selects a field by entity and name at `../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:144-157`. The i2 mental model allows a field on a parent such as `Result<T, T>` or on a parameter alone. Resolving a selection binds only the parent parameters. To check for duplicate definitions, both parents can bind parameters. For example, `Result<T, String>` and `Result<Number, T>` overlap on `Result<Number, String>`. Each declaration binds its own `T`.

## Public operations

The signatures and types of the new matching module are in [iso-types.md](../../pending/language/iso-types.md#field-declarations). The `fields_named` memo uses `common_record` for an overlap diagnostic in step 38. The field key in step 39 uses `parent_key` and `ParentKey::kind` to select the artifact path. The path encoder reads the entity name and arguments of a specific key. In step 42, `resolve_selection` applies the bindings that `match_parent` produces to the types of the selected field. A repeated parameter requires equal record types. A parameter in the record is rigid.

Each key numbers parameters from zero in first-occurrence order. Only the module can construct the entity part of a key. Each key has the arity of its resolved entity. A parent with no arguments or with distinct position arguments is general for the named entity. Repeated positions and nested entities identify specific parents. A lone position matches every type.

```rust
// from crates/iso_types/src/matching.rs
fn bind(
    parent: &IsoType,
    record: &IsoType,
    bindings: &mut BTreeMap<TypeParameterName, IsoType>,
) -> Option<()>;
fn matching_arguments<'a>(
    left: &'a EntityType,
    right: &'a EntityType,
) -> Option<impl Iterator<Item = (&'a IsoType, &'a IsoType)>>;
fn key_of(parent: &IsoType, positions: &mut IndexSet<TypeParameterName>) -> ParentKey;
```

`match_parent` calls `bind`, which returns `None` for a mismatch. Both binding and unification use `matching_arguments` to pair the children of equal names with equal arities. `parent_key` calls `key_of` recursively with a single ordered set for that parent.

## Overlap

`common_record` returns the most general finite record that both parents match, or `None` when no such record exists. It assigns free parameters the names `T0`, `T1` and so on in order of first occurrence in the result. The overlap of `Result<T, U>` and `Result<V, Option<T>>` is `Result<T0, Option<T1>>`. Renaming either parent's parameters preserves the reported record.

A position in unification is the index of a pair of a parent and a parameter name. The two parents have disjoint positions even for identical names. Assigning positions when visiting the types lets the unifier borrow the original applications, including their validated arities. A binding stores a position or a borrowed application with its parent, so descending into a replacement preserves its scope. No caller supplies an offset or a count.

```rust
// from crates/iso_types/src/matching.rs
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Parent {
    Earlier,
    Later,
}

#[derive(Clone, Copy)]
enum Term<'a> {
    Entity((&'a EntityType, Parent)),
    Position(usize),
}

#[derive(Default)]
struct Unifier<'a> {
    positions: IndexSet<(Parent, TypeParameterName)>,
    bindings: BTreeMap<usize, Term<'a>>,
    compared: BTreeSet<(Application<'a>, Application<'a>)>,
}

impl<'a> Unifier<'a> {
    fn term(&mut self, parent: Parent, ty: &'a IsoType) -> Term<'a>;
    fn bound(&self, term: Term<'a>) -> Term<'a>;
    fn unify(&mut self, left: Term<'a>, right: Term<'a>) -> Option<()>;
    fn fits(&mut self, term: Term<'a>, remaining: &mut usize) -> Option<()>;
    fn occurs_check(
        &mut self,
        position: usize,
        term: Term<'a>,
        visited: &mut BTreeSet<usize>,
    ) -> Option<()>;
    fn applied(
        &mut self,
        term: Term<'a>,
        names: &mut BTreeMap<usize, TypeParameterName>,
    ) -> IsoType;
}
```

`common_record` converts each parent with `term`, calls `unify`, then obtains the witness with `applied`. Both recursive operations use `bound` to follow bindings. Two distinct free positions unify by binding the larger to the smaller. For a free position and an entity, `occurs_check` returns `None` if the entity reaches the position. The visited set belongs to one proposed binding because each binding changes the graph.

The existing `IsoType::substitute_with` builds an application directly.

```rust
// from crates/iso_types/src/iso_type.rs (before)
Self::Entity(entity) => Self::Entity(EntityType {
    name: entity.name,
    arguments: entity
        .arguments
        .iter()
        .map(|argument| argument.substitute_with(lookup))
        .collect(),
}),
```

Both substitution and witness construction map each existing argument once. Only `EntityHead::apply` accepts a fresh argument list.

```rust
// from crates/iso_types/src/iso_type.rs (after)
impl EntityType {
    pub(crate) fn map_arguments<'a>(&'a self, map: impl FnMut(&'a IsoType) -> IsoType) -> Self {
        Self {
            name: self.name,
            arguments: self.arguments.iter().map(map).collect(),
        }
    }
}
```

## Finite overlap diagnostics

Each pair of bindings `Xi = Result<Yi, Yi>` and `Yi = Result<Xi+1, Xi+1>` quadruples the number of occurrences of the next parameter. The unifier records the ordered pair of applications with the smaller application first. Comparing the same pair in either direction reuses the established equality.

Before, a successful comparison always materialized the whole record.

```rust
// from crates/iso_types/src/matching.rs
pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<IsoType>;
```

After unification, `fits` visits at most 1,024 nodes of the expanded record. The overlap diagnostic includes the record when the expansion fits. A larger finite record still causes the same overlap error. A failed unification returns `None`, including when a binding would require an infinite type.

```rust
// from crates/iso_types/src/matching.rs
type Application<'a> = (&'a EntityType, Parent);

pub enum CommonRecord {
    Exact(IsoType),
    Large,
}

pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<CommonRecord>;
```
