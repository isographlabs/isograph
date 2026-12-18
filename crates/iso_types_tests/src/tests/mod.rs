mod compile;
mod field;
mod fit;
mod print;
mod selection;
mod typescript;

use iso_types::{
    DeclarationError, DeclarationProblem, Declarations, FieldDeclaration, FieldName, IsoType,
    ParameterDeclaration, Scope, TypeParameterName, Value, VariableName, WrittenType,
    WrittenValueType, validate_declarations,
};
use iso_types_parser::{ParseError, parse_declarations, parse_type, parse_value};
use nonempty::NonEmpty;
use prelude::Postfix;

/// The declarations of iso-types-examples.md that compile, with the
/// entities that its fields and selections name.
const DECLARATIONS: &str = "
entity Clock
entity Handle<T>
struct Cursor(String)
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
struct Path { parent: Option<Path> }
enum Expr { Lit(Number), Neg(Expr), Add(Sum) }
struct Sum { left: Expr, right: Expr }
enum Nested<T> { Leaf(T), Deeper(Nested<Array<T>>) }
struct Lookup<T> { found: Result<Option<T>, String> }
enum Density { Compact, Sparse }
entity Root
entity President
struct User { name: String }
entity Post
entity Foo
entity Bar
";

/// Why a declarations source does not compile.
#[derive(Debug, PartialEq, Eq)]
enum CompileError {
    Parse(ParseError),
    Declarations(NonEmpty<DeclarationError>),
}

fn compile(source: &str) -> Result<Declarations, CompileError> {
    let parsed = parse_declarations(source).map_err(CompileError::Parse)?;
    validate_declarations(parsed.as_slice()).map_err(CompileError::Declarations)
}

fn compiled(source: &str) -> Declarations {
    compile(source).expect("the declarations of each test compile")
}

fn written(source: &str) -> WrittenType {
    parse_type(source).expect("the types of each test parse")
}

/// The type that a value writes before its payload, as `source` writes it.
/// A type without type arguments has none written.
fn value_type(source: &str) -> WrittenValueType {
    let written = written(source);
    WrittenValueType {
        name: written.name,
        arguments: NonEmpty::from_vec(written.arguments),
    }
}

fn value(source: &str) -> Value {
    parse_value(source).expect("the values of each test parse")
}

fn resolved(declarations: &Declarations, source: &str) -> IsoType {
    resolved_in(declarations, Scope::default().reference(), source)
}

fn resolved_in(declarations: &Declarations, scope: &Scope, source: &str) -> IsoType {
    declarations
        .resolve_type(scope, written(source).reference())
        .expect("the types of each test resolve")
}

fn type_parameters(names: &[&str]) -> Vec<TypeParameterName> {
    names
        .iter()
        .map(|name| TypeParameterName(name.to_string()))
        .collect()
}

/// `field<T> Page<T>.contains(item: T)` is
/// `field(&["T"], "Page<T>", "contains", &[], &[("item", "T")], None)`.
fn field(
    parent_type_parameters: &[&str],
    parent: &str,
    name: &str,
    own_type_parameters: &[&str],
    parameters: &[(&str, &str)],
    to: Option<&str>,
) -> FieldDeclaration {
    FieldDeclaration {
        parent_type_parameters: type_parameters(parent_type_parameters),
        parent: written(parent),
        name: FieldName(name.to_string()),
        type_parameters: type_parameters(own_type_parameters),
        parameters: parameters
            .iter()
            .map(|(name, type_source)| ParameterDeclaration {
                name: VariableName(name.to_string()),
                type_: written(type_source),
            })
            .collect(),
        to: to.map(written),
    }
}

fn declaration_errors(errors: Vec<(usize, DeclarationProblem)>) -> Result<(), CompileError> {
    CompileError::Declarations(
        NonEmpty::from_vec(
            errors
                .into_iter()
                .map(|(declaration, problem)| DeclarationError {
                    declaration,
                    problem,
                })
                .collect(),
        )
        .expect("each test that expects errors lists at least one"),
    )
    .wrap_err()
}
