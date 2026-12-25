use common_lang_types::{EntityName, ValueKeyName, VariantName};
use iso_types::{IsoType, Shape, built_in};
use isograph_parser::{EntityBody, EntityDeclaration, TypeAnnotation};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{
    resolve_payload, resolve_type_with, resolve_wrapper, resolved_type_parameters,
};
use crate::schema::{first_entity_literal, record_keys, variants};
use crate::{ClientId, CompilationProfile, IsographDb};

/// The type in the parentheses of `struct Cursor(String)`. `Err` when the
/// definition has no such type, or when the type has an error.
#[memo]
pub(crate) fn wrapper_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Result<IsoType, ()> {
    let declaration = first_declaration(db, client, entity)?;
    let Some(Ok(WithSpan {
        item: EntityBody::Wrapper(wrapped),
        ..
    })) = declaration.body.as_ref()
    else {
        return ().wrap_err();
    };
    resolve_wrapper(wrapped, &|annotation| {
        resolve_member(db, client, declaration, annotation).ok()
    })
    .ok_or(())
}

/// The payload of a variant, which is `Unit` if it declares none. `Err` when
/// the definition has no such variant, or when the type has an error.
#[memo]
pub(crate) fn variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> Result<IsoType, ()> {
    if let Some(entry) = built_in(entity) {
        let Shape::Enum(variants) = entry.entity.shape.reference() else {
            return ().wrap_err();
        };
        return variants.get(variant.reference()).cloned().ok_or(());
    }
    let declaration = first_declaration(db, client, entity)?;
    let variant = variants(declaration, variant).next().ok_or(())?;
    resolve_payload(variant, &|annotation| {
        resolve_member(db, client, declaration, annotation).ok()
    })
    .ok_or(())
}

/// `Err` when the definition has no such key, or when the type has an error.
#[memo]
pub(crate) fn record_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Result<IsoType, ()> {
    let declaration = first_declaration(db, client, entity)?;
    let entry = record_keys(declaration, key).next().ok_or(())?;
    resolve_member(db, client, declaration, entry.type_.reference())
}

fn first_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Result<&EntityDeclaration, ()> {
    first_entity_literal(db, client, entity)
        .map(|literal| literal.item)
        .ok_or(())
}

fn resolve_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, ()> {
    let parameters = resolved_type_parameters(declaration).map_err(|_| ())?;
    resolve_type_with(db, client, parameters.as_slice(), annotation, &mut |_| {}).map_err(|_| ())
}
