use std::cmp::Ordering;

use common_lang_types::{DiagnosticResult, EntityName, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, DeclaredField, DeclaredFieldTarget,
    HostLanguage, IsographDb, ReaderSelection, ReaderSelectionSet,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names, declared_field,
    declared_field_keys, entrypoint_keys, field_argument_definitions,
    selectable_reader_selection_set, selection_set_target,
};
use isograph_parser::Boolean;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::imports::{ModuleImports, RuntimeTypeName};
use crate::module::{
    BooleanLiteral, FunctionSignature, IndexedAccess, ThrowingFunction, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::{TypeScriptLiteralContext, printed};

const ISO_TS: &str = "iso.ts";
const ISO: &str = "iso";
const LITERAL_TYPE_PARAM: &str = "T";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

#[memo]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(iso_module(db, client)?)
}

/// The module `iso.ts` declares one overload of `iso` for each `entity`
/// literal, `field` literal and entrypoint, followed by an implementation that
/// throws.
pub(crate) fn iso_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let mut overloads = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let declared = declared_field(db, client, key.entity, key.selectable).clone_err()?;
            let mut mismatches = Vec::new();
            if let Some(selection_set) =
                selectable_reader_selection_set(db, client, key.entity, key.selectable)
                    .clone_err()?
            {
                push_argument_mismatches(
                    db,
                    client,
                    key.entity,
                    selection_set,
                    &mut imports,
                    &mut mismatches,
                )?;
            }
            field_overload(key.dereference(), declared, mismatches, &mut imports).wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    overloads.extend(
        declared_entity_names(db, client)
            .iter()
            .map(|entity| entity_overload(entity.dereference(), &mut imports)),
    );
    overloads.extend(
        entrypoint_keys(db, client)
            .iter()
            .map(|entrypoint| entrypoint_overload(entrypoint.dereference(), &mut imports)),
    );
    overloads.sort_by(|a, b| overload_order(a.literal.as_str(), b.literal.as_str()));
    let items = overloads
        .into_iter()
        .map(|overload| TypeScriptItem::ExportedFunctionOverload(overload.signature(&mut imports)))
        .chain(std::iter::once(TypeScriptItem::ExportedThrowingFunction(
            ThrowingFunction {
                signature: FunctionSignature {
                    name: ISO.to_owned(),
                    type_params: Vec::new(),
                    params: TypedName {
                        name: "_literal".to_owned(),
                        type_: TypeScriptType::Keyword(TypeScriptKeyword::String),
                    }
                    .wrap_vec(),
                    return_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                },
                message: UNEXPECTED_INVOCATION.to_owned(),
            },
        )))
        .collect::<Vec<_>>();
    let path = ArtifactPath::try_from(ISO_TS.to_owned())?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

struct Overload {
    literal: String,
    returns: TypeScriptType,
}

impl Overload {
    /// ```ts
    /// iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>):
    ///   <returns>
    /// ```
    fn signature(self, imports: &mut ModuleImports) -> FunctionSignature {
        let literal_type = || TypeScriptType::reference(LITERAL_TYPE_PARAM);
        FunctionSignature {
            name: ISO.to_owned(),
            type_params: TypeParam(LITERAL_TYPE_PARAM.to_owned()).wrap_vec(),
            params: TypedName {
                name: "literal".to_owned(),
                type_: TypeScriptType::Intersection(vec![
                    literal_type(),
                    imports.generic_runtime_type(
                        RuntimeTypeName::MatchesWhitespaceAndString,
                        vec![TypeScriptType::StringLiteral(self.literal), literal_type()],
                    ),
                ]),
            }
            .wrap_vec(),
            return_type: self.returns,
        }
    }
}

/// `mismatches` holds one `ArgumentMismatch` for each argument in the
/// declaration selection set of the field that is not a variable. When it
/// holds one, the overload returns `CheckedArguments<<identity>, <mismatches>>`.
fn field_overload(
    key: SelectableKey,
    declared: &DeclaredField,
    mismatches: Vec<TypeScriptType>,
    imports: &mut ModuleImports,
) -> Overload {
    let identity = match (declared.target, declared.directive_set) {
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInput
        }
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInput
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInputTo
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInputTo
        }
    };
    let param = imports.param_type(key);
    let args = match declared.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => vec![param, imports.entity_type(target)],
    };
    let identity = imports.generic_runtime_type(identity, args);
    let returns = if mismatches.is_empty() {
        identity
    } else {
        imports.generic_runtime_type(
            RuntimeTypeName::CheckedArguments,
            vec![identity, TypeScriptType::Union(mismatches)],
        )
    };
    Overload {
        literal: format!("field {}.{}", key.entity, key.selectable),
        returns,
    }
}

/// Pushes `ArgumentMismatch<<argument>, <parameter>, <message>>` for each
/// argument that is not a variable, of each selection of `selection_set`, a
/// selection set on `entity`, at any depth. `<argument>` is the type of the
/// value, with `never` for a variable inside a list or an object, which
/// every type accepts. `<parameter>` is the type of the parameter that the
/// argument fills.
fn push_argument_mismatches<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selection_set: &ReaderSelectionSet<VariableName>,
    imports: &mut ModuleImports,
    mismatches: &mut Vec<TypeScriptType>,
) -> DiagnosticResult<()> {
    selection_set.0.values().try_for_each(|selection| {
        let selected = SelectableKey {
            entity,
            selectable: selection.name,
        };
        if selection
            .arguments
            .iter()
            .any(|argument| !matches!(argument, ArgumentValue::Variable(_)))
        {
            let definitions =
                field_argument_definitions(db, client, entity, selection.name).clone_err()?;
            selection
                .arguments
                .iter()
                .zip(definitions.iter())
                .enumerate()
                .filter(|(_, (argument, _))| !matches!(argument, ArgumentValue::Variable(_)))
                .for_each(|(position, (argument, definition))| {
                    let mut message = String::new();
                    write_selection(selection, &mut message);
                    message.push_str(": ");
                    write_value(argument, &mut message);
                    message.push_str(" does not fit ");
                    message.push_str(definition.name.lookup());
                    let parameter = TypeScriptType::IndexedAccess(
                        IndexedAccess {
                            object: imports.parameters_type(selected),
                            index: position,
                        }
                        .boxed(),
                    );
                    mismatches.push(imports.generic_runtime_type(
                        RuntimeTypeName::ArgumentMismatch,
                        vec![
                            argument_type(argument),
                            parameter,
                            TypeScriptType::StringLiteral(message),
                        ],
                    ));
                });
        }
        if let Some(nested) = selection.selection_set.as_ref() {
            let target = selection_set_target(db, client, entity, selection.name)
                .clone_err()?
                .dereference();
            push_argument_mismatches(db, client, target, nested, imports, mismatches)?;
        }
        ().wrap_ok()
    })
}

fn argument_type(value: &ArgumentValue<VariableName>) -> TypeScriptType {
    match value {
        ArgumentValue::Variable(_) => TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ArgumentValue::String(string) => TypeScriptType::StringLiteral(string.lookup().to_owned()),
        ArgumentValue::Integer(integer) => TypeScriptType::IntegerLiteral(integer.dereference()),
        ArgumentValue::Boolean(Boolean::True) => {
            TypeScriptType::BooleanLiteral(BooleanLiteral::True)
        }
        ArgumentValue::Boolean(Boolean::False) => {
            TypeScriptType::BooleanLiteral(BooleanLiteral::False)
        }
        ArgumentValue::Null => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        ArgumentValue::Object(entries) => TypeScriptType::Object(
            entries
                .iter()
                .map(|(key, entry)| (key.lookup().to_owned(), argument_type(entry)))
                .collect(),
        ),
        ArgumentValue::List(items) => {
            TypeScriptType::UnlabelledTuple(items.iter().map(argument_type).collect())
        }
    }
}

/// `<name>(<argument>, ...)`, or `<name>` without arguments.
fn write_selection(selection: &ReaderSelection<VariableName>, out: &mut String) {
    out.push_str(selection.name.lookup());
    if selection.arguments.is_empty() {
        return;
    }
    out.push('(');
    write_separated(selection.arguments.iter(), out, write_value);
    out.push(')');
}

/// The value as an iso literal writes it.
fn write_value(value: &ArgumentValue<VariableName>, out: &mut String) {
    match value {
        ArgumentValue::Variable(name) => out.push_str(name.lookup()),
        ArgumentValue::String(string) => {
            out.push('"');
            out.push_str(string.lookup());
            out.push('"');
        }
        ArgumentValue::Integer(integer) => out.push_str(integer.to_string().as_str()),
        ArgumentValue::Boolean(Boolean::True) => out.push_str("true"),
        ArgumentValue::Boolean(Boolean::False) => out.push_str("false"),
        ArgumentValue::Null => out.push_str("null"),
        ArgumentValue::Object(entries) => {
            if entries.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{ ");
            write_separated(entries.iter(), out, |(key, entry), out| {
                out.push_str(key.lookup());
                out.push_str(": ");
                write_value(entry, out);
            });
            out.push_str(" }");
        }
        ArgumentValue::List(items) => {
            out.push('[');
            write_separated(items.iter(), out, write_value);
            out.push(']');
        }
    }
}

fn write_separated<T>(
    items: impl Iterator<Item = T>,
    out: &mut String,
    mut write: impl FnMut(T, &mut String),
) {
    items.enumerate().for_each(|(index, item)| {
        if index > 0 {
            out.push_str(", ");
        }
        write(item, out);
    });
}

fn entity_overload(entity: EntityName, imports: &mut ModuleImports) -> Overload {
    Overload {
        literal: format!("entity {entity}"),
        returns: imports.runtime_type(RuntimeTypeName::Entity),
    }
}

fn entrypoint_overload(entrypoint: SelectableKey, imports: &mut ModuleImports) -> Overload {
    Overload {
        literal: format!("entrypoint {}.{}", entrypoint.entity, entrypoint.selectable),
        returns: imports.entrypoint_type(entrypoint),
    }
}

/// `MatchesWhitespaceAndString<'field User.bestFriend', T>` accepts any literal
/// that starts with `field User.bestFriend`, so the overload for
/// `field User.bestFriendId` must come first.
fn overload_order(a: &str, b: &str) -> Ordering {
    if a.starts_with(b) || b.starts_with(a) {
        b.len().cmp(a.len().reference())
    } else {
        a.cmp(b)
    }
}
