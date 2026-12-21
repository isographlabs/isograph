use common_lang_types::DiagnosticResult;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, entity_host_validity,
    entity_names, entity_shape,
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
        .filter_map(|name| {
            entity_host_validity(db, client, name).as_ref().ok()?;
            let entity = entity_shape(db, client, name).ok()?;
            iso_type_alias(name, entity, &mut imports).wrap_some()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let path = ArtifactPath::try_from("types.ts".to_owned())?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    })
}
