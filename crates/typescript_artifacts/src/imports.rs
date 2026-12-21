use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsoSyntax, IsographDb, SelectableKey,
    ValidationError, unsupported_entity_reference,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::built_in::{TypeScriptForm, typescript_form};
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::module::{Expression, Import, ImportClause, ImportKind, TypeScriptType};
use crate::names::{
    DISPOSABLE_TYPES, EXECUTE_ENTRYPOINT, EXECUTION_PLAN, EntrypointArtifact, FieldArtifact,
    ITEM_CLEANUP_PAIR, RESOLVER, RUNTIME, RecordPlanFile, artifact_module, constructed_field_name,
    entity_alias, entrypoint_artifact_module, entrypoint_import_name, output_type_name,
    param_type_name, parameters_type_name, record_plan_alias, record_plan_module_path,
    resolver_alias,
};
use crate::project::{entity_export, field_export, source_from_artifact_folder};

#[derive(Default)]
pub(crate) struct ModuleImports(BTreeSet<ImportedName>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    /// `import { executeEntrypoint } from '@isograph/runtime'`
    ExecuteEntrypoint,
    /// `import type { ItemCleanupPair } from '@isograph/disposable-types'`
    ItemCleanupPair,
    Resolver(SelectableKey),
    ResolverType(SelectableKey),
    EntityType(EntityName),
    OutputType(SelectableKey),
    ConstructedField(SelectableKey),
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    ExecutionPlan(SelectableKey),
    Entrypoint(SelectableKey),
    /// `import <E>__record_plan__<hash> from '<path to E/record_plans/hash>'`
    RecordPlan(RecordPlanFile),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
pub(crate) enum RuntimeTypeName {
    ArgumentMismatch,
    CheckedArguments,
    CheckedConstructedField,
    ConstructedOnRecord,
    DisposableIdentityWithInput,
    DisposableIdentityWithInputTo,
    Entity,
    ExecutionPlan,
    IdentityWithInput,
    IdentityWithInputTo,
    MatchesWhitespaceAndString,
    NestedPlan,
    #[strum(serialize = "nominal")]
    Nominal,
    SelectionName,
}

impl ModuleImports {
    pub(crate) fn nominal(&mut self) -> Result<Identifier, IdentifierError> {
        self.runtime_type_identifier(RuntimeTypeName::Nominal)
    }

    pub(crate) fn runtime_type_identifier(
        &mut self,
        name: RuntimeTypeName,
    ) -> Result<Identifier, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        Identifier::try_from(name.to::<&str>())
    }

    /// The identifier of the function of `field`.
    pub(crate) fn resolver(&mut self, field: SelectableKey) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::Resolver(field));
        resolver_alias(field).map(Expression::Identifier)
    }

    /// The identifier of the default export of `file`.
    pub(crate) fn record_plan(
        &mut self,
        file: RecordPlanFile,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::RecordPlan(file));
        record_plan_alias(file).map(Expression::Identifier)
    }

    /// The reference to the type `name` that `@isograph/runtime` exports.
    pub(crate) fn runtime_type(
        &mut self,
        name: RuntimeTypeName,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.runtime_type_identifier(name)
            .map(TypeScriptType::reference)
    }

    /// `name<args>`, where `name` is a type that `@isograph/runtime` exports.
    pub(crate) fn generic_runtime_type(
        &mut self,
        name: RuntimeTypeName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        TypeScriptType::generic(self.runtime_type_identifier(name)?, args).wrap_ok()
    }

    /// The identifier of the default export of the `execution_plan.ts` of
    /// `entrypoint`.
    pub(crate) fn execution_plan(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecutionPlan(entrypoint));
        Identifier::try_from(EXECUTION_PLAN).map(Expression::Identifier)
    }

    /// The identifier of `executeEntrypoint` from `@isograph/runtime`.
    pub(crate) fn execute_entrypoint(&mut self) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecuteEntrypoint);
        Identifier::try_from(EXECUTE_ENTRYPOINT).map(Expression::Identifier)
    }

    /// `ItemCleanupPair<item>`
    pub(crate) fn item_cleanup_pair(
        &mut self,
        item: TypeScriptType,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ItemCleanupPair);
        TypeScriptType::generic(Identifier::try_from(ITEM_CLEANUP_PAIR)?, item.wrap_vec()).wrap_ok()
    }

    /// The type that the `param_type.ts` of `field` exports.
    pub(crate) fn param_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParamType(field));
        param_type_name(field).map(TypeScriptType::reference)
    }

    /// The type that the `parameters_type.ts` of `field` exports.
    pub(crate) fn parameters_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParametersType(field));
        parameters_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <name>`, where `<name>` is the default export of the
    /// `entrypoint.ts` of `entrypoint`, imported as a type.
    pub(crate) fn entrypoint_type(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::Entrypoint(entrypoint));
        TypeScriptType::typeof_query(entrypoint_import_name(entrypoint)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    pub(crate) fn bare_entity_type<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> DiagnosticResult<TypeScriptType> {
        if unsupported_entity_reference(db, client, entity).is_some() {
            return Diagnostic::new(
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference).to_string(),
                None,
            )
            .wrap_err();
        }
        self.entity_type(entity, Vec::new())
            .map_err(Diagnostic::from)
    }

    /// `typeof <E>__entity`, where `<E>__entity` is the exported const of
    /// `entity`, imported as a type.
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        if let Some(TypeScriptForm::Primitive(primitive)) =
            iso_types::built_in(entity).map(typescript_form)
        {
            return TypeScriptType::Keyword(primitive.keyword()).wrap_ok();
        }
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }

    /// The type that the `output_type.ts` of `field` exports.
    pub(crate) fn output_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::OutputType(field));
        output_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <E>__<f>__constructed_field.<function><args>`
    pub(crate) fn constructed_field_function(
        &mut self,
        field: SelectableKey,
        function: &str,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ConstructedField(field));
        TypeScriptType::typeof_query(
            constructed_field_name(field)?,
            PropertyName::try_from(function)?.wrap_vec(),
            args,
        )
        .wrap_ok()
    }

    /// `typeof resolver`, where `resolver` is the function of `field`, imported
    /// as a type.
    pub(crate) fn resolver_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ResolverType(field));
        TypeScriptType::typeof_query(Identifier::try_from(RESOLVER)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// Statements from packages come first and statements from relative modules
    /// after, and each group is in byte order of the specifier. For one
    /// specifier, `import type` comes before `import`, a default import comes
    /// before the named imports, and the named imports are in byte order of
    /// their local names.
    pub(crate) fn statements<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        importer: &ArtifactPath,
    ) -> DiagnosticResult<Vec<Import>>
    where
        TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
    {
        self.0
            .into_iter()
            .map(|name| imported_binding(db, client, importer, name))
            .try_fold(
                BTreeMap::<(ImportedModule, ImportKind), Bindings>::new(),
                |mut statements, imported| {
                    let imported = imported?;
                    let bindings = statements
                        .entry((imported.from, imported.kind))
                        .or_default();
                    match imported.binding {
                        Binding::Default(local) => {
                            bindings.defaults.insert(local);
                        }
                        Binding::Named(specifier) => {
                            bindings.named.insert(specifier.local, specifier.imported);
                        }
                    }
                    statements.wrap_ok::<Diagnostic>()
                },
            )?
            .into_iter()
            .flat_map(|((from, kind), bindings)| {
                let from = match from {
                    ImportedModule::Package(package) => package.to_owned(),
                    ImportedModule::Relative(specifier) => specifier,
                };
                let named = if bindings.named.is_empty() {
                    None
                } else {
                    ImportClause::Named(bindings.named).wrap_some()
                };
                bindings
                    .defaults
                    .into_iter()
                    .map(ImportClause::Default)
                    .chain(named)
                    .map(move |clause| Import {
                        kind,
                        clause,
                        from: from.clone(),
                    })
            })
            .collect::<Vec<_>>()
            .wrap_ok()
    }
}

/// The derived `Ord` orders import statements. Packages come before relative
/// modules, and the specifiers of one variant are in byte order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedModule {
    Package(&'static str),
    Relative(String),
}

struct ImportedBinding {
    from: ImportedModule,
    kind: ImportKind,
    binding: Binding,
}

enum Binding {
    /// `import <local> from`
    Default(Identifier),
    /// `import { <specifier> } from`
    Named(ImportSpecifier),
}

/// `<imported> as <local>`. `imported` is an export name of the module.
struct ImportSpecifier {
    imported: String,
    local: Identifier,
}

impl ImportSpecifier {
    fn plain(local: Identifier) -> Self {
        ImportSpecifier {
            imported: local.as_str().to_owned(),
            local,
        }
    }

    fn renamed(imported: &str, local: Identifier) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local,
        }
    }
}

/// A key of `named` is the local name of a specifier, and its value is the
/// imported name.
#[derive(Default)]
struct Bindings {
    defaults: BTreeSet<Identifier>,
    named: BTreeMap<Identifier, String>,
}

fn imported_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    name: ImportedName,
) -> DiagnosticResult<ImportedBinding>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let artifact = |key: SelectableKey, artifact: FieldArtifact| {
        relative_module(importer, artifact_module(key, artifact).as_str())
    };
    let entrypoint_artifact = |key: SelectableKey, artifact: EntrypointArtifact| {
        relative_module(importer, entrypoint_artifact_module(key, artifact).as_str())
    };
    let named_type = |from: ImportedModule, specifier: ImportSpecifier| ImportedBinding {
        from,
        kind: ImportKind::Type,
        binding: Binding::Named(specifier),
    };
    match name {
        ImportedName::RuntimeType(name) => named_type(
            ImportedModule::Package(RUNTIME),
            ImportSpecifier::plain(Identifier::try_from(name.to::<&str>())?),
        ),
        ImportedName::ExecuteEntrypoint => ImportedBinding {
            from: ImportedModule::Package(RUNTIME),
            kind: ImportKind::Value,
            binding: Binding::Named(ImportSpecifier::plain(Identifier::try_from(
                EXECUTE_ENTRYPOINT,
            )?)),
        },
        ImportedName::ItemCleanupPair => named_type(
            ImportedModule::Package(DISPOSABLE_TYPES),
            ImportSpecifier::plain(Identifier::try_from(ITEM_CLEANUP_PAIR)?),
        ),
        ImportedName::Resolver(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(
                    export.name.lookup(),
                    resolver_alias(key)?,
                )),
            }
        }
        ImportedName::ResolverType(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), Identifier::try_from(RESOLVER)?),
            )
        }
        ImportedName::EntityType(entity) => {
            let export = entity_export(db, client, entity).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), entity_alias(entity)?),
            )
        }
        ImportedName::OutputType(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(output_type_name(key)?),
        ),
        ImportedName::ConstructedField(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(constructed_field_name(key)?),
        ),
        ImportedName::ParamType(key) => named_type(
            artifact(key, FieldArtifact::ParamType),
            ImportSpecifier::plain(param_type_name(key)?),
        ),
        ImportedName::ParametersType(key) => named_type(
            artifact(key, FieldArtifact::ParametersType),
            ImportSpecifier::plain(parameters_type_name(key)?),
        ),
        ImportedName::ExecutionPlan(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::ExecutionPlan),
            kind: ImportKind::Value,
            binding: Binding::Default(Identifier::try_from(EXECUTION_PLAN)?),
        },
        ImportedName::Entrypoint(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::Entrypoint),
            kind: ImportKind::Type,
            binding: Binding::Default(entrypoint_import_name(key)?),
        },
        ImportedName::RecordPlan(file) => ImportedBinding {
            from: relative_module(importer, record_plan_module_path(file).as_str()),
            kind: ImportKind::Value,
            binding: Binding::Default(record_plan_alias(file)?),
        },
    }
    .wrap_ok()
}

/// `target` is a path from the artifact folder, without an extension. A module
/// in the folder of `importer` gets the specifier `./<file>`. Any other module
/// gets one `..` for each folder between the artifact folder and `importer`,
/// followed by `target`.
fn relative_module(importer: &ArtifactPath, target: &str) -> ImportedModule {
    let importer_folder = importer.as_str().rsplit_once('/').map(|(folder, _)| folder);
    let from_importer = match target.rsplit_once('/') {
        Some((folder, file)) if importer_folder == folder.wrap_some() => file.to_owned(),
        Some(_) | None => importer_folder
            .into_iter()
            .flat_map(|folder| folder.split('/'))
            .map(|_| "..")
            .chain(std::iter::once(target))
            .collect::<Vec<_>>()
            .join("/"),
    };
    ImportedModule::Relative(if from_importer.starts_with("../") {
        from_importer
    } else {
        format!("./{from_importer}")
    })
}

fn source_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    importer: &ArtifactPath,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<ImportedModule> {
    relative_module(
        importer,
        source_from_artifact_folder(db, path).clone_err()?.as_str(),
    )
    .wrap_ok()
}
