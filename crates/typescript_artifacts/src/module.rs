use std::collections::BTreeMap;

use isograph_compiler::ArtifactPath;

/// A TypeScript module: its path, its imports, and its items, in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeScriptModule {
    pub path: ArtifactPath,
    pub imports: Vec<Import>,
    pub items: Vec<TypeScriptItem>,
}

/// `import { <specifier>, ... } from '<from>';`, with `type` after `import` for
/// `ImportKind::Type`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Import {
    pub kind: ImportKind,
    pub specifiers: Vec<ImportSpecifier>,
    pub from: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ImportKind {
    Type,
    Value,
}

/// `<imported> as <local>`, or `<imported>` when `local` is `None`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ImportSpecifier {
    pub imported: String,
    pub local: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `type <name><params> = <type>;`
    TypeAlias(TypeAlias),
    /// `export function <name>(<params>): <type> { throw new Error("<message>"); }`
    ExportedThrowingFunction(ThrowingFunction),
    /// `let <name>: <type> = null;`
    NullInitializedLet(TypedName),
    /// `export default <expression>;`
    ExportDefault(ExportDefault),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExportDefault {
    /// `// <comment>` on the line above the export.
    pub comment: Option<String>,
    pub expression: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub name: String,
    pub type_params: Vec<TypeParam>,
    pub aliased: TypeScriptType,
}

/// A type parameter's name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeParam(pub String);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionSignature {
    pub name: String,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

/// A name and its type: a function parameter, or a `let`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypedName {
    pub name: String,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThrowingFunction {
    pub signature: FunctionSignature,
    pub message: String,
}

/// A TypeScript type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// `Name<Args>`, or `Name` with no arguments.
    Reference(TypeReference),
    Function(Box<FunctionType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Any,
    Null,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeReference {
    pub name: String,
    pub args: Vec<TypeScriptType>,
}

/// `<params>(<params>) => <return>`
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionType {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<ArrayElement>),
    Object(Vec<ObjectProperty>),
    /// `<expression> as <type>`
    As(Box<AsExpression>),
    /// `(<params>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObjectProperty {
    /// `// <comment>` on the line above the property.
    pub comment: Option<String>,
    pub name: String,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrayElement {
    /// `// <comment>` on the line above the element.
    pub comment: Option<String>,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AsExpression {
    pub expression: Expression,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrowFunction {
    pub params: Vec<TypedName>,
    pub return_type: Option<TypeScriptType>,
    pub body: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NullishAssign {
    pub target: String,
    pub value: Expression,
}

impl TypeScriptType {
    pub(crate) fn reference(name: &str) -> Self {
        Self::Reference(TypeReference {
            name: name.to_owned(),
            args: Vec::new(),
        })
    }

    pub(crate) fn generic(name: &str, args: Vec<TypeScriptType>) -> Self {
        Self::Reference(TypeReference {
            name: name.to_owned(),
            args,
        })
    }
}

impl ArrayElement {
    pub(crate) fn uncommented(value: Expression) -> Self {
        ArrayElement {
            comment: None,
            value,
        }
    }
}

impl Import {
    /// One `import <kind> { <specifiers> } from '<from>';` for each distinct `from` of
    /// `specifiers`, which are pairs of a `from` and a specifier.
    pub(crate) fn named_by_module(
        kind: ImportKind,
        specifiers: impl IntoIterator<Item = (String, ImportSpecifier)>,
    ) -> Vec<Import> {
        specifiers
            .into_iter()
            .fold(
                BTreeMap::<String, Vec<ImportSpecifier>>::new(),
                |mut by_module, (from, specifier)| {
                    by_module.entry(from).or_default().push(specifier);
                    by_module
                },
            )
            .into_iter()
            .map(|(from, specifiers)| Import::named(kind, specifiers, from))
            .collect()
    }

    /// `import <kind> { <specifiers> } from '<from>';`, with `specifiers` sorted by local name.
    pub(crate) fn named(
        kind: ImportKind,
        mut specifiers: Vec<ImportSpecifier>,
        from: String,
    ) -> Self {
        specifiers.sort_by(|a, b| a.local_name().cmp(b.local_name()));
        Import {
            kind,
            specifiers,
            from,
        }
    }
}

impl ImportSpecifier {
    /// `<imported>`
    pub(crate) fn plain(imported: &str) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: None,
        }
    }

    /// `<imported> as <local>`
    pub(crate) fn renamed(imported: &str, local: String) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: Some(local),
        }
    }

    /// The name the specifier binds in the importing module.
    fn local_name(&self) -> &str {
        self.local.as_deref().unwrap_or(self.imported.as_str())
    }
}

/// `imports`, one group of a module's imports, sorted by specifier.
pub(crate) fn sorted_group(mut imports: Vec<Import>) -> Vec<Import> {
    imports.sort_by(|a, b| a.from.cmp(&b.from));
    imports
}
