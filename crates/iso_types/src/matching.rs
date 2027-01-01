use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexSet;
use intern::intern_struct;
use prelude::Postfix;

use crate::{EntityName, EntityType, FieldType, IsoType, TypeParameterName};

/// Parameters in the record are rigid, even when a parent parameter has
/// the same name. No field is on a `_`, also not a field on every type.
pub fn match_parent(
    parent: &IsoType,
    record: &FieldType,
) -> Option<BTreeMap<TypeParameterName, FieldType>> {
    if let FieldType::Opaque(_) = record {
        return None;
    }
    let mut bindings = BTreeMap::new();
    bind(parent, record, &mut bindings)?;
    bindings.wrap_some()
}

fn bind(
    parent: &IsoType,
    record: &FieldType,
    bindings: &mut BTreeMap<TypeParameterName, FieldType>,
) -> Option<()> {
    match (parent, record) {
        (IsoType::Parameter(name), _) => match bindings.entry(name.dereference()) {
            Entry::Vacant(entry) => {
                entry.insert(record.clone());
                ().wrap_some()
            }
            Entry::Occupied(entry) => (entry.get() == record).to_option(),
        },
        (IsoType::Entity(_), FieldType::Parameter(_) | FieldType::Opaque(_)) => None,
        (IsoType::Entity(left), FieldType::Entity(right)) => matching_arguments(left, right)?
            .try_for_each(|(pattern, value)| bind(pattern, value, bindings)),
    }
}

fn matching_arguments<'a, TLeft, TRight>(
    left: &'a EntityType<TLeft>,
    right: &'a EntityType<TRight>,
) -> Option<impl Iterator<Item = (&'a TLeft, &'a TRight)>> {
    if left.name() != right.name() || left.arguments().len() != right.arguments().len() {
        return None;
    }
    left.arguments().iter().zip(right.arguments()).wrap_some()
}

pub fn common_record(earlier: &IsoType, later: &IsoType) -> Option<()> {
    let mut unifier = Unifier::default();
    unifier.unify(
        Term::new(Parent::Earlier, earlier),
        Term::new(Parent::Later, later),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Parent {
    Earlier,
    Later,
}

#[derive(Clone, Copy)]
enum Term<'a> {
    Entity(Application<'a>),
    Parameter(WrittenParameter),
}

impl<'a> Term<'a> {
    fn new(parent: Parent, ty: &'a IsoType) -> Self {
        match ty {
            IsoType::Entity(entity) => Self::Entity((entity, parent)),
            IsoType::Parameter(name) => Self::Parameter((parent, name.dereference())),
        }
    }
}

type WrittenParameter = (Parent, TypeParameterName);

type Application<'a> = (&'a EntityType, Parent);

#[derive(Default)]
struct Unifier<'a> {
    bindings: BTreeMap<WrittenParameter, Term<'a>>,
    compared: BTreeSet<(Application<'a>, Application<'a>)>,
}

impl<'a> Unifier<'a> {
    fn bound(&self, mut term: Term<'a>) -> Term<'a> {
        while let Term::Parameter(parameter) = term
            && let Some(replacement) = self.bindings.get(parameter.reference())
        {
            term = replacement.dereference();
        }
        term
    }

    fn unify(&mut self, left: Term<'a>, right: Term<'a>) -> Option<()> {
        match (self.bound(left), self.bound(right)) {
            (Term::Parameter(a), Term::Parameter(b)) => {
                if a != b {
                    self.bindings.insert(a, Term::Parameter(b));
                }
                ().wrap_some()
            }
            (Term::Parameter(parameter), entity @ Term::Entity(_))
            | (entity @ Term::Entity(_), Term::Parameter(parameter)) => {
                self.occurs_check(parameter, entity, &mut BTreeSet::new())?;
                self.bindings.insert(parameter, entity);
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
                    let left = Term::new(first, x);
                    let right = Term::new(second, y);
                    self.unify(left, right)
                })
            }
        }
    }

    fn occurs_check(
        &self,
        parameter: WrittenParameter,
        term: Term<'a>,
        visited: &mut BTreeSet<WrittenParameter>,
    ) -> Option<()> {
        match term {
            Term::Parameter(other) if other == parameter => None,
            Term::Parameter(other) => {
                // A shared binding can occur exponentially often in its
                // expansion. Its descendants stay fixed during this check.
                if visited.insert(other)
                    && let Some(value) = self.bindings.get(other.reference()).copied()
                {
                    return self.occurs_check(parameter, value, visited);
                }
                ().wrap_some()
            }
            Term::Entity((entity, parent)) => entity.arguments().iter().try_for_each(|argument| {
                let child = Term::new(parent, argument);
                self.occurs_check(parameter, child, visited)
            }),
        }
    }
}

intern_struct! {
    pub struct ParentKeyId = Intern<ParentKey> {}
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParentKey {
    Entity(ParentKeyEntity),
    Position(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    record_key(parent.clone().to::<FieldType>().reference())
}

/// The key of the most specific parent that matches `record`. That parent has a
/// type parameter at each `_`, because no parent contains a `_`.
pub fn record_key(record: &FieldType) -> ParentKey {
    key_of(record, &mut IndexSet::new())
}

fn key_of<'a>(type_: &'a FieldType, positions: &mut IndexSet<&'a FieldType>) -> ParentKey {
    match type_ {
        FieldType::Parameter(_) | FieldType::Opaque(_) => {
            ParentKey::Position(positions.insert_full(type_).0)
        }
        FieldType::Entity(entity) => ParentKey::Entity(ParentKeyEntity {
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

    use indexmap::set::Slice;
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{ParentKeyKind, common_record, parent_key};
    use crate::test_types::{
        array, entity, entity_name, number, parameter, string, type_parameter,
    };
    use crate::{EntityType, FieldType, IsoType, TypeParameterName, field_key};

    fn match_parent(
        parent: &IsoType,
        record: &IsoType,
    ) -> Option<BTreeMap<TypeParameterName, FieldType>> {
        super::match_parent(parent, record.clone().to::<FieldType>().reference())
    }

    #[test]
    fn a_field_is_on_no_opaque_type_and_a_type_parameter_inside_its_parent_binds_to_one() {
        let field = field_key("x".intern().to(), string().reference());
        let opaque = FieldType::Opaque(()).of_field(field, Slice::new());
        assert_eq!(
            super::match_parent(parameter("T").reference(), opaque.reference()),
            None
        );
        let edge = FieldType::Entity(EntityType::new(
            entity_name("Edge"),
            opaque.clone().wrap_vec(),
        ));
        assert_eq!(
            super::match_parent(
                entity("Edge", parameter("T").wrap_vec()).reference(),
                edge.reference()
            ),
            BTreeMap::from([(type_parameter("T"), opaque)]).wrap_some()
        );
    }

    fn cursor() -> IsoType {
        entity("Cursor", Vec::new())
    }

    fn option(item: IsoType) -> IsoType {
        entity("Option", item.wrap_vec())
    }

    fn either(ok: IsoType, err: IsoType) -> IsoType {
        entity("Either", vec![ok, err])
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
            BTreeMap::from([(type_parameter("T"), number().to())]).wrap_some()
        );
    }

    #[test]
    fn a_parent_type_parameter_alone_binds_to_the_whole_record() {
        assert_eq!(
            match_parent(parameter("T").reference(), array(string()).reference()),
            BTreeMap::from([(type_parameter("T"), array(string()).to())]).wrap_some()
        );
    }

    #[test]
    fn a_repeated_parent_type_parameter_matches_equal_types() {
        assert_eq!(
            match_parent(
                either(parameter("T"), parameter("T")).reference(),
                either(number(), number()).reference()
            ),
            BTreeMap::from([(type_parameter("T"), number().to())]).wrap_some()
        );
    }

    #[test]
    fn a_repeated_parent_type_parameter_does_not_match_different_types() {
        assert_eq!(
            match_parent(
                either(parameter("T"), parameter("T")).reference(),
                either(string(), entity("Foo", Vec::new())).reference()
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
            BTreeMap::from([(type_parameter("T"), parameter("T").to())]).wrap_some()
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
    fn a_generic_and_a_specific_parent_overlap() {
        let generic = option(parameter("T"));
        let specific = option(cursor());
        assert_eq!(
            common_record(generic.reference(), specific.reference()),
            ().wrap_some()
        );
        assert_eq!(
            common_record(specific.reference(), generic.reference()),
            ().wrap_some()
        );
    }

    #[test]
    fn a_repeated_type_parameter_does_not_unify_with_different_types() {
        assert_eq!(
            common_record(
                either(parameter("T"), parameter("T")).reference(),
                either(string(), entity("Foo", Vec::new())).reference()
            ),
            None
        );
    }

    #[test]
    fn each_parent_fixes_the_type_argument_that_the_other_leaves_open() {
        assert_eq!(
            common_record(
                either(parameter("T"), string()).reference(),
                either(number(), parameter("U")).reference()
            ),
            ().wrap_some()
        );
    }

    #[test]
    fn parents_that_only_an_infinite_type_matches_do_not_overlap() {
        assert_eq!(
            common_record(
                either(parameter("T"), option(parameter("T"))).reference(),
                either(option(parameter("U")), parameter("U")).reference()
            ),
            None
        );
    }

    #[test]
    fn a_type_parameter_alone_overlaps_any_parent() {
        assert_eq!(
            common_record(
                parameter("T").reference(),
                entity("User", Vec::new()).reference()
            ),
            ().wrap_some()
        );
    }

    #[test]
    fn matching_an_array_with_a_parameter_of_the_same_name_is_finite_across_parents() {
        assert_eq!(
            common_record(
                option(array(parameter("T"))).reference(),
                option(parameter("T")).reference()
            ),
            ().wrap_some()
        );
    }

    #[test]
    fn renaming_parameters_preserves_the_parent_key() {
        assert_eq!(
            parent_key(either(parameter("B"), parameter("A")).reference()),
            parent_key(either(parameter("A"), parameter("B")).reference())
        );
    }

    #[test]
    fn reusing_a_parameter_inside_an_argument_changes_the_parent_key() {
        assert_ne!(
            parent_key(either(parameter("T"), array(parameter("T"))).reference()),
            parent_key(either(parameter("T"), array(parameter("U"))).reference())
        );
    }

    #[test]
    fn a_name_applied_to_distinct_positions_is_general() {
        assert_eq!(
            parent_key(either(parameter("B"), parameter("A")).reference()).kind(),
            ParentKeyKind::General(entity_name("Either"))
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
            parent_key(either(parameter("T"), parameter("T")).reference()).kind(),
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
