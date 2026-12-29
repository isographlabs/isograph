use std::collections::BTreeMap;

use indexmap::IndexSet;
use intern::{Lookup, string_key::Intern};
use iso_types::{EntityHead, IsoType, NamedEntity, Parameter, Payload, Shape, unit_type};
use prelude::Postfix;

use super::{iso_type_alias, typescript_parameters};
use crate::identifier::{Identifier, PropertyName};
use crate::imports::{LocalName, ModuleImports};
use crate::module::{TypeAlias, TypeScriptItem, TypeScriptModule};
use crate::names::GeneratedModule;
use crate::swc;

fn printed(item: TypeScriptItem) -> String {
    let mut module = TypeScriptModule {
        file: GeneratedModule::Types,
        items: item.wrap_vec(),
        imports: crate::imports::ResolvedImports::default(),
    };
    swc::print(&mut module)
        .expect("the fixture is a valid module")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn alias(name: &str, entity: &NamedEntity) -> String {
    let item = iso_type_alias(
        name.intern().to(),
        entity,
        &BTreeMap::new(),
        &mut ModuleImports::default(),
    )
    .expect("the fixture uses valid member and type names");
    printed(item)
}

fn primitive(name: &str) -> IsoType {
    apply(name, Vec::new())
}

fn apply(name: &str, arguments: Vec<IsoType>) -> IsoType {
    let parameters = (0..arguments.len())
        .map(|index| format!("T{index}").intern().to())
        .collect::<IndexSet<_>>();
    let head = EntityHead::new(name.intern().to(), parameters.as_slice());
    IsoType::Entity(
        head.apply::<()>(arguments.into_iter().map(Ok).collect())
            .expect("the fixture supplies the declared arguments")
            .expect("the arguments have no error"),
    )
}

fn plain(shape: Shape) -> NamedEntity {
    NamedEntity {
        type_parameters: Box::default(),
        shape,
    }
}

fn generic(shape: Shape) -> NamedEntity {
    NamedEntity {
        type_parameters: IndexSet::from(["T".intern().to()]).into_boxed_slice(),
        shape,
    }
}

#[test]
fn an_opaque_entity_uses_its_export() {
    assert_eq!(
        alias("Clock", plain(Shape::Opaque).reference()),
        "export type Clock = typeof Clock__entity;"
    );
}

#[test]
fn a_generic_opaque_entity_uses_the_return_type_of_its_export() {
    assert_eq!(
        alias("Handle", generic(Shape::Opaque).reference()),
        "export type Handle<T> = ReturnType<typeof Handle__entity<T>>;"
    );
}

#[test]
fn primitive_wrappers_intersect_the_keyword_with_the_brand() {
    let wrappers = [
        ("Cursor", "String"),
        ("Score", "Number"),
        ("Flag", "Boolean"),
    ];
    assert_eq!(
        wrappers.map(|(name, wrapped)| {
            alias(
                name,
                plain(Shape::Struct(Payload::Wrapper(primitive(wrapped)))).reference(),
            )
        }),
        [
            r#"export type Cursor = string & { readonly [nominal]: readonly ["Cursor"]; };"#,
            r#"export type Score = number & { readonly [nominal]: readonly ["Score"]; };"#,
            r#"export type Flag = boolean & { readonly [nominal]: readonly ["Flag"]; };"#,
        ]
    );
}

#[test]
fn a_wrapper_of_root_has_a_value() {
    assert_eq!(
        alias(
            "Boxed",
            plain(Shape::Struct(Payload::Wrapper(primitive("Root")))).reference()
        ),
        r#"export type Boxed = { readonly value: null; } & { readonly [nominal]: readonly ["Boxed"]; };"#
    );
}

#[test]
fn a_generic_primitive_wrapper_brands_the_unused_parameter() {
    assert_eq!(
        alias(
            "Id",
            generic(Shape::Struct(Payload::Wrapper(primitive("String")))).reference()
        ),
        r#"export type Id<T> = string & { readonly [nominal]: readonly ["Id", (value: T) => T]; };"#
    );
}

#[test]
fn a_wrapper_of_a_type_parameter_has_a_value() {
    let payload = IsoType::Parameter("T".intern().to());
    assert_eq!(
        alias(
            "Box",
            generic(Shape::Struct(Payload::Wrapper(payload))).reference()
        ),
        r#"export type Box<T> = { readonly value: T; } & { readonly [nominal]: readonly ["Box", (value: T) => T]; };"#
    );
}

#[test]
fn a_record_has_its_declared_keys_in_name_order() {
    let keys = BTreeMap::from([
        ("to".intern().to(), primitive("Number")),
        ("from".intern().to(), primitive("Number")),
    ]);
    assert_eq!(
        alias(
            "Range",
            plain(Shape::Struct(Payload::Record(keys))).reference()
        ),
        r#"export type Range = { readonly from: number; readonly to: number; } & { readonly [nominal]: readonly ["Range"]; };"#
    );
}

#[test]
fn an_empty_record_keeps_its_brand() {
    assert_eq!(
        alias(
            "Empty",
            plain(Shape::Struct(Payload::Record(BTreeMap::new()))).reference()
        ),
        r#"export type Empty = { } & { readonly [nominal]: readonly ["Empty"]; };"#
    );
}

#[test]
fn unit_variants_have_a_null_value() {
    let variants = BTreeMap::from([
        ("Full".intern().to(), unit_type()),
        ("Compact".intern().to(), unit_type()),
    ]);
    assert_eq!(
        alias("Size", plain(Shape::Enum(variants)).reference()),
        r#"export type Size = { readonly kind: "Size.Compact"; readonly value: null; } | { readonly kind: "Size.Full"; readonly value: null; };"#
    );
}

#[test]
fn a_variant_refers_to_the_alias_of_its_payload() {
    let range = apply("Range", Vec::new());
    let variants = BTreeMap::from([
        ("All".intern().to(), unit_type()),
        ("Between".intern().to(), range),
    ]);
    assert_eq!(
        alias("Filter", plain(Shape::Enum(variants)).reference()),
        r#"export type Filter = { readonly kind: "Filter.All"; readonly value: null; } | { readonly kind: "Filter.Between"; readonly value: Range; };"#
    );
}

#[test]
fn option_brands_the_union_and_sorts_none_before_some() {
    let variants = BTreeMap::from([
        ("Some".intern().to(), IsoType::Parameter("T".intern().to())),
        ("None".intern().to(), unit_type()),
    ]);
    assert_eq!(
        alias("Option", generic(Shape::Enum(variants)).reference()),
        r#"export type Option<T> = ({ readonly kind: "Option.None"; readonly value: null; } | { readonly kind: "Option.Some"; readonly value: T; }) & { readonly [nominal]: readonly ["Option", (value: T) => T]; };"#
    );
}

#[test]
fn result_keeps_type_parameter_order_and_sorts_variants_by_name() {
    let result = NamedEntity {
        type_parameters: IndexSet::from(["T".intern().to(), "E".intern().to()]).into_boxed_slice(),
        shape: Shape::Enum(BTreeMap::from([
            ("Ok".intern().to(), IsoType::Parameter("T".intern().to())),
            ("Err".intern().to(), IsoType::Parameter("E".intern().to())),
        ])),
    };
    assert_eq!(
        alias("Result", result.reference()),
        r#"export type Result<T, E> = ({ readonly kind: "Result.Err"; readonly value: E; } | { readonly kind: "Result.Ok"; readonly value: T; }) & { readonly [nominal]: readonly ["Result", (value: T) => T, (value: E) => E]; };"#
    );
}

#[test]
fn a_single_variant_needs_no_union() {
    let variants = BTreeMap::from([("Only".intern().to(), unit_type())]);
    assert_eq!(
        alias("Tagged", generic(Shape::Enum(variants)).reference()),
        r#"export type Tagged<T> = { readonly kind: "Tagged.Only"; readonly value: null; } & { readonly [nominal]: readonly ["Tagged", (value: T) => T]; };"#
    );
}

#[test]
fn empty_enums_have_distinct_kinds_and_an_impossible_payload() {
    assert_eq!(
        alias("Never", plain(Shape::Enum(BTreeMap::new())).reference()),
        r#"export type Never = { readonly kind: "Never"; readonly value: never; };"#
    );
    assert_eq!(
        alias("Void", plain(Shape::Enum(BTreeMap::new())).reference()),
        r#"export type Void = { readonly kind: "Void"; readonly value: never; };"#
    );
}

#[test]
fn a_generic_empty_enum_keeps_its_brand() {
    assert_eq!(
        alias("NoValue", generic(Shape::Enum(BTreeMap::new())).reference()),
        r#"export type NoValue<T> = { readonly kind: "NoValue"; readonly value: never; } & { readonly [nominal]: readonly ["NoValue", (value: T) => T]; };"#
    );
}

#[test]
fn parameters_are_ordered_by_name_and_import_aliases_inside_arrays() {
    let result = apply("Result", vec![primitive("Number"), primitive("Never")]);
    let option = apply("Option", result.wrap_vec());
    let items = apply("Array", option.wrap_vec());
    let parameters = [
        Parameter {
            name: "items".intern().to(),
            type_: items,
        },
        Parameter {
            name: "active".intern().to(),
            type_: primitive("Boolean"),
        },
    ];
    assert_eq!(
        parameter_alias(parameters.as_slice()),
        "export type Params = { readonly active: boolean; readonly items: ReadonlyArray<$Option<Result<number, Never>>>; };"
    );
}

#[test]
fn no_parameters_give_an_empty_object() {
    assert_eq!(parameter_alias(&[]), "export type Params = { };");
}

fn parameter_alias(parameters: &[Parameter]) -> String {
    let parameters = parameters.iter().map(|parameter| {
        (
            parameter.name.lookup().parse::<PropertyName>()?,
            None,
            parameter.type_.reference(),
        )
            .wrap_ok()
    });
    let mut imports = ModuleImports::default();
    imports
        .identifier(LocalName::Generated("Option"))
        .expect("Option is a binding in the fixture");
    let aliased = typescript_parameters(
        isograph_compiler::SelectableKey::bare("Root".intern().to(), "field".intern().to()),
        parameters,
        &mut imports,
    )
    .expect("the fixture uses valid names");
    printed(TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: "Params"
            .parse::<Identifier>()
            .expect("Params is an identifier"),
        type_params: Vec::new(),
        aliased,
    }))
}
