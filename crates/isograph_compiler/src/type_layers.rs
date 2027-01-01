use common_lang_types::EntityName;
use iso_types::{ARRAY, FieldType, OpaqueBuiltIn};
use prelude::Postfix;

use crate::schema::EntityKeyword;
use crate::{ClientId, CompilationProfile, IsographDb, entity_keyword};

/// Each `Cell` and each enum with one type argument, from the outside in, up
/// to the first type that is neither. Lists are passed over.
pub(crate) fn type_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &FieldType,
) -> Vec<EntityName> {
    std::iter::successors(outermost_layer(db, client, type_), |(_, inner)| {
        outermost_layer(db, client, inner)
    })
    .map(|(name, _)| name)
    .filter(|name| *name != *ARRAY)
    .collect()
}

fn outermost_layer<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &'a FieldType,
) -> Option<(EntityName, &'a FieldType)> {
    let FieldType::Entity(entity) = type_ else {
        return None;
    };
    let [inner] = entity.arguments() else {
        return None;
    };
    let name = entity.name();
    match OpaqueBuiltIn::of_entity(name) {
        Some(OpaqueBuiltIn::Array | OpaqueBuiltIn::Cell) => (name, inner).wrap_some(),
        _ => match entity_keyword(db, client, name).as_ref()? {
            EntityKeyword::Enum => (name, inner).wrap_some(),
            EntityKeyword::Entity | EntityKeyword::Struct => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::type_layers;
    use crate::field_type;
    use crate::test_profile::{CLIENT, db_with, key};

    #[test]
    fn a_struct_with_an_enum_as_its_type_argument_has_no_layer() {
        let db = db_with(&[(
            "src/types.ts",
            "iso(`struct Pet { id: String }`) iso(`struct Page<T> { first: T }`) \
             iso(`field Pet.name to Page<Async<String>>`)",
        )]);
        let type_ = field_type(db.reference(), CLIENT, key("Pet", "name"))
            .clone()
            .expect("the field is defined");
        assert!(type_layers(db.reference(), CLIENT, type_.reference()).is_empty());
    }
}
