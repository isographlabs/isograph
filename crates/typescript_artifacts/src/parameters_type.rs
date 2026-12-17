use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName};
use intern::Lookup;
use isograph_compiler::{
    ArgumentDefinition, ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    NonNullVariableType, SelectableKey, VariableType, field_argument_definitions,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use swc_ecma_ast::EsReserved;

use crate::imports::ModuleImports;
use crate::module::{
    TupleMember, TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
use crate::names::{PARAMETERS_TYPE, artifact_path, parameters_type_name};
use crate::{TypeScriptLiteralContext, printed};

/// `None` when the field declares no argument.
#[memo]
pub(crate) fn parameters_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    if definitions.is_empty() {
        return None.wrap_ok();
    }
    printed(parameters_type_module(
        db,
        client,
        SelectableKey { entity, selectable },
        definitions.as_slice(),
    )?)?
    .wrap_some()
    .wrap_ok()
}

/// The module `<E>/fields/<f>/parameters_type.ts` exports the tuple type of
/// the arguments that the field's function receives as `parameters`.
fn parameters_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    definitions: &[ArgumentDefinition],
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let members = definitions
        .iter()
        .map(|definition| {
            let name = definition.name.lookup();
            // A generated file is a module, and a module is strict code.
            if name.is_reserved() || name.is_reserved_in_strict_mode(true) {
                return Diagnostic::new(
                    format!(
                        "`{field}` declares an argument named `{name}`, which is a reserved word of TypeScript and cannot label an element of the tuple type of the field's arguments."
                    ),
                    None,
                )
                .wrap_err();
            }
            TupleMember {
                label: name.to_owned(),
                type_: argument_type(definition.type_.reference(), &mut imports),
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: parameters_type_name(field),
        aliased: TypeScriptType::Tuple(members),
    })
    .wrap_vec();
    let path = ArtifactPath::try_from(artifact_path(field, PARAMETERS_TYPE))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

/// `typeof <E>__entity` for a named type, `ReadonlyArray<...>` for a list,
/// and `... | null` for a nullable type.
fn argument_type(variable_type: &VariableType, imports: &mut ModuleImports) -> TypeScriptType {
    match variable_type {
        VariableType::NonNull(non_null) => non_null_argument_type(non_null, imports),
        VariableType::Nullable(non_null) => TypeScriptType::Union(vec![
            non_null_argument_type(non_null, imports),
            TypeScriptType::Keyword(TypeScriptKeyword::Null),
        ]),
    }
}

fn non_null_argument_type(
    variable_type: &NonNullVariableType,
    imports: &mut ModuleImports,
) -> TypeScriptType {
    match variable_type {
        NonNullVariableType::Named(entity) => imports.entity_type(entity.dereference()),
        NonNullVariableType::List(inner) => {
            TypeScriptType::generic("ReadonlyArray", argument_type(inner, imports).wrap_vec())
        }
    }
}
