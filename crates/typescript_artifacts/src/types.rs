use common_lang_types::{Diagnostic, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, entity_host_shape,
    entity_names,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::built_in::TypeScriptForm;
use crate::imports::ModuleImports;
use crate::iso_type::{form, iso_type_alias};
use crate::module::TypeScriptModule;
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let items = entity_names(db, client)
        .iter()
        .copied()
        .filter(|name| form(name.dereference()) == TypeScriptForm::Alias)
        .map(|name| {
            let entity = entity_host_shape(db, client, name)
                .map_err(|error| Diagnostic::new(error.to_string(), None))?;
            iso_type_alias(name, entity, &mut imports).map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let path = ArtifactPath::try_from("types.ts".to_owned())?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    })
}
