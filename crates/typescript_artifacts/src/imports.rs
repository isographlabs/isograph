use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use iso_calls::LoadableHash;
use iso_types::{IsoType, TypeParameterName};
use isograph_compiler::{
    ClientId, CompilationProfile, FieldOwner, HostLanguage, IsographDb, SelectableKey,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::iso_type::typescript_type;
use crate::module::TypeParam;
use crate::module::{Expression, Import, ImportClause, ImportKind, TypeScriptType};
use crate::names::{
    DISPOSABLE_TYPES, ERROR, FieldArtifact, GeneratedModule, ITEM_CLEANUP_PAIR, OBJECT,
    PROPERTY_KEY, READONLY_ARRAY, RECORD, RESOLVER, RETURN_TYPE, RUNTIME, RecordPlanHash,
    constructed_field_name, entity_alias, equal_function_name, equal_parameter_name,
    loadable_import_name, output_type_name, param_type_name, parameters_type_name, read_name,
    record_plan_alias, resolver_alias,
};
use crate::project::{entity_export, field_export, source_from_artifact_folder};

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
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    OutputType(SelectableKey),
    ConstructedField(SelectableKey),
    Read(SelectableKey),
    EqualFunction(EntityName),
    EqualParameter((TypeOwner, TypeParameterName)),
    UnusedEqualParameter((TypeOwner, TypeParameterName)),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypeOwner {
    Entity(EntityName),
    Field(SelectableKey),
    /// The function of `equal.ts` for this entity.
    Comparison(EntityName),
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
    ResolverType(SelectableKey),
    EntityType(EntityName),
    EntityValue(EntityName),
    EqualFunction(EntityName),
    IsoTypeAlias(EntityName),
    OutputType(SelectableKey),
    Read(SelectableKey),
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    Loadable(LoadableHash),
    /// `import record_plan__<hash> from '<path to record_plans/hash>'`
    RecordPlan(RecordPlanHash),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
#[strum(serialize_all = "camelCase")]
pub(crate) enum RuntimeFunctionName {
    EqualArray,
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
    DataCell,
    Entity,
    Environment,
    Equal,
    GenericEntity,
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
            Self::ParamType(key) | Self::Import(ImportedName::ParamType(key)) => {
                Identifier::try_from(param_type_name(key))
            }
            Self::ParametersType(key) | Self::Import(ImportedName::ParametersType(key)) => {
                Identifier::try_from(parameters_type_name(key))
            }
            Self::OutputType(key) | Self::Import(ImportedName::OutputType(key)) => {
                Identifier::try_from(output_type_name(key))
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
            Self::Import(ImportedName::ResolverType(_)) => RESOLVER.parse::<Identifier>(),
            Self::EqualFunction(entity) | Self::Import(ImportedName::EqualFunction(entity)) => {
                Identifier::try_from(equal_function_name(entity))
            }
            Self::EqualParameter((_, name)) => Identifier::try_from(equal_parameter_name(name)),
            Self::UnusedEqualParameter((_, name)) => {
                Identifier::try_from(format!("_{}", equal_parameter_name(name)))
            }
            Self::Import(ImportedName::EntityType(entity) | ImportedName::EntityValue(entity)) => {
                Identifier::try_from(entity_alias(entity))
            }
            Self::Import(ImportedName::Loadable(key)) => {
                Identifier::try_from(loadable_import_name(key))
            }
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
        | RECORD | PROPERTY_KEY | RETURN_TYPE | ERROR | OBJECT => {
            Identifier::try_from(format!("${name}"))
        }
        _ => Identifier::escape_reserved(name).map_err(IdentifierError::from),
    }
}

impl ModuleImports {
    pub(crate) fn identifier(&mut self, name: LocalName) -> Result<Identifier, IdentifierError> {
        // The body of an alias or a function registers each parameter it uses
        // before the list of binders receives fallback names for the unused
        // parameters.
        let (key, prefix) = match name {
            LocalName::UnusedParameter((field, parameter)) => (
                LocalName::TypeParameter((TypeOwner::Field(field), parameter)),
                "_",
            ),
            LocalName::UnusedEqualParameter(parameter) => {
                (LocalName::EqualParameter(parameter), "_")
            }
            name => (name, ""),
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
                    ImportedName::Read(field)
                    | ImportedName::OutputType(field)
                    | ImportedName::ParamType(field)
                    | ImportedName::ParametersType(field),
                ) => match field.entity() {
                    FieldOwner::Entity(entity) => entity,
                    FieldOwner::EveryType => return None,
                },
                _ => return None,
            };
            (local.as_str(), entity).wrap_some()
        })
    }

    pub(crate) fn nominal(&mut self) -> Result<Identifier, IdentifierError> {
        self.runtime_type_identifier(RuntimeTypeName::Nominal)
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

    /// The identifier of the default export of the record plan `hash`.
    pub(crate) fn record_plan(
        &mut self,
        hash: RecordPlanHash,
    ) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::RecordPlan(hash)))
            .map(Expression::Identifier)
    }

    /// The identifier of the function of `entity` in `equal.ts`.
    pub(crate) fn equal_function(
        &mut self,
        owner: TypeOwner,
        entity: EntityName,
    ) -> Result<Expression, IdentifierError> {
        let name = match owner {
            TypeOwner::Comparison(_) => LocalName::EqualFunction(entity),
            TypeOwner::Entity(_) | TypeOwner::Field(_) | TypeOwner::Loadable => {
                LocalName::Import(ImportedName::EqualFunction(entity))
            }
        };
        self.identifier(name).map(Expression::Identifier)
    }

    /// The identifier of the exported value of `entity`.
    pub(crate) fn entity_value(
        &mut self,
        entity: EntityName,
    ) -> Result<Expression, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::EntityValue(entity)))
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

    /// The type that the `param_type.ts` of `field` exports.
    pub(crate) fn param_type(
        &mut self,
        field: SelectableKey,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::ParamType(field)))
            .map(|name| TypeScriptType::generic(name, args))
    }

    /// The type that the `parameters_type.ts` of `field` exports.
    pub(crate) fn parameters_type(
        &mut self,
        field: SelectableKey,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::ParametersType(field)))
            .map(|name| TypeScriptType::generic(name, args))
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
        typescript_type(target, owner, self)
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
        let parameters = isograph_compiler::field_type_parameters(db, client, field).clone_err()?;
        parameters
            .parent
            .iter()
            .chain(parameters.own.iter())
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

    /// `typeof <E>__entity`, where `<E>__entity` is the exported value of
    /// `entity`, imported as a type.
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        let name = self.identifier(LocalName::Import(ImportedName::EntityType(entity)))?;
        TypeScriptType::typeof_query(name, Vec::new(), args).wrap_ok()
    }

    /// The type that the `output_type.ts` of `field` exports.
    pub(crate) fn output_type(
        &mut self,
        field: SelectableKey,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.identifier(LocalName::Import(ImportedName::OutputType(field)))
            .map(|name| TypeScriptType::generic(name, args))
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
        TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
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
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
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
            let export = field_export(db, client, key).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(export.name.lookup(), local)),
            }
        }
        ImportedName::ResolverType(key) => {
            let export = field_export(db, client, key).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), local),
            )
        }
        ImportedName::EntityType(entity) => {
            let export = entity_export(db, client, entity).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), local),
            )
        }
        ImportedName::EntityValue(entity) => {
            let export = entity_export(db, client, entity).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(export.name.lookup(), local)),
            }
        }
        ImportedName::EqualFunction(entity) => ImportedBinding {
            from: relative_module(importer, GeneratedModule::Equal),
            kind: ImportKind::Value,
            binding: Binding::Named(ImportSpecifier::renamed(
                equal_function_name(entity).as_str(),
                local,
            )),
        },
        ImportedName::IsoTypeAlias(entity) => named_type(
            relative_module(importer, GeneratedModule::Types),
            ImportSpecifier::renamed(entity.lookup(), local),
        ),
        ImportedName::OutputType(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::renamed(output_type_name(key).as_str(), local),
        ),
        ImportedName::Read(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::renamed(read_name(key).as_str(), local),
        ),
        ImportedName::ParamType(key) => named_type(
            artifact(key, FieldArtifact::ParamType),
            ImportSpecifier::renamed(param_type_name(key).as_str(), local),
        ),
        ImportedName::ParametersType(key) => named_type(
            artifact(key, FieldArtifact::ParametersType),
            ImportSpecifier::renamed(parameters_type_name(key).as_str(), local),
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
