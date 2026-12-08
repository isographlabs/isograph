use isograph_compiler::ArtifactPath;

/// A TypeScript module: its path and its items, in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeScriptModule {
    pub path: ArtifactPath,
    pub items: Vec<TypeScriptItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `type <name><params> = <type>;`
    TypeAlias(TypeAlias),
    /// `export function <name>(<params>): <type> { throw new Error("<message>"); }`
    ExportedThrowingFunction(ThrowingFunction),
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
    pub params: Vec<FunctionParam>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionParam {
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Any,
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
    pub params: Vec<FunctionParam>,
    pub return_type: TypeScriptType,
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
