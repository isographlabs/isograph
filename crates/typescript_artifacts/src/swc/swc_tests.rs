use std::collections::BTreeMap;

use common_lang_types::DescriptionValue;
use intern::string_key::Intern;
use prelude::Postfix;

use super::print;
use crate::generated_names::GeneratedModule;
use crate::identifier::{Identifier, PropertyName};
use crate::imports::{LocalName, ResolvedImports};
use crate::module::{
    AsExpression, ConditionalType, Expression, FunctionSignature, FunctionType, Import,
    ImportClause, ImportKind, IndexedAccess, Member, MemberKey, ThrowingFunction, TypeAlias,
    TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};

fn id(name: &str) -> Identifier {
    name.parse::<Identifier>()
        .expect("the fixture uses legal identifiers")
}

fn named(name: &str) -> TypeScriptType {
    TypeScriptType::reference(id(name))
}

fn apply(name: &str, argument: TypeScriptType) -> TypeScriptType {
    TypeScriptType::generic(id(name), argument.wrap_vec())
}

fn empty_module() -> TypeScriptModule {
    TypeScriptModule {
        file: GeneratedModule::Types,
        imports: ResolvedImports::default(),
        items: vec![],
    }
}

fn module(
    name: &'static str,
    type_params: Vec<TypeParam>,
    aliased: TypeScriptType,
) -> TypeScriptModule {
    let mut module = empty_module();
    let name = module
        .imports
        .names
        .identifier(LocalName::Generated(name))
        .expect("the fixture exports a legal identifier");
    let alias = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name,
        type_params,
        aliased,
    });
    module.items.push(alias);
    module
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
fn the_printer_preserves_type_operand_grouping() {
    let function = TypeScriptType::Function(
        FunctionType {
            type_params: vec![],
            params: vec![],
            return_type: named("A"),
        }
        .boxed(),
    );
    let conditional = TypeScriptType::Conditional(
        ConditionalType {
            check: named("B"),
            extends: named("C"),
            true_type: named("D"),
            false_type: named("E"),
        }
        .boxed(),
    );
    let indexed = TypeScriptType::IndexedAccess(
        IndexedAccess {
            object: TypeScriptType::Union(vec![
                function,
                TypeScriptType::Intersection(vec![conditional, named("F")]),
            ]),
            index: TypeScriptType::NumberLiteral(0),
        }
        .boxed(),
    );
    let output = print(&mut module("Result", vec![], indexed)).expect("the test module prints");

    assert_eq!(
        output.trim(),
        "export type Result = ((() => A) | (B extends C ? D : E) & F)[0];"
    );
}

#[test]
fn a_template_literal_type_keeps_its_raw_text() {
    let text = "\n  \\` \\${ \\\\ \\u0041 é ' ";
    let output = print(&mut module(
        "Result",
        vec![],
        TypeScriptType::TemplateLiteral(text.to_owned()),
    ))
    .expect("the test module prints");

    assert_eq!(output, format!("export type Result = `{text}`;\n"));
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
fn the_text_of_a_description_neither_ends_its_comment_nor_starts_a_tag() {
    let name = MemberKey::Named("name".parse::<PropertyName>().expect("name is a legal key"));
    let member = Member {
        description: "Not */, @id or `@id`.\n* An item"
            .intern()
            .to::<DescriptionValue>()
            .wrap_some(),
        type_: named("A"),
    };
    let object = TypeScriptType::Object(BTreeMap::from([(name, member)]));
    let (_, output) =
        crate::printed(module("Result", vec![], object)).expect("the test module prints");

    assert_eq!(
        output,
        "export type Result = {\n  /**\n   * Not *\\/, \\@id or `@id`.\n   * * An item\n   */\n  readonly name: A;\n};\n"
    );
}

#[test]
fn the_artifact_formatter_preserves_75_nested_selection_sets() {
    let next = MemberKey::Named("next".parse::<PropertyName>().expect("next is a legal key"));
    let label = MemberKey::Named(
        "label"
            .parse::<PropertyName>()
            .expect("label is a legal key"),
    );
    let leaf = TypeScriptType::Object(BTreeMap::from([(
        label,
        Member::undescribed(TypeScriptType::Keyword(TypeScriptKeyword::String)),
    )]));
    let data = (0..75).fold(leaf, |inner, _| {
        let reader = TypeScriptType::typeof_query(id("read"), vec![], inner.wrap_vec());
        let member = Member::undescribed(apply("ReturnType", reader));
        TypeScriptType::Object(BTreeMap::from([(next, member)]))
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

#[test]
fn a_shared_return_type_precedes_the_whole_overload_group() {
    let signature = |parameter, return_type| FunctionSignature {
        name: id("iso"),
        type_params: vec![],
        params: TypedName {
            name: id("input"),
            type_: TypeScriptType::Keyword(parameter),
        }
        .wrap_vec(),
        return_type,
    };
    let shared = apply("Promise", apply("Array", named("Date")));
    let mut module = empty_module();
    module.items = vec![
        TypeScriptItem::ExportedFunctionOverload(signature(
            TypeScriptKeyword::String,
            shared.clone(),
        )),
        TypeScriptItem::ExportedFunctionOverload(signature(TypeScriptKeyword::Number, shared)),
        TypeScriptItem::ExportedThrowingFunction(ThrowingFunction {
            error: id("Error"),
            signature: signature(
                TypeScriptKeyword::Unknown,
                TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
            ),
            message: String::new(),
        }),
    ];
    let output = print(&mut module).expect("the overloads have a compatible implementation");
    let (aliases, functions) = output
        .split_once("export function iso(")
        .expect("the fixture exports iso");

    assert!(aliases.contains("type Type0__Promise = Promise<Array<Date>>;"));
    assert_eq!(functions.matches("): Type0__Promise;").count(), 2);
    assert!(functions.contains("export function iso(input: unknown): unknown {"));
    assert!(!functions.contains("type "));
}

#[test]
fn a_declaration_and_an_assertion_share_a_type_and_keep_the_asserted_value() {
    let ty = apply("Promise", apply("Array", named("Date")));
    let mut module = empty_module();
    module.items = vec![
        TypeScriptItem::DeclaredConst(TypedName {
            name: id("items"),
            type_: ty.clone(),
        }),
        TypeScriptItem::ExportDefault(Expression::As(
            AsExpression {
                expression: Expression::Identifier(id("items")),
                type_: ty,
            }
            .boxed(),
        )),
    ];
    let output = print(&mut module).expect("the assertion uses the declared type");

    assert!(output.contains("type Type0__Promise = Promise<Array<Date>>;"));
    assert!(output.contains("declare const items: Type0__Promise;"));
    assert!(output.contains("export default items as Type0__Promise;"));
}

#[test]
fn a_recursive_alias_keeps_its_outer_constructor_when_another_alias_has_the_same_body() {
    let body = apply("ReadonlyArray", apply("ReadonlyArray", named("Node")));
    let mut module = module("Node", vec![], body.clone());
    module
        .items
        .push(TypeScriptItem::ExportedTypeAlias(TypeAlias {
            name: id("Nodes"),
            type_params: vec![],
            aliased: body,
        }));
    let output = print(&mut module).expect("the recursive type is guarded by an array");

    assert!(output.contains("export type Node = ReadonlyArray<ReadonlyArray<Node>>;"));
    assert!(output.contains("export type Nodes = ReadonlyArray<ReadonlyArray<Node>>;"));
}

#[test]
fn a_repeated_return_type_of_an_imported_generic_function_stays_inline() {
    let query = TypeScriptType::typeof_query(id("read"), vec![], named("T").wrap_vec());
    let result = apply("ReturnType", query);
    let mut module = module(
        "Results",
        TypeParam::unconstrained(id("T")).wrap_vec(),
        TypeScriptType::UnlabelledTuple(vec![result.clone(), result]),
    );
    module.imports.statements.push(Import {
        kind: ImportKind::Value,
        clause: ImportClause::Default(id("read")),
        from: "./read".to_owned(),
    });
    let output = print(&mut module).expect("the query applies read to T");

    assert_eq!(output.matches("ReturnType<typeof read<T>>").count(), 2);
}
