use common_lang_types::EntityName;
use iso_types::{FieldType, IsoType, OpaqueBuiltIn};
use iso_value_check::ConstructorShape;
use isograph_parser::MissingBody;
use pico_macros::memo;
use prelude::Postfix;

use crate::entity_definition::{declared_variant_payload, entity_body};
use crate::entry_layers::LayerAtSelection;
use crate::selectable_definition::type_parameters_in;
use crate::{ClientId, CompilationProfile, IsographDb};

/// Each list, each `Cell` and each enum with one type argument, from the outside
/// in, up to the first type that is none of them. An enum with a variant such as
/// `Done(Option<T>)` is not a layer, because its payload is not the type
/// argument.
pub(crate) fn type_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &FieldType,
) -> Vec<LayerAtSelection> {
    std::iter::successors(outermost_layer(db, client, type_), |(_, inner)| {
        outermost_layer(db, client, inner)
    })
    .map(|(entity, _)| LayerAtSelection {
        entity,
        entry: None,
        removed_by: None,
    })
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
    is_layer(db, client, entity.name())
        .dereference()
        .to_option()
        .map(|()| (entity.name(), inner))
}

#[memo]
fn is_layer<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    match OpaqueBuiltIn::of_entity(name) {
        Some(OpaqueBuiltIn::Array | OpaqueBuiltIn::Cell) => true,
        _ => match entity_body(db, client, name) {
            Some(Ok(ConstructorShape::Enum(variants))) => variants.parsed().keys().all(|variant| {
                match declared_variant_payload(db, client, name, variant.dereference()) {
                    Ok(IsoType::Entity(payload)) => {
                        let payload = FieldType::Entity(payload.clone().to());
                        type_parameters_in(payload.reference()).is_empty()
                    }
                    Ok(IsoType::Parameter(_)) | Err(()) => true,
                }
            }),
            Some(Err(MissingBody::Enum)) => true,
            _ => false,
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
