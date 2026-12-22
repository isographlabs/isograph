use std::collections::BTreeMap;

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

use super::print;
use crate::identifier::{Identifier, PropertyName};
use crate::imports::{LocalName, ResolvedImports};
use crate::module::{
    FunctionType, MemberKey, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType, TypedName,
};

fn id(name: &str) -> Identifier {
    Identifier::try_from(name).expect("the fixture uses legal identifiers")
}

fn named(name: &str) -> TypeScriptType {
    TypeScriptType::reference(id(name))
}

fn apply(name: &str, argument: TypeScriptType) -> TypeScriptType {
    TypeScriptType::generic(id(name), argument.wrap_vec())
}

fn module(
    name: &'static str,
    type_params: Vec<TypeParam>,
    aliased: TypeScriptType,
) -> TypeScriptModule {
    let mut imports = ResolvedImports::default();
    let name = imports
        .names
        .identifier(LocalName::Generated(name))
        .expect("the fixture exports a legal identifier");
    let alias = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name,
        type_params,
        aliased,
    });
    TypeScriptModule {
        path: ArtifactPath::try_from("types.ts".to_owned()).expect("types.ts is a file name"),
        imports,
        items: alias.wrap_vec(),
    }
}

fn printed(name: &'static str, type_params: Vec<TypeParam>, types: Vec<TypeScriptType>) -> String {
    print(&mut module(
        name,
        type_params,
        TypeScriptType::UnlabelledTuple(types),
    ))
    .expect("the fixture is a valid module")
}

#[test]
fn a_repeated_application_shares_the_outer_type_and_leaves_a_small_argument_inline() {
    let bc = apply("B", named("C"));
    let abc = apply("A", bc.clone());
    let output = printed(
        "Params",
        vec![],
        vec![abc.clone(), apply("Z", abc), apply("Y", bc)],
    );

    assert!(output.contains("type Type0__A = A<B<C>>;"));
    assert_eq!(output.matches("Type0__A").count(), 3);
    assert!(output.contains("Z<Type0__A>"));
    assert!(output.contains("Y<B<C>>"));
}

#[test]
fn an_inner_type_used_only_by_the_shared_parent_stays_inline() {
    let outer = apply("A", apply("B", apply("C", named("D"))));
    let output = printed("Params", vec![], vec![outer.clone(), apply("Z", outer)]);

    assert!(output.contains("type Type0__A = A<B<C<D>>>;"));
    assert!(output.contains("Z<Type0__A>"));
    assert_eq!(output.matches("A<").count(), 1);
}

#[test]
fn an_independent_use_shares_the_inner_type_too() {
    let inner = apply("B", apply("C", named("D")));
    let outer = apply("A", inner.clone());
    let output = printed(
        "Params",
        vec![],
        vec![outer.clone(), apply("Z", outer), apply("Y", inner)],
    );

    assert!(output.contains("type Type0__B = B<C<D>>;"));
    assert!(output.contains("type Type1__A = A<Type0__B>;"));
    assert!(output.contains("Z<Type1__A>"));
    assert!(output.contains("Y<Type0__B>"));
}

#[test]
fn a_short_type_used_once_stays_inline() {
    let ty = apply("A", apply("B", named("C")));
    let output = printed("Params", vec![], ty.wrap_vec());

    assert_eq!(output.matches("type ").count(), 1);
    assert!(output.contains("A<B<C>>"));
}

#[test]
fn a_deep_type_used_once_splits_without_losing_any_layers() {
    let ty = (0..24).fold(named("T"), |inner, _| apply("A", inner));
    let output = printed("Params", vec![], ty.wrap_vec());

    assert_eq!(output.matches("A<").count(), 24);
    assert_eq!(output.matches("Type0__A").count(), 2);
    assert!(output.contains("A<Type0__A>"));
}

#[test]
fn the_artifact_formatter_preserves_75_nested_selection_sets() {
    let next = MemberKey::Named(PropertyName::try_from("next").expect("next is a legal key"));
    let label = MemberKey::Named(PropertyName::try_from("label").expect("label is a legal key"));
    let leaf = TypeScriptType::Object(BTreeMap::from([(
        label,
        TypeScriptType::Keyword(TypeScriptKeyword::String),
    )]));
    let data = (0..75).fold(leaf, |inner, _| {
        let reader = TypeScriptType::typeof_query(id("read"), vec![], inner.wrap_vec());
        TypeScriptType::Object(BTreeMap::from([(next, apply("ReturnType", reader))]))
    });
    let (_, output) = crate::printed(module("Data", vec![], data))
        .expect("the nested selection type is valid TypeScript");

    assert!(output.matches("type ").count() > 1);
    assert_eq!(output.matches("readonly next:").count(), 75);
    assert_eq!(output.matches("typeof read<").count(), 75);
    assert!(output.contains("readonly label: string"));
}

#[test]
fn a_shared_type_binds_only_the_parameters_it_uses_in_declaration_order() {
    let params = ["T", "U", "V"].map(|name| TypeParam::unconstrained(id(name)));
    let pair = TypeScriptType::generic(id("Pair"), vec![named("V"), named("T")]);
    let output = printed(
        "Params",
        params.to_vec(),
        vec![pair.clone(), pair, named("U")],
    );

    assert!(output.contains("type Type0__Pair<T, V> = Pair<V, T>;"));
    assert_eq!(output.matches("Type0__Pair<T, V>").count(), 3);
}

#[test]
fn a_type_that_needs_a_constrained_parameter_stays_in_scope() {
    let param = TypeParam {
        name: id("T"),
        constraint: named("Base").wrap_some(),
    };
    let ty = apply("Outer", apply("Inner", named("T")));
    let output = printed("Params", param.wrap_vec(), vec![ty.clone(), ty]);

    assert_eq!(output.matches("Outer<Inner<T>>").count(), 2);
}

#[test]
fn a_type_that_queries_a_function_parameter_stays_in_scope() {
    let value = TypeScriptType::typeof_query(id("input"), vec![], vec![]);
    let ty = apply("Outer", apply("Inner", value));
    let function = TypeScriptType::Function(
        FunctionType {
            type_params: vec![],
            params: TypedName {
                name: id("input"),
                type_: named("Item"),
            }
            .wrap_vec(),
            return_type: TypeScriptType::UnlabelledTuple(vec![ty.clone(), ty]),
        }
        .boxed(),
    );
    let output = printed("Params", vec![], function.wrap_vec());

    assert_eq!(output.matches("Outer<Inner<typeof input>>").count(), 2);
}

#[test]
fn a_private_alias_cannot_take_the_exported_name() {
    let ty = apply("A", apply("B", named("C")));
    let output = printed("Type0__A", vec![], vec![ty.clone(), ty]);

    assert_eq!(output.matches("type Type0__A =").count(), 1);
    assert!(output.contains("export type Type0__A ="));
    assert_eq!(output.matches("$Type0__A").count(), 3);
}
