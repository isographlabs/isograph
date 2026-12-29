use crate::identifier::PropertyName;
use crate::imports::{LocalName, ModuleImports};
use crate::iso_type::typescript_parameters;
use crate::module::{TypeAlias, TypeScriptItem, TypeScriptModule};
use crate::names::{FieldArtifact, GeneratedModule};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};
use common_lang_types::DiagnosticResult;
use intern::Lookup;
use isograph_compiler::{
    ArgumentDefinition, ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableKey, field_argument_definitions, field_argument_names, field_parameter_signatures,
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
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    if field_argument_names(db, client, field)
        .clone_err()?
        .is_empty()
    {
        return None.wrap_ok();
    }
    let definitions = field_argument_definitions(db, client, field).clone_err()?;
    printed(parameters_type_module(
        db,
        client,
        field,
        definitions.as_slice(),
    )?)?
    .wrap_some()
    .wrap_ok()
}

/// The module `parameters_type.ts` of a field exports the type of the object
/// that the field's function receives as `parameters`.
fn parameters_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    definitions: &[ArgumentDefinition],
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let mut imports = ModuleImports::default();
    let signatures = field_parameter_signatures(db, client, field);
    let parameters =
        definitions
            .iter()
            .zip(signatures.iter().flatten())
            .map(|(definition, signature)| {
                let name = definition.name.lookup().parse::<PropertyName>()?;
                (name, signature.description, definition.type_.clone_err()?).wrap_ok()
            });
    let name = imports.identifier(LocalName::FieldType((field, FieldArtifact::ParametersType)))?;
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
