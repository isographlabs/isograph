use crate::identifier::Identifier;
use crate::imports::{LocalName, ModuleImports};
use crate::iso_type::typescript_parameters;
use crate::module::{TypeAlias, TypeScriptItem, TypeScriptModule};
use crate::names::{FieldArtifact, GeneratedModule};
use crate::{NpmPackage, TypeScriptLiteralContext, printed};
use common_lang_types::DiagnosticResult;
use intern::Lookup;
use isograph_compiler::{
    ArgumentDefinition, ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableKey, field_argument_definitions,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

/// `None` when the field declares no argument.
#[memo(raw)]
pub(crate) fn parameters_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<(ArtifactPath, String)>>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, PluginLibrary = NpmPackage>,
{
    let definitions = field_argument_definitions(db, client, field).clone_err()?;
    if definitions.is_empty() {
        return None.wrap_ok();
    }
    printed(parameters_type_module(
        db,
        client,
        field,
        definitions.as_slice(),
    )?)?
    .wrap_some()
    .wrap_ok()
}

/// The module `parameters_type.ts` of a field exports the tuple type of
/// the arguments that the field's function receives as `parameters`.
fn parameters_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    definitions: &[ArgumentDefinition],
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, PluginLibrary = NpmPackage>,
{
    let mut imports = ModuleImports::default();
    let parameters = definitions.iter().map(|definition| {
        let label = Identifier::escape_reserved(definition.name.lookup())?;
        (label, definition.type_.clone_err()?).wrap_ok()
    });
    let name = imports.identifier(LocalName::ParametersType(field))?;
    let aliased = typescript_parameters(field, parameters, &mut imports)?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params: imports.alias_parameters(db, client, field)?,
        name,
        aliased,
    })
    .wrap_vec();
    let file = GeneratedModule::of_field(field, FieldArtifact::ParametersType);
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}
