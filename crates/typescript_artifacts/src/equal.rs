//! The comparisons of the arguments of a field.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
use indexmap::set::Slice;
use intern::Lookup;
use iso_types::{
    EntityType, IsoType, NamedEntity, Payload, Shape, TypeParameterName, ValueKeyName, VariantName,
};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, declared_field_keys,
    entity_host_shape, field_argument_definitions, field_identity,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::built_in::{NativeType, native_type};
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, RuntimeTypeName, TypeOwner};
use crate::iso_type::{WrapperForm, wrapper_form};
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, ExportedConst, Expression, FunctionType,
    MemberExpression, StrictEquals, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType, TypedName,
};
use crate::names::{
    GeneratedModule, OBJECT, VARIANT_KIND, VARIANT_VALUE, WRAPPER_VALUE, equal_parameter_name,
    variant_tag,
};
use crate::project::exported_entity_literal;
use crate::{LiteralArgument, TypeScriptLiteralContext, printed};

/// `None` when no parameter needs a function of `equal.ts`.
#[memo(raw)]
pub(crate) fn equal_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let entities = compared_entities(db, client)?;
    if entities.is_empty() {
        return None.wrap_ok();
    }
    printed(equal_module(db, client, entities.reference())?)?
        .wrap_some()
        .wrap_ok()
}

/// The module `equal.ts` exports a function for each of `entities`.
fn equal_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entities: &BTreeMap<EntityName, GeneratedComparison>,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    // An exported function gets its name before any other binding does.
    let functions = entities
        .iter()
        .map(|(entity, comparison)| {
            let entity = entity.dereference();
            let name = imports.identifier(LocalName::EqualFunction(entity))?;
            (entity, name, comparison).wrap_ok()
        })
        .collect::<Result<Vec<_>, IdentifierError>>()?;
    let items = functions
        .into_iter()
        .map(|(entity, name, comparison)| {
            let value = equal_function(db, client, entity, comparison, &mut imports)?;
            TypeScriptItem::ExportedConst(ExportedConst { name, value }).wrap_ok()
        })
        .collect::<DiagnosticResult<_>>()?;
    let file = GeneratedModule::Equal;
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

/// How two values of an entity are compared. `TGenerated` is what is known
/// about a function in `equal.ts`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Comparison<TGenerated> {
    /// `Object.is`
    ObjectIs,
    /// `equalArray` of the runtime
    Array,
    /// The function that the author passes to the literal of the entity, which
    /// has these type parameters
    Author(Box<Slice<TypeParameterName>>),
    /// The function of the entity in `equal.ts`
    Generated(TGenerated),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GeneratedComparison {
    type_parameters: Box<Slice<TypeParameterName>>,
    parts: Parts,
}

/// The parts of a value that a generated function compares.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Parts {
    Wrapped(IsoType),
    Keys(BTreeMap<ValueKeyName, IsoType>),
    Variants(BTreeMap<VariantName, IsoType>),
}

#[memo]
fn comparison<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<Comparison<GeneratedComparison>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    match native_type(entity) {
        Some(NativeType::Array) => return Comparison::Array.wrap_ok(),
        Some(NativeType::String | NativeType::Number | NativeType::Boolean | NativeType::Null) => {
            return Comparison::ObjectIs.wrap_ok();
        }
        None => {}
    }
    let NamedEntity {
        type_parameters,
        shape,
    } = entity_host_shape(db, client, entity)?;
    let parts = match shape {
        Shape::Opaque => {
            return match exported_entity_literal(db, client, entity)?.1.argument {
                LiteralArgument::Passed => Comparison::Author(type_parameters),
                LiteralArgument::NotPassed => Comparison::ObjectIs,
            }
            .wrap_ok();
        }
        Shape::Struct(Payload::Wrapper(payload)) => match wrapper_form(payload.entity_name()) {
            WrapperForm::BrandedPrimitive => return Comparison::ObjectIs.wrap_ok(),
            WrapperForm::Object => Parts::Wrapped(payload),
        },
        Shape::Struct(Payload::Record(keys)) => Parts::Keys(keys),
        Shape::Enum(variants) => Parts::Variants(variants),
    };
    Comparison::Generated(GeneratedComparison {
        type_parameters,
        parts,
    })
    .wrap_ok()
}

/// The `comparison` of an entity without the parts of a value. It stays equal
/// when a member of a struct or a variant of an enum changes.
#[memo]
fn comparison_without_parts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<Comparison<()>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    match comparison(db, client, entity).clone_err()? {
        Comparison::ObjectIs => Comparison::ObjectIs,
        Comparison::Array => Comparison::Array,
        Comparison::Author(type_parameters) => Comparison::Author(type_parameters.clone()),
        Comparison::Generated(_) => Comparison::Generated(()),
    }
    .wrap_ok()
}

/// The entities whose function in `equal.ts` compares a part of an argument.
fn compared_entities<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<BTreeMap<EntityName, GeneratedComparison>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut entities = BTreeMap::new();
    declared_field_keys(db, client).iter().try_for_each(|key| {
        let key = key.dereference();
        if field_identity(db, client, key)?.is_none() {
            return ().wrap_ok();
        }
        field_argument_definitions(db, client, key)
            .clone_err()?
            .iter()
            .try_for_each(|definition| {
                add_compared_entities(db, client, definition.type_.clone_err()?, &mut entities)
            })
    })?;
    entities.wrap_ok()
}

fn add_compared_entities<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
    entities: &mut BTreeMap<EntityName, GeneratedComparison>,
) -> DiagnosticResult<()>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let IsoType::Entity(entity) = type_ else {
        return ().wrap_ok();
    };
    match comparison(db, client, entity.name()).clone_err()? {
        Comparison::ObjectIs => return ().wrap_ok(),
        Comparison::Array | Comparison::Author(_) => {}
        Comparison::Generated(generated) => {
            if let Entry::Vacant(slot) = entities.entry(entity.name()) {
                slot.insert(generated.clone());
                let mut add = |part: &IsoType| add_compared_entities(db, client, part, entities);
                match generated.parts.reference() {
                    Parts::Wrapped(type_) => add(type_)?,
                    Parts::Keys(keys) => keys.values().try_for_each(add)?,
                    Parts::Variants(variants) => variants.values().try_for_each(add)?,
                }
            }
        }
    }
    entity
        .arguments()
        .iter()
        .try_for_each(|argument| add_compared_entities(db, client, argument, entities))
}

/// The function that compares two values of `type_`. The function of a type
/// parameter is a parameter of the function of its entity.
pub(crate) fn equal_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    type_: &IsoType,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let entity = match type_ {
        IsoType::Parameter(name) => {
            let name =
                imports.identifier(LocalName::EqualParameter((owner, name.dereference())))?;
            return Expression::Identifier(name).wrap_ok();
        }
        IsoType::Entity(entity) => entity,
    };
    let function = match comparison_without_parts(db, client, entity.name()).clone_err()? {
        Comparison::ObjectIs => return object_is(imports)?.wrap_ok(),
        Comparison::Array => imports.runtime_function(RuntimeFunctionName::EqualArray)?,
        Comparison::Author(parameters) => author_function(owner, entity, parameters, imports)?,
        Comparison::Generated(()) => imports.equal_function(owner, entity.name())?,
    };
    if entity.arguments().is_empty() {
        return function.wrap_ok();
    }
    let arguments = entity
        .arguments()
        .iter()
        .map(|argument| equal_expression(db, client, owner, argument, imports))
        .collect::<Result<_, _>>()?;
    call(function, arguments).wrap_ok()
}

/// `Draft__entity as unknown as Equal<Draft>`, or for `Box<Number>`
/// `Box__entity as unknown as (equalT: Equal<number>) => Equal<Box<number>>`.
/// The plugins replace the call of the literal by the function of the author.
fn author_function(
    owner: TypeOwner,
    entity: &EntityType,
    type_parameters: &Slice<TypeParameterName>,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let type_ = imports.iso_type(owner, IsoType::Entity(entity.clone()).reference())?;
    let equal = imports.generic_runtime_type(RuntimeTypeName::Equal, type_.wrap_vec())?;
    let type_ = if entity.arguments().is_empty() {
        equal
    } else {
        let params = type_parameters
            .iter()
            .zip(entity.arguments())
            .map(|(parameter, argument)| {
                let argument = imports.iso_type(owner, argument)?;
                TypedName {
                    name: Identifier::try_from(equal_parameter_name(parameter.dereference()))?,
                    type_: imports
                        .generic_runtime_type(RuntimeTypeName::Equal, argument.wrap_vec())?,
                }
                .wrap_ok()
            })
            .collect::<Result<_, IdentifierError>>()?;
        TypeScriptType::Function(
            FunctionType {
                type_params: Vec::new(),
                params,
                return_type: equal,
            }
            .boxed(),
        )
    };
    let unknown = AsExpression {
        expression: imports.entity_value(entity.name())?,
        type_: TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
    };
    Expression::As(
        AsExpression {
            expression: Expression::As(unknown.boxed()),
            type_,
        }
        .boxed(),
    )
    .wrap_ok()
}

/// `(a: Range, b: Range): boolean => <body>`, or for `Page<T>`
/// `<T>(equalT: Equal<T>) => (a: Page<T>, b: Page<T>): boolean => <body>`.
fn equal_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    comparison: &GeneratedComparison,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let owner = TypeOwner::Comparison(entity);
    let GeneratedComparison {
        type_parameters,
        parts,
    } = comparison;
    let type_ = IsoType::Entity(EntityType::declared(entity, type_parameters));
    let type_ = imports.iso_type(owner, type_.reference())?;
    let (a, b) = if compares_nothing(parts) {
        ("_a", "_b")
    } else {
        ("a", "b")
    };
    let compared = Compared {
        a: imports.identifier(LocalName::Generated(a))?,
        b: imports.identifier(LocalName::Generated(b))?,
    };
    let body = body(db, client, entity, parts, compared, imports)?;
    let function = arrow(ArrowFunction {
        type_params: Vec::new(),
        params: [compared.a, compared.b]
            .map(|name| TypedName {
                name,
                type_: type_.clone(),
            })
            .to(),
        rest: None,
        return_type: TypeScriptType::Keyword(TypeScriptKeyword::Boolean).wrap_some(),
        body,
    });
    if type_parameters.is_empty() {
        return function.wrap_ok();
    }
    let (type_params, params) = type_parameters
        .iter()
        .copied()
        .map(|parameter| {
            let name = imports.identifier(LocalName::TypeParameter((owner, parameter)))?;
            let type_ = TypeScriptType::reference(name).wrap_vec();
            let equal = TypedName {
                name: imports.identifier(LocalName::UnusedEqualParameter((owner, parameter)))?,
                type_: imports.generic_runtime_type(RuntimeTypeName::Equal, type_)?,
            };
            (TypeParam::unconstrained(name), equal).wrap_ok()
        })
        .collect::<Result<(Vec<_>, Vec<_>), IdentifierError>>()?;
    arrow(ArrowFunction {
        type_params,
        params,
        rest: None,
        return_type: None,
        body: function,
    })
    .wrap_ok()
}

/// The names of the two values that a function compares.
#[derive(Clone, Copy)]
struct Compared {
    a: Identifier,
    b: Identifier,
}

impl Compared {
    /// `a.<property>` and `b.<property>`
    fn member(self, property: &str) -> Result<Vec<Expression>, IdentifierError> {
        let property = property.parse::<PropertyName>()?;
        [self.a, self.b]
            .map(|value| member(Expression::Identifier(value), property))
            .to::<Vec<_>>()
            .wrap_ok()
    }
}

fn body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    parts: &Parts,
    compared: Compared,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let owner = TypeOwner::Comparison(entity);
    let mut equal_member = |name: &str, type_: &IsoType| {
        let function = equal_expression(db, client, owner, type_, imports)?;
        call(function, compared.member(name)?).wrap_ok::<Diagnostic>()
    };
    match parts {
        Parts::Wrapped(type_) => equal_member(WRAPPER_VALUE, type_),
        Parts::Keys(keys) => keys
            .iter()
            .filter(|(_, type_)| !has_one_value(type_))
            .map(|(key, type_)| equal_member(key.lookup(), type_))
            .collect::<Result<_, _>>()
            .map(Expression::And),
        Parts::Variants(variants) => variants
            .iter()
            .map(|(variant, payload)| {
                equal_variant(
                    entity,
                    variant.dereference(),
                    payload,
                    compared,
                    |payload| equal_member(VARIANT_VALUE, payload),
                )
            })
            .collect::<Result<_, _>>()
            .map(Expression::Or),
    }
}

/// `a.kind === '<tag>' && b.kind === '<tag>'`, and the comparison of the two
/// payloads.
fn equal_variant(
    entity: EntityName,
    variant: VariantName,
    payload: &IsoType,
    compared: Compared,
    equal_payload: impl FnOnce(&IsoType) -> DiagnosticResult<Expression>,
) -> DiagnosticResult<Expression> {
    let tag = variant_tag(entity, variant);
    let mut operands = compared
        .member(VARIANT_KIND)?
        .into_iter()
        .map(|left| {
            let right = Expression::String(tag.clone());
            Expression::StrictEquals(StrictEquals { left, right }.boxed())
        })
        .collect::<Vec<_>>();
    if !has_one_value(payload) {
        operands.push(equal_payload(payload)?);
    }
    Expression::And(operands).wrap_ok()
}

/// Whether the function of the entity does not read the two values.
fn compares_nothing(parts: &Parts) -> bool {
    match parts {
        Parts::Wrapped(_) => false,
        Parts::Keys(keys) => keys.values().all(has_one_value),
        Parts::Variants(variants) => variants.is_empty(),
    }
}

/// Two values of such a type are always equal.
fn has_one_value(type_: &IsoType) -> bool {
    matches!(
        type_.entity_name().and_then(native_type),
        Some(NativeType::Null)
    )
}

fn object_is(imports: &mut ModuleImports) -> Result<Expression, IdentifierError> {
    let object = imports.identifier(LocalName::Generated(OBJECT))?;
    member(
        Expression::Identifier(object),
        "is".parse::<PropertyName>()?,
    )
    .wrap_ok()
}

fn member(object: Expression, property: PropertyName) -> Expression {
    Expression::Member(MemberExpression { object, property }.boxed())
}

fn call(callee: Expression, args: Vec<Expression>) -> Expression {
    Expression::Call(CallExpression { callee, args }.boxed())
}

fn arrow(function: ArrowFunction) -> Expression {
    Expression::Arrow(function.boxed())
}
