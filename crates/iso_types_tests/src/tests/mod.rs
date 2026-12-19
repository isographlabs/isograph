mod compile;
mod field;
mod fit;
mod print;
mod selection;
mod typescript;

use iso_types::{
    DeclarationError, DeclarationProblem, Declarations, EntityDeclaration, FieldDeclaration,
    Fields, IsoType, Scope, ValidatedDeclarations, ValidatedFields, Value, WrittenType,
    WrittenValueType, validate_declarations,
};
use isograph_parser::{
    IsoLiteralItem, parse_iso_literal, written_entity_declaration, written_field_declaration,
    written_selection,
};
use nonempty::NonEmpty;
use prelude::Postfix;

/// The declarations of iso-types-examples.md that compile, with the
/// entities that its fields and selections name.
const DECLARATIONS: &str = "
entity Clock
entity Handle<T>
struct Cursor(String)
struct Score(Number)
struct Flag(Boolean)
struct Range { from: Number, to: Number }
struct Empty {}
struct Box<T>(T)
struct Page<T> { items: Array<T>, next: Option<Cursor> }
struct Id<T>(String)
enum Size { Compact, Full }
enum Filter { All, Between(Range) }
enum Either<A, B> { Left(A), Right(B) }
enum Tagged<T> { Only }
enum Single { Only }
enum Void {}
enum NoValue<T> {}
enum Expr { Lit(Number), Neg(Expr), Add(Sum) }
struct Sum { left: Expr, right: Expr }
struct Lookup<T> { found: Result<Option<T>, String> }
enum Density { Compact, Sparse }
entity Root
entity President
struct User { name: String }
entity Post
entity Foo
entity Bar
";

/// The item of `literal`, which parses without an error.
fn item(literal: &str) -> IsoLiteralItem {
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![], "the fixtures of each test parse");
    parsed
        .item
        .expect("the fixtures of each test parse")
        .item
        .item
        .item
}

/// Each non-empty line of `source` is one literal, and the declaration at
/// index `i` is the literal on the `i`-th non-empty line.
fn compile(source: &str) -> ValidatedDeclarations {
    validate_declarations(item_declarations(source).as_slice(), &[])
}

/// The declaration of each non-empty line of `source`, in order.
fn item_declarations(source: &str) -> Vec<EntityDeclaration> {
    source
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| match item(line) {
            IsoLiteralItem::Entity(declaration) => written_entity_declaration(&declaration)
                .expect("the declarations of each test convert"),
            item => panic!("each line of a declarations source is a declaration, got {item:?}"),
        })
        .collect()
}

/// The declarations of `source`, which has no error.
fn compiled(source: &str) -> Declarations {
    let validated = compile(source);
    assert_eq!(
        validated.errors,
        vec![],
        "the declarations of each test compile"
    );
    validated.declarations
}

/// The header of the `field` literal `literal`:
/// `field("field<T> T.asOk<E> to Result<T, E>")`.
fn field(literal: &str) -> FieldDeclaration {
    match item(literal) {
        IsoLiteralItem::Selectable(declaration) => {
            written_field_declaration(&declaration).expect("the fields of each test convert")
        }
        item => panic!("expected a field, got {item:?}"),
    }
}

/// The type of the parameter in `field Root.t(x: {type_})`.
fn written(type_: &str) -> WrittenType {
    field(format!("field Root.t(x: {type_})").as_str())
        .parameters
        .remove(0)
        .type_
}

/// `written(type_)` with its arguments as a `WrittenValueType`. A type
/// without type arguments has none written.
fn value_type(type_: &str) -> WrittenValueType {
    let written = written(type_);
    WrittenValueType {
        name: written.name,
        arguments: NonEmpty::from_vec(written.arguments),
    }
}

/// The argument of the selection in `field Root.t { t({value}) }`.
fn value(value: &str) -> Value {
    match item(format!("field Root.t {{ t({value}) }}").as_str()) {
        IsoLiteralItem::Selectable(declaration) => {
            let selection_set = declaration
                .selection_set
                .expect("the literal writes a selection set");
            let slot = selection_set.item.0[0]
                .item
                .as_ref()
                .expect("the values of each test parse");
            written_selection(slot.item.item.reference())
                .expect("the values of each test convert")
                .arguments
                .remove(0)
        }
        item => panic!("expected a field, got {item:?}"),
    }
}

/// The fields of the `field` literals `fields` against the declarations of
/// the examples.
fn validate_fields(declarations: &Declarations, fields: &[&str]) -> ValidatedFields {
    declarations.validate_fields(
        fields
            .iter()
            .map(|literal| field(literal))
            .collect::<Vec<_>>()
            .as_slice(),
        &[],
    )
}

/// The fields of the `field` literals `fields`, which have no error.
fn valid_fields(declarations: &Declarations, fields: &[&str]) -> Fields {
    let validated = validate_fields(declarations, fields);
    assert_eq!(
        validated.errors,
        vec![],
        "the fields of each test are valid"
    );
    validated.fields
}

/// The type `source`, written where no type parameter is in scope.
fn resolved(declarations: &Declarations, source: &str) -> IsoType {
    resolved_in(declarations, Scope::default().reference(), source)
}

/// The type `source`, written where `scope` is in scope.
fn resolved_in(declarations: &Declarations, scope: &Scope, source: &str) -> IsoType {
    declarations
        .resolve_type(scope, written(source).reference())
        .expect("the types of each test resolve")
}

fn declaration_errors(errors: Vec<(usize, DeclarationProblem)>) -> Vec<DeclarationError> {
    errors
        .into_iter()
        .map(|(declaration, problem)| DeclarationError {
            declaration,
            problem,
        })
        .collect()
}
