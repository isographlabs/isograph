use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use iso_calls::LoadableHash;
use iso_types::{IsoType, TypeParameterName};
use isograph_compiler::{
    ClientId, CompilationProfile, ExportOfPlugin, FieldOwner, HostLanguage, IsographDb,
    SelectableFunction, SelectableKey, field_function, field_type_parameters, opaque_entity_export,
    parent_type_parameters,
};
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::iso_type::typescript_entity_type;
use crate::module::TypeParam;
use crate::module::{Expression, Import, ImportClause, ImportKind, TypeScriptType};
use crate::names::{
    DISPOSABLE_TYPES, FieldArtifact, GeneratedModule, ITEM_CLEANUP_PAIR, PROPERTY_KEY,
    PluginModule, READONLY_ARRAY, RECORD, RESOLVER, RETURN_TYPE, RUNTIME, RecordPlanHash,
    constructed_field_name, entity_alias, field_type_name, loadable_import_name, read_name,
    record_plan_alias, resolver_alias,
};
use crate::project::{entity_export, field_export, source_from_artifact_folder};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext};

#[derive(Default)]
pub(crate) struct ResolvedImports {
    pub statements: Vec<Import>,
    pub names: ModuleImports,
}

#[derive(Default)]
pub(crate) struct ModuleImports {
    identifiers: BTreeMap<LocalName, Identifier>,
    occupied: BTreeMap<Identifier, usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LocalName {
    Import(ImportedName),
    Generated(&'static str),
    LocalType((usize, Option<PropertyName>)),
    Alias(EntityName),
    TypeParameter((TypeOwner, TypeParameterName)),
    UnusedParameter((SelectableKey, TypeParameterName)),
    /// The type that a file of a field exports, in that file.
    FieldType((SelectableKey, FieldArtifact)),
    ConstructedField(SelectableKey),
    Read(SelectableKey),
    /// The variable of the plan with this index among the variables of the
    /// file.
    RecordPlan(usize),
    /// The function that returns the plan with this index.
    GetRecordPlan(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypeOwner {
    Entity(EntityName),
    Field(SelectableKey),
    /// A `fn` of a literal, which belongs to no field.
    Loadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    RuntimeFunction(RuntimeFunctionName),
    /// `import type { ItemCleanupPair } from '@isograph/disposable-types'`
    ItemCleanupPair,
    Resolver(SelectableKey),
    /// The function of an added step.
    PluginFunction(ExportOfPlugin),
    ResolverType(SelectableKey),
    EntityType(EntityName),
    IsoTypeAlias(EntityName),
    /// The type that a file of a field exports.
    FieldType((SelectableKey, FieldArtifact)),
    Read(SelectableKey),
    Loadable(LoadableHash),
    /// `import record_plan__<hash> from '<path to record_plans/hash>'`
    RecordPlan(RecordPlanHash),
}

/// What a module exports for an opaque entity.
#[derive(Clone, Copy, Debug)]
pub(crate) enum EntityExport {
    /// The value of an `entity` literal. Its type is the type of the entity.
    Value,
    /// The type that a plugin defines.
    Type,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
#[strum(serialize_all = "camelCase")]
pub(crate) enum RuntimeFunctionName {
    Execute,
    ReadFields,
    ReadMatch,
    ReadRecord,
    ReturnData,
    SelectListMember,
    SelectMember,
    SelectVariant,
    WholeRecord,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
pub(crate) enum RuntimeTypeName {
    CheckedConstructedField,
    ConstructedOnRecord,
    DisposableIdentityWithInput,
    ConstructedField,
    Entity,
    IdentityWithInput,
    MatchesExactString,
    MatchesWhitespaceAndString,
    NestedPlan,
    #[strum(serialize = "nominal")]
    Nominal,
    ReadonlyCell,
    SelectionName,
    ValueIndex,
    VariableIndex,
}

impl LocalName {
    fn preferred(self) -> Result<Identifier, IdentifierError> {
        match self {
            Self::Generated(name) => name.parse::<Identifier>(),
            Self::LocalType((index, None)) => Identifier::try_from(format!("Type{index}")),
            Self::LocalType((index, Some(subject))) => {
                Identifier::try_from(format!("Type{index}__{}", subject.as_str()))
            }
            Self::Alias(name) | Self::Import(ImportedName::IsoTypeAlias(name)) => {
                type_identifier(name.lookup())
            }
            Self::TypeParameter((_, name)) => type_identifier(name.lookup()),
            Self::UnusedParameter((_, name)) => Identifier::try_from(format!("_{name}")),
            Self::FieldType((key, artifact))
            | Self::Import(ImportedName::FieldType((key, artifact))) => {
                Identifier::try_from(field_type_name(key, artifact))
            }
            Self::Read(key) | Self::Import(ImportedName::Read(key)) => {
                Identifier::try_from(read_name(key))
            }
            Self::ConstructedField(key) => Identifier::try_from(constructed_field_name(key)),
            Self::Import(ImportedName::RuntimeType(name)) => {
                name.to::<&str>().parse::<Identifier>()
            }
            Self::Import(ImportedName::RuntimeFunction(name)) => {
                name.to::<&str>().parse::<Identifier>()
            }
            Self::Import(ImportedName::ItemCleanupPair) => ITEM_CLEANUP_PAIR.parse::<Identifier>(),
            Self::Import(ImportedName::Resolver(key)) => Identifier::try_from(resolver_alias(key)),
            Self::Import(ImportedName::PluginFunction(function)) => {
                function.export.name().lookup().parse::<Identifier>()
            }
            Self::Import(ImportedName::ResolverType(_)) => RESOLVER.parse::<Identifier>(),
            Self::Import(ImportedName::EntityType(entity)) => {
                Identifier::try_from(entity_alias(entity))
            }
            Self::Import(ImportedName::Loadable(key)) => {
                Identifier::try_from(loadable_import_name(key))
            }
            Self::RecordPlan(index) => Identifier::try_from(format!("recordPlan{index}")),
            Self::GetRecordPlan(index) => Identifier::try_from(format!("getRecordPlan{index}")),
            Self::Import(ImportedName::RecordPlan(hash)) => {
                Identifier::try_from(record_plan_alias(hash))
            }
        }
    }
}

fn type_identifier(name: &str) -> Result<Identifier, IdentifierError> {
    match name {
        "any" | "unknown" | "never" | "number" | "bigint" | "boolean" | "string" | "symbol"
        | "object" | "undefined" | "infer" | "keyof" | "readonly" | "unique" | READONLY_ARRAY
        | RECORD | PROPERTY_KEY | RETURN_TYPE => Identifier::try_from(format!("${name}")),
        _ => Identifier::escape_reserved(name).map_err(IdentifierError::from),
    }
}

impl ModuleImports {
    pub(crate) fn identifier(&mut self, name: LocalName) -> Result<Identifier, IdentifierError> {
        // The alias body registers each parameter it uses before the list
        // of binders receives fallback names for the unused parameters.
        let (key, prefix) = if let LocalName::UnusedParameter((field, parameter)) = name {
            (
                LocalName::TypeParameter((TypeOwner::Field(field), parameter)),
                "_",
            )
        } else {
            (name, "")
        };
        let slot = match self.identifiers.entry(key) {
            Entry::Occupied(binding) => return binding.get().dereference().wrap_ok(),
            Entry::Vacant(slot) => slot,
        };
        let preferred = name.preferred()?;
        let mut candidate = preferred;
        loop {
            if let Entry::Vacant(entry) = self.occupied.entry(candidate) {
                entry.insert(0);
                slot.insert(candidate);
                return candidate.wrap_ok();
            }
            let suffix = self.occupied.entry(preferred).or_default();
            *suffix += 1;
            candidate = if suffix.dereference() == 1 {
                Identifier::try_from(format!("{prefix}${}", preferred.as_str()))?
            } else {
                Identifier::try_from(format!("{prefix}${suffix}${}", preferred.as_str()))?
            };
        }
    }

    pub(crate) fn type_entities(&self) -> impl Iterator<Item = (&'static str, EntityName)> {
        self.identifiers.iter().filter_map(|(&name, local)| {
            let entity = match name {
                LocalName::Alias(entity)
                | LocalName::Import(
                    ImportedName::EntityType(entity) | ImportedName::IsoTypeAlias(entity),
                ) => entity,
                LocalName::Import(
                    ImportedName::Read(field) | ImportedName::FieldType((field, _)),
                ) => match field.entity() {
                    FieldOwner::Entity(entity) => entity,
                    FieldOwner::EveryType => return None,
                },
                _ => return None,
            };
            (local.as_str(), entity).wrap_some()
        })
    }

    pub(crate) fn runtime_type_identifier(
        &mut self,
        name: RuntimeTypeName,
    ) -> Result<Identifier, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::RuntimeType(name)))
    }

    /// The identifier of the function of `field`.
    pub(crate) fn resolver(&mut self, field: SelectableKey) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::Resolver(field)))
            .map(Expression::Identifier)
    }

    pub(crate) fn plugin_function(
        &mut self,
        function: ExportOfPlugin,
    ) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::PluginFunction(function)))
            .map(Expression::Identifier)
    }

    /// The identifier of the default export of the record plan `hash`.
    pub(crate) fn record_plan(
        &mut self,
        hash: RecordPlanHash,
    ) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::RecordPlan(hash)))
            .map(Expression::Identifier)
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

    pub(crate) fn runtime_function(
        &mut self,
        name: RuntimeFunctionName,
    ) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::RuntimeFunction(name)))
            .map(Expression::Identifier)
    }

    /// `ItemCleanupPair<item>`
    pub(crate) fn item_cleanup_pair(
        &mut self,
        item: TypeScriptType,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = self.identifier(LocalName::Import(ImportedName::ItemCleanupPair))?;
        TypeScriptType::generic(name, item.wrap_vec()).wrap_ok()
    }

    /// The type that the file `artifact` of `field` exports.
    pub(crate) fn field_type(
        &mut self,
        field: SelectableKey,
        artifact: FieldArtifact,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = LocalName::Import(ImportedName::FieldType((field, artifact)));
        TypeScriptType::generic(self.identifier(name)?, args).wrap_ok()
    }

    /// `typeof <name>`, where `<name>` is the default export of the
    /// `loadable.ts` of `loadable`, imported as a type.
    pub(crate) fn loadable_type(
        &mut self,
        loadable: LoadableHash,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = self.identifier(LocalName::Import(ImportedName::Loadable(loadable)))?;
        TypeScriptType::typeof_query(name, Vec::new(), Vec::new()).wrap_ok()
    }

    pub(crate) fn iso_type(
        &mut self,
        owner: TypeOwner,
        target: &IsoType,
    ) -> Result<TypeScriptType, IdentifierError> {
        match target {
            IsoType::Parameter(name) => self
                .identifier(LocalName::TypeParameter((owner, name.dereference())))
                .map(TypeScriptType::reference),
            IsoType::Entity(entity) => typescript_entity_type(entity, owner, self),
        }
    }

    pub(crate) fn type_arguments(
        &mut self,
        owner: TypeOwner,
        args: &[IsoType],
    ) -> Result<Vec<TypeScriptType>, IdentifierError> {
        args.iter().map(|arg| self.iso_type(owner, arg)).collect()
    }

    pub(crate) fn field_parameters<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> DiagnosticResult<Vec<TypeParam>> {
        self.field_parameters_with(db, client, field, |name| {
            LocalName::TypeParameter((TypeOwner::Field(field), name))
        })
    }

    pub(crate) fn alias_parameters<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> DiagnosticResult<Vec<TypeParam>> {
        self.field_parameters_with(db, client, field, |name| {
            LocalName::UnusedParameter((field, name))
        })
    }

    fn field_parameters_with<TProfile: CompilationProfile>(
        &mut self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
        local: impl Fn(TypeParameterName) -> LocalName,
    ) -> DiagnosticResult<Vec<TypeParam>> {
        let parent = parent_type_parameters(db, client, field).clone_err()?;
        let own = field_type_parameters(db, client, field).clone_err()?;
        parent
            .iter()
            .chain(own.iter())
            .map(|name| {
                self.identifier(local(name.dereference()))
                    .map(TypeParam::unconstrained)
                    .map_err(Diagnostic::from)
            })
            .collect()
    }

    pub(crate) fn iso_type_alias(
        &mut self,
        entity: EntityName,
    ) -> Result<Identifier, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::IsoTypeAlias(entity)))
    }

    /// `<E>__entity`, or `typeof <E>__entity` for a value, where `<E>__entity`
    /// is the export for `entity`, imported as a type.
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        export: EntityExport,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = self.identifier(LocalName::Import(ImportedName::EntityType(entity)))?;
        match export {
            EntityExport::Value => TypeScriptType::typeof_query(name, Vec::new(), args),
            EntityExport::Type => TypeScriptType::reference(name),
        }
        .wrap_ok()
    }

    /// `typeof resolver`, where `resolver` is the function of `field`, imported
    /// as a type.
    pub(crate) fn resolver_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = self.identifier(LocalName::Import(ImportedName::ResolverType(field)))?;
        TypeScriptType::typeof_query(name, Vec::new(), Vec::new()).wrap_ok()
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
        importer: GeneratedModule,
    ) -> DiagnosticResult<ResolvedImports>
    where
        TProfile::HostLanguage:
            HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
    {
        let statements = self
            .identifiers
            .iter()
            .filter_map(|(&name, &local)| match name {
                LocalName::Import(import) => {
                    imported_binding(db, client, importer, import, local).wrap_some()
                }
                _ => None,
            })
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
            .collect();
        ResolvedImports {
            statements,
            names: self,
        }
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
    importer: GeneratedModule,
    name: ImportedName,
    local: Identifier,
) -> DiagnosticResult<ImportedBinding>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let artifact = |key: SelectableKey, artifact: FieldArtifact| {
        relative_module(importer, GeneratedModule::of_field(key, artifact))
    };
    let named_type = |from: ImportedModule, specifier: ImportSpecifier| ImportedBinding {
        from,
        kind: ImportKind::Type,
        binding: Binding::Named(specifier),
    };
    match name {
        ImportedName::RuntimeType(name) => named_type(
            ImportedModule::Package(RUNTIME),
            ImportSpecifier::renamed(name.to::<&str>(), local),
        ),
        ImportedName::RuntimeFunction(name) => ImportedBinding {
            from: ImportedModule::Package(RUNTIME),
            kind: ImportKind::Value,
            binding: Binding::Named(ImportSpecifier::renamed(name.to::<&str>(), local)),
        },
        ImportedName::ItemCleanupPair => named_type(
            ImportedModule::Package(DISPOSABLE_TYPES),
            ImportSpecifier::renamed(ITEM_CLEANUP_PAIR, local),
        ),
        ImportedName::Resolver(key) => {
            let (from, name) = field_function_export(db, client, importer, key)?;
            ImportedBinding {
                from,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(name, local)),
            }
        }
        ImportedName::PluginFunction(function) => {
            let (from, name) = plugin_export(importer, function);
            ImportedBinding {
                from,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(name, local)),
            }
        }
        ImportedName::ResolverType(key) => {
            let (from, name) = field_function_export(db, client, importer, key)?;
            named_type(from, ImportSpecifier::renamed(name, local))
        }
        ImportedName::EntityType(entity) => {
            let (from, name) = if let Some(export) = opaque_entity_export(db, client, entity) {
                plugin_export(importer, export.dereference())
            } else {
                let export = entity_export(db, client, entity).clone_err()?;
                let from = source_module(db, importer, export.path)?;
                (from, export.name.lookup())
            };
            named_type(from, ImportSpecifier::renamed(name, local))
        }
        ImportedName::IsoTypeAlias(entity) => named_type(
            relative_module(importer, GeneratedModule::Types),
            ImportSpecifier::renamed(entity.lookup(), local),
        ),
        ImportedName::FieldType((key, file)) => named_type(
            artifact(key, file),
            ImportSpecifier::renamed(field_type_name(key, file).as_str(), local),
        ),
        ImportedName::Read(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::renamed(read_name(key).as_str(), local),
        ),
        ImportedName::Loadable(key) => ImportedBinding {
            from: relative_module(importer, GeneratedModule::Loadables(key)),
            kind: ImportKind::Type,
            binding: Binding::Default(local),
        },
        ImportedName::RecordPlan(hash) => ImportedBinding {
            from: relative_module(importer, GeneratedModule::RecordPlans(hash)),
            kind: ImportKind::Value,
            binding: Binding::Default(local),
        },
    }
    .wrap_ok()
}

/// The module and the name of the function of `field`.
fn field_function_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: GeneratedModule,
    field: SelectableKey,
) -> DiagnosticResult<(ImportedModule, &'static str)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    if let SelectableFunction::Plugin(export) = field_function(db, client, field).clone_err()? {
        return plugin_export(importer, export.dereference()).wrap_ok();
    }
    let export = field_export(db, client, field).clone_err()?;
    (
        source_module(db, importer, export.path)?,
        export.name.lookup(),
    )
        .wrap_ok()
}

fn plugin_export(
    importer: GeneratedModule,
    ExportOfPlugin { plugin, export }: ExportOfPlugin,
) -> (ImportedModule, &'static str) {
    let module = GeneratedModule::Plugins(PluginModule {
        plugin,
        file: export.file(),
    });
    (relative_module(importer, module), export.name().lookup())
}

fn relative_module(importer: GeneratedModule, target: GeneratedModule) -> ImportedModule {
    module_at(importer, target.path_without_extension().as_str())
}

/// `target` is a path from the artifact folder. A module in the folder of
/// `importer` gets the specifier `./<file>`. Any other module gets one `..` for
/// each folder between the artifact folder and `importer`, followed by
/// `target`.
fn module_at(importer: GeneratedModule, target: &str) -> ImportedModule {
    let importer = importer.path_without_extension();
    let importer_folder = importer.rsplit_once('/').map(|(folder, _)| folder);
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
    importer: GeneratedModule,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<ImportedModule> {
    module_at(
        importer,
        source_from_artifact_folder(db, path).clone_err()?.as_str(),
    )
    .wrap_ok()
}
