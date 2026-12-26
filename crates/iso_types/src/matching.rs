use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexSet;
use intern::intern_struct;
use prelude::Postfix;

use crate::{EntityName, EntityType, IsoType, TypeParameterName};

/// Parameters in the record are rigid, even when a parent parameter has
/// the same name.
pub fn match_parent(
    parent: &IsoType,
    record: &IsoType,
) -> Option<BTreeMap<TypeParameterName, IsoType>> {
    let mut bindings = BTreeMap::new();
    bind(parent, record, &mut bindings)?;
    bindings.wrap_some()
}

fn bind(
    parent: &IsoType,
    record: &IsoType,
    bindings: &mut BTreeMap<TypeParameterName, IsoType>,
) -> Option<()> {
    match (parent, record) {
        (IsoType::Parameter(name), _) => match bindings.entry(name.dereference()) {
            Entry::Vacant(entry) => {
                entry.insert(record.clone());
                ().wrap_some()
            }
            Entry::Occupied(entry) => (entry.get() == record).to_option(),
        },
        (IsoType::Entity(_), IsoType::Parameter(_)) => None,
        (IsoType::Entity(left), IsoType::Entity(right)) => matching_arguments(left, right)?
            .try_for_each(|(pattern, value)| bind(pattern, value, bindings)),
    }
}

fn matching_arguments<'a>(
    left: &'a EntityType,
    right: &'a EntityType,
) -> Option<impl Iterator<Item = (&'a IsoType, &'a IsoType)>> {
    if left.name() != right.name() || left.arguments().len() != right.arguments().len() {
        return None;
    }
    left.arguments().iter().zip(right.arguments()).wrap_some()
}

/// The most general finite record that matches both parents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommonRecord {
    Exact(ExactRecord),
    Large,
    /// Two of its type parameters have the same name, one in each parent.
    SharedName,
}

/// A type parameter that both parents name has its name in the later parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactRecord {
    pub type_: IsoType,
    /// The type parameters of `type_` that only the earlier parent names.
    pub earlier_names: Vec<TypeParameterName>,
}

pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<CommonRecord> {
    let mut unifier = Unifier::default();
    let left = unifier.term(Parent::Earlier, earlier);
    let right = unifier.term(Parent::Later, later);
    unifier.unify(left, right)?;
    // Repeated parameters can make a finite witness exponentially larger
    // than its two parents. The bound applies only to the diagnostic.
    let mut remaining = 1024;
    let mut free = BTreeSet::new();
    if unifier.fits(left, &mut remaining, &mut free).is_none() {
        return CommonRecord::Large.wrap_some();
    }
    let names = free
        .iter()
        .map(|parameter| parameter.1)
        .collect::<BTreeSet<_>>();
    if names.len() == free.len() {
        CommonRecord::Exact(ExactRecord {
            type_: unifier.applied(left),
            earlier_names: free
                .iter()
                .filter(|(parent, _)| *parent == Parent::Earlier)
                .map(|parameter| parameter.1)
                .collect(),
        })
    } else {
        CommonRecord::SharedName
    }
    .wrap_some()
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Parent {
    Earlier,
    Later,
}

#[derive(Clone, Copy)]
enum Term<'a> {
    Entity(Application<'a>),
    Position(usize),
}

type WrittenParameter = (Parent, TypeParameterName);

type Application<'a> = (&'a EntityType, Parent);

#[derive(Default)]
struct Unifier<'a> {
    positions: IndexSet<WrittenParameter>,
    bindings: BTreeMap<usize, Term<'a>>,
    compared: BTreeSet<(Application<'a>, Application<'a>)>,
}

impl<'a> Unifier<'a> {
    fn term(&mut self, parent: Parent, ty: &'a IsoType) -> Term<'a> {
        match ty {
            IsoType::Entity(entity) => Term::Entity((entity, parent)),
            IsoType::Parameter(name) => {
                Term::Position(self.positions.insert_full((parent, name.dereference())).0)
            }
        }
    }

    fn bound(&self, mut term: Term<'a>) -> Term<'a> {
        while let Term::Position(position) = term
            && let Some(replacement) = self.bindings.get(position.reference())
        {
            term = replacement.dereference();
        }
        term
    }

    fn unify(&mut self, left: Term<'a>, right: Term<'a>) -> Option<()> {
        match (self.bound(left), self.bound(right)) {
            (Term::Position(a), Term::Position(b)) => {
                if a != b {
                    let (kept, replaced) = if self.positions[a].0 == Parent::Later {
                        (a, b)
                    } else {
                        (b, a)
                    };
                    self.bindings.insert(replaced, Term::Position(kept));
                }
                ().wrap_some()
            }
            (Term::Position(position), entity @ Term::Entity(_))
            | (entity @ Term::Entity(_), Term::Position(position)) => {
                self.occurs_check(position, entity, &mut BTreeSet::new())?;
                self.bindings.insert(position, entity);
                ().wrap_some()
            }
            (Term::Entity(left), Term::Entity(right)) => {
                // A later binding preserves an equality established earlier.
                let pair = if left <= right {
                    (left, right)
                } else {
                    (right, left)
                };
                if !self.compared.insert(pair) {
                    return ().wrap_some();
                }
                let ((a, first), (b, second)) = (left, right);
                matching_arguments(a, b)?.try_for_each(|(x, y)| {
                    let left = self.term(first, x);
                    let right = self.term(second, y);
                    self.unify(left, right)
                })
            }
        }
    }

    fn occurs_check(
        &mut self,
        position: usize,
        term: Term<'a>,
        visited: &mut BTreeSet<usize>,
    ) -> Option<()> {
        match term {
            Term::Position(other) if other == position => None,
            Term::Position(other) => {
                // A shared binding can occur exponentially often in its
                // expansion. Its descendants stay fixed during this check.
                if visited.insert(other)
                    && let Some(value) = self.bindings.get(other.reference()).copied()
                {
                    return self.occurs_check(position, value, visited);
                }
                ().wrap_some()
            }
            Term::Entity((entity, parent)) => entity.arguments().iter().try_for_each(|argument| {
                let child = self.term(parent, argument);
                self.occurs_check(position, child, visited)
            }),
        }
    }

    /// Adds each type parameter that is left in `term` to `free`.
    fn fits(
        &mut self,
        term: Term<'a>,
        remaining: &mut usize,
        free: &mut BTreeSet<WrittenParameter>,
    ) -> Option<()> {
        *remaining = remaining.checked_sub(1)?;
        match self.bound(term) {
            Term::Position(position) => {
                free.insert(self.positions[position]);
                ().wrap_some()
            }
            Term::Entity((entity, parent)) => entity.arguments().iter().try_for_each(|argument| {
                let child = self.term(parent, argument);
                self.fits(child, remaining, free)
            }),
        }
    }

    fn applied(&mut self, term: Term<'a>) -> IsoType {
        match self.bound(term) {
            Term::Position(position) => IsoType::Parameter(self.positions[position].1),
            Term::Entity((entity, parent)) => IsoType::Entity(entity.map_arguments(|argument| {
                let child = self.term(parent, argument);
                self.applied(child)
            })),
        }
    }
}

intern_struct! {
    pub struct ParentKeyId = Intern<ParentKey> {}
}

/// A field parent modulo renaming of its parameters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum ParentKey {
    Entity(ParentKeyEntity),
    Position(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct ParentKeyEntity {
    name: EntityName,
    arguments: Vec<ParentKey>,
}

impl ParentKeyEntity {
    pub fn name(&self) -> EntityName {
        self.name
    }

    pub fn arguments(&self) -> &[ParentKey] {
        self.arguments.as_slice()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentKeyKind<'a> {
    EveryType,
    General(EntityName),
    Specific(&'a ParentKeyEntity),
}

impl ParentKey {
    pub fn bare(name: EntityName) -> Self {
        Self::Entity(ParentKeyEntity {
            name,
            arguments: Vec::new(),
        })
    }

    pub fn kind(&self) -> ParentKeyKind<'_> {
        let Self::Entity(entity) = self else {
            return ParentKeyKind::EveryType;
        };
        let mut positions = BTreeSet::new();
        if entity.arguments.iter().all(
            |argument| matches!(argument, Self::Position(position) if positions.insert(position)),
        ) {
            ParentKeyKind::General(entity.name)
        } else {
            ParentKeyKind::Specific(entity)
        }
    }
}

pub fn parent_key(parent: &IsoType) -> ParentKey {
    key_of(parent, &mut IndexSet::new())
}

fn key_of(parent: &IsoType, positions: &mut IndexSet<TypeParameterName>) -> ParentKey {
    match parent {
        IsoType::Parameter(name) => {
            ParentKey::Position(positions.insert_full(name.dereference()).0)
        }
        IsoType::Entity(entity) => ParentKey::Entity(ParentKeyEntity {
            name: entity.name(),
            arguments: entity
                .arguments()
                .iter()
                .map(|ty| key_of(ty, positions))
                .collect(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use prelude::Postfix;

    use super::{
        CommonRecord, ExactRecord, ParentKeyKind, common_record, match_parent, parent_key,
    };
    use crate::IsoType;
    use crate::test_types::{
        array, entity, entity_name, number, parameter, string, type_parameter,
    };

    fn cursor() -> IsoType {
        entity("Cursor", Vec::new())
    }

    fn option(item: IsoType) -> IsoType {
        entity("Option", item.wrap_vec())
    }

    fn result(ok: IsoType, err: IsoType) -> IsoType {
        entity("Result", vec![ok, err])
    }

    fn exact(type_: IsoType, earlier_names: &[&str]) -> Option<CommonRecord> {
        CommonRecord::Exact(ExactRecord {
            type_,
            earlier_names: earlier_names.iter().copied().map(type_parameter).collect(),
        })
        .wrap_some()
    }

    #[test]
    fn a_parent_without_type_parameters_matches_an_equal_record() {
        assert_eq!(
            match_parent(cursor().reference(), cursor().reference()),
            BTreeMap::new().wrap_some()
        );
    }

    #[test]
    fn a_parent_type_parameter_binds_to_the_part_of_the_record_at_its_position() {
        assert_eq!(
            match_parent(
                option(parameter("T")).reference(),
                option(number()).reference()
            ),
            BTreeMap::from([(type_parameter("T"), number())]).wrap_some()
        );
    }

    #[test]
    fn a_parent_type_parameter_alone_binds_to_the_whole_record() {
        assert_eq!(
            match_parent(parameter("T").reference(), array(string()).reference()),
            BTreeMap::from([(type_parameter("T"), array(string()))]).wrap_some()
        );
    }

    #[test]
    fn a_repeated_parent_type_parameter_matches_equal_types() {
        assert_eq!(
            match_parent(
                result(parameter("T"), parameter("T")).reference(),
                result(number(), number()).reference()
            ),
            BTreeMap::from([(type_parameter("T"), number())]).wrap_some()
        );
    }

    #[test]
    fn a_repeated_parent_type_parameter_does_not_match_different_types() {
        assert_eq!(
            match_parent(
                result(parameter("T"), parameter("T")).reference(),
                result(string(), entity("Foo", Vec::new())).reference()
            ),
            None
        );
    }

    #[test]
    fn a_parent_that_names_a_type_does_not_match_a_type_parameter_of_the_record() {
        assert_eq!(
            match_parent(number().reference(), parameter("T").reference()),
            None
        );
    }

    #[test]
    fn a_parent_parameter_binds_even_to_a_record_parameter_of_the_same_name() {
        assert_eq!(
            match_parent(parameter("T").reference(), parameter("T").reference()),
            BTreeMap::from([(type_parameter("T"), parameter("T"))]).wrap_some()
        );
    }

    #[test]
    fn a_parent_does_not_match_a_record_of_another_entity() {
        assert_eq!(
            match_parent(number().reference(), string().reference()),
            None
        );
    }

    #[test]
    fn parents_with_different_type_arguments_do_not_overlap() {
        assert_eq!(
            common_record(
                option(cursor()).reference(),
                option(entity("Range", Vec::new())).reference()
            ),
            None
        );
    }

    #[test]
    fn a_generic_and_a_specific_parent_overlap_on_the_specific_parent() {
        let generic = option(parameter("T"));
        let specific = option(cursor());
        assert_eq!(
            common_record(generic.reference(), specific.reference()),
            exact(option(cursor()), &[])
        );
        assert_eq!(
            common_record(specific.reference(), generic.reference()),
            exact(option(cursor()), &[])
        );
    }

    #[test]
    fn a_repeated_type_parameter_does_not_unify_with_different_types() {
        assert_eq!(
            common_record(
                result(parameter("T"), parameter("T")).reference(),
                result(string(), entity("Foo", Vec::new())).reference()
            ),
            None
        );
    }

    #[test]
    fn each_parent_fixes_the_type_argument_that_the_other_leaves_open() {
        assert_eq!(
            common_record(
                result(parameter("T"), string()).reference(),
                result(number(), parameter("U")).reference()
            ),
            exact(result(number(), string()), &[])
        );
    }

    #[test]
    fn parents_that_only_an_infinite_type_matches_do_not_overlap() {
        assert_eq!(
            common_record(
                result(parameter("T"), option(parameter("T"))).reference(),
                result(option(parameter("U")), parameter("U")).reference()
            ),
            None
        );
    }

    #[test]
    fn a_type_parameter_alone_overlaps_any_parent_on_that_parent() {
        assert_eq!(
            common_record(
                parameter("T").reference(),
                entity("User", Vec::new()).reference()
            ),
            exact(entity("User", Vec::new()), &[])
        );
    }

    #[test]
    fn a_parameter_of_both_parents_has_the_name_of_the_later_one() {
        assert_eq!(
            common_record(
                result(parameter("T"), parameter("T")).reference(),
                result(parameter("U"), parameter("U")).reference()
            ),
            exact(result(parameter("U"), parameter("U")), &[])
        );
    }

    #[test]
    fn matching_an_array_with_a_parameter_of_the_same_name_is_finite_across_parents() {
        assert_eq!(
            common_record(
                option(array(parameter("T"))).reference(),
                option(parameter("T")).reference()
            ),
            exact(option(array(parameter("T"))), &["T"])
        );
    }

    #[test]
    fn a_common_record_with_two_parameters_of_one_name_is_not_written() {
        let record = common_record(
            result(parameter("U"), option(parameter("T"))).reference(),
            result(option(parameter("T")), parameter("V")).reference(),
        );
        assert_eq!(record, CommonRecord::SharedName.wrap_some());
    }

    #[test]
    fn a_parameter_has_the_name_of_the_later_parent_even_through_another_binding() {
        let triple = |arguments| entity("Triple", arguments);
        assert_eq!(
            common_record(
                triple(vec![parameter("T"), parameter("U"), parameter("U")]).reference(),
                triple(vec![
                    parameter("Y"),
                    option(parameter("X")),
                    option(parameter("Y"))
                ])
                .reference()
            ),
            exact(
                triple(vec![
                    parameter("X"),
                    option(parameter("X")),
                    option(parameter("X"))
                ]),
                &[]
            )
        );
    }

    #[test]
    fn a_large_common_record_still_counts_as_an_overlap() {
        let parent = (0..10).fold(number(), |ty, _| result(ty.clone(), ty));
        assert_eq!(
            common_record(parameter("T").reference(), parent.reference()),
            CommonRecord::Large.wrap_some()
        );
    }

    #[test]
    fn renaming_parameters_preserves_the_parent_key() {
        assert_eq!(
            parent_key(result(parameter("B"), parameter("A")).reference()),
            parent_key(result(parameter("A"), parameter("B")).reference())
        );
    }

    #[test]
    fn reusing_a_parameter_inside_an_argument_changes_the_parent_key() {
        assert_ne!(
            parent_key(result(parameter("T"), array(parameter("T"))).reference()),
            parent_key(result(parameter("T"), array(parameter("U"))).reference())
        );
    }

    #[test]
    fn a_name_applied_to_distinct_positions_is_general() {
        assert_eq!(
            parent_key(result(parameter("B"), parameter("A")).reference()).kind(),
            ParentKeyKind::General(entity_name("Result"))
        );
    }

    #[test]
    fn a_name_without_type_arguments_is_general() {
        assert_eq!(
            parent_key(string().reference()).kind(),
            ParentKeyKind::General(entity_name("String"))
        );
    }

    #[test]
    fn a_concrete_argument_restricts_the_parent() {
        assert!(matches!(
            parent_key(option(cursor()).reference()).kind(),
            ParentKeyKind::Specific(_)
        ));
    }

    #[test]
    fn a_repeated_parameter_restricts_the_parent() {
        assert!(matches!(
            parent_key(result(parameter("T"), parameter("T")).reference()).kind(),
            ParentKeyKind::Specific(_)
        ));
    }

    #[test]
    fn a_type_parameter_alone_is_on_every_type() {
        assert_eq!(
            parent_key(parameter("T").reference()).kind(),
            ParentKeyKind::EveryType
        );
    }
}
