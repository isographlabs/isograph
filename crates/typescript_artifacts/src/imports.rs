use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{Declarations, IsoType};
use iso_types_typescript::{
    TypeScriptKeyword as ConvertedKeyword, TypeScriptType as ConvertedType, typescript_type,
};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::module::{
    Expression, FunctionType, Import, ImportClause, ImportKind, MemberKey, ObjectMember,
    TypeScriptKeyword, TypeScriptType, TypedName,
};
use crate::names::{
    DISPOSABLE_TYPES, EXECUTE_ENTRYPOINT, EXECUTION_PLAN, EntrypointArtifact, EntrypointFolder,
    FieldArtifact, ITEM_CLEANUP_PAIR, NOMINAL, READONLY_ARRAY, RESOLVER, RETURN_TYPE, RUNTIME,
    RecordPlanFile, TYPES, VALUE, artifact_module, entity_alias, entrypoint_artifact_module,
    entrypoint_import_name, no_selection_set_name, output_type_name, param_type_name,
    parameters_type_name, read_name, record_plan_alias, record_plan_module_path, resolver_alias,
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
    Read(SelectableKey),
    NoSelectionSet(SelectableKey),
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    ExecutionPlan(EntrypointFolder),
    Entrypoint(EntrypointFolder),
    /// `import <E>__record_plan__<hash> from '<path to E/record_plans/hash>'`
    RecordPlan(RecordPlanFile),
    /// `import type { nominal } from '@isograph/runtime'`
    Nominal,
    /// `import type { <E> } from '<path to types>'`
    IsoTypeAlias(EntityName),
}

/// Where the alias that a converted iso type names is declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AliasOrigin {
    /// `types.ts`, from which the module imports the alias.
    TypesModule,
    /// The module itself, which is `types.ts`.
    ThisModule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
pub(crate) enum RuntimeTypeName {
    CheckedConstructedField,
    ConstructedField,
    ConstructedOnRecord,
    DisposableIdentityWithInput,
    Entity,
    ExecutionPlan,
    IdentityWithInput,
    MatchesWhitespaceAndString,
    NestedPlan,
    SelectionName,
}

impl ModuleImports {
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
        self.0.insert(ImportedName::RuntimeType(name));
        Identifier::try_from(name.to::<&str>()).map(TypeScriptType::reference)
    }

    /// `name<args>`, where `name` is a type that `@isograph/runtime` exports.
    pub(crate) fn generic_runtime_type(
        &mut self,
        name: RuntimeTypeName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        TypeScriptType::generic(Identifier::try_from(name.to::<&str>())?, args).wrap_ok()
    }

    /// The identifier of the default export of the `execution_plan.ts` of
    /// `entrypoint`.
    pub(crate) fn execution_plan(
        &mut self,
        entrypoint: EntrypointFolder,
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

    /// The type that the `param_type.ts` of `field` exports, applied to
    /// `type_arguments`.
    pub(crate) fn param_type(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParamType(field));
        TypeScriptType::generic(param_type_name(field)?, type_arguments).wrap_ok()
    }

    /// The type that the `parameters_type.ts` of `field` exports, applied to
    /// `type_arguments`.
    pub(crate) fn parameters_type(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParametersType(field));
        TypeScriptType::generic(parameters_type_name(field)?, type_arguments).wrap_ok()
    }

    /// `typeof <name>`, where `<name>` is the default export of the
    /// `entrypoint.ts` of `entrypoint`, imported as a type.
    pub(crate) fn entrypoint_type(
        &mut self,
        entrypoint: EntrypointFolder,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::Entrypoint(entrypoint));
        TypeScriptType::typeof_query(entrypoint_import_name(entrypoint)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// The TypeScript type of a value of `type_`, which names each alias
    /// from `types.ts`.
    pub(crate) fn iso_type(
        &mut self,
        declarations: &Declarations,
        type_: &IsoType,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.converted_type(
            typescript_type(declarations, type_).reference(),
            AliasOrigin::TypesModule,
        )
    }

    /// `type_` as a type of a module.
    pub(crate) fn converted_type(
        &mut self,
        type_: &ConvertedType,
        aliases: AliasOrigin,
    ) -> Result<TypeScriptType, IdentifierError> {
        match type_ {
            ConvertedType::Keyword(keyword) => TypeScriptType::Keyword(match keyword {
                ConvertedKeyword::String => TypeScriptKeyword::String,
                ConvertedKeyword::Number => TypeScriptKeyword::Number,
                ConvertedKeyword::Boolean => TypeScriptKeyword::Boolean,
                ConvertedKeyword::Never => TypeScriptKeyword::Never,
            }),
            ConvertedType::ReadonlyArray(item) => TypeScriptType::generic(
                Identifier::try_from(READONLY_ARRAY)?,
                self.converted_type(item, aliases)?.wrap_vec(),
            ),
            ConvertedType::Alias(alias) => {
                let args = self.converted_types(alias.arguments.iter(), aliases)?;
                match aliases {
                    AliasOrigin::TypesModule => {
                        self.0.insert(ImportedName::IsoTypeAlias(
                            alias.name.0.as_str().intern().to(),
                        ));
                    }
                    AliasOrigin::ThisModule => {}
                }
                TypeScriptType::generic(Identifier::try_from(alias.name.0.as_str())?, args)
            }
            ConvertedType::EntityExport(alias) => {
                let entity = alias.name.0.as_str().intern().to::<EntityName>();
                let args = self.converted_types(alias.arguments.iter(), aliases)?;
                self.0.insert(ImportedName::EntityType(entity));
                if args.is_empty() {
                    TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args)
                } else {
                    TypeScriptType::generic(
                        Identifier::try_from(RETURN_TYPE)?,
                        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args)
                            .wrap_vec(),
                    )
                }
            }
            ConvertedType::Parameter(name) => {
                TypeScriptType::reference(Identifier::try_from(name.0.as_str())?)
            }
            ConvertedType::Kind(kind) => TypeScriptType::StringLiteral(kind.text()),
            ConvertedType::Object(members) => TypeScriptType::OrderedObject(
                members
                    .iter()
                    .map(|member| {
                        ObjectMember {
                            key: MemberKey::Named(PropertyName::try_from(member.key.to_string())?),
                            type_: self.converted_type(member.type_.reference(), aliases)?,
                        }
                        .wrap_ok::<IdentifierError>()
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            ConvertedType::Brand(brand) => {
                self.0.insert(ImportedName::Nominal);
                let value = Identifier::try_from(VALUE)?;
                let functions = brand
                    .type_arguments
                    .iter()
                    .map(|argument| {
                        let argument = self.converted_type(argument, aliases)?;
                        TypeScriptType::Function(
                            FunctionType {
                                type_params: Vec::new(),
                                params: TypedName {
                                    name: value.clone(),
                                    type_: argument.clone(),
                                }
                                .wrap_vec(),
                                return_type: argument,
                            }
                            .boxed(),
                        )
                        .wrap_ok::<IdentifierError>()
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                TypeScriptType::OrderedObject(
                    ObjectMember {
                        key: MemberKey::Nominal,
                        type_: TypeScriptType::UnlabelledTuple(
                            std::iter::once(TypeScriptType::StringLiteral(brand.name.0.clone()))
                                .chain(functions)
                                .collect(),
                        ),
                    }
                    .wrap_vec(),
                )
            }
            ConvertedType::Union(types) => {
                TypeScriptType::Union(self.converted_types(types.iter(), aliases)?)
            }
            ConvertedType::Intersection(types) => {
                TypeScriptType::Intersection(self.converted_types(types.iter(), aliases)?)
            }
        }
        .wrap_ok()
    }

    fn converted_types<'a>(
        &mut self,
        types: impl Iterator<Item = &'a ConvertedType>,
        aliases: AliasOrigin,
    ) -> Result<Vec<TypeScriptType>, IdentifierError> {
        types
            .map(|type_| self.converted_type(type_, aliases))
            .collect()
    }

    /// The type that the `output_type.ts` of `field`, a field declared
    /// without `to`, exports, applied to `type_arguments`.
    pub(crate) fn output_type(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::OutputType(field));
        TypeScriptType::generic(output_type_name(field)?, type_arguments).wrap_ok()
    }

    /// `ReturnType<typeof <E>__<f>__read<type_arguments, read>>`: what a
    /// selection of `field`, a field declared with `to`, with a selection set
    /// that reads `read` receives.
    pub(crate) fn read(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
        read: TypeScriptType,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::Read(field));
        return_type(TypeScriptType::typeof_query(
            read_name(field)?,
            Vec::new(),
            type_arguments
                .into_iter()
                .chain(std::iter::once(read))
                .collect(),
        ))
    }

    /// `ReturnType<typeof <E>__<f>__no_selection_set<type_arguments>>`: what a
    /// selection of `field`, a field declared with `to`, without a selection
    /// set receives.
    pub(crate) fn no_selection_set(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::NoSelectionSet(field));
        return_type(TypeScriptType::typeof_query(
            no_selection_set_name(field)?,
            Vec::new(),
            type_arguments,
        ))
    }

    /// `typeof resolver<type_arguments>`, where `resolver` is the function of
    /// `field`, imported as a type.
    pub(crate) fn resolver_type(
        &mut self,
        field: SelectableKey,
        type_arguments: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ResolverType(field));
        TypeScriptType::typeof_query(Identifier::try_from(RESOLVER)?, Vec::new(), type_arguments)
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

/// `ReturnType<function>`
pub(crate) fn return_type(function: TypeScriptType) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(Identifier::try_from(RETURN_TYPE)?, function.wrap_vec()).wrap_ok()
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
    let entrypoint_artifact = |folder: EntrypointFolder, artifact: EntrypointArtifact| {
        relative_module(
            importer,
            entrypoint_artifact_module(folder, artifact).as_str(),
        )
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
            let export = field_export(db, client, key).clone_err()?;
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
            let export = field_export(db, client, key).clone_err()?;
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
        ImportedName::Read(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(read_name(key)?),
        ),
        ImportedName::NoSelectionSet(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(no_selection_set_name(key)?),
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
        ImportedName::Nominal => named_type(
            ImportedModule::Package(RUNTIME),
            ImportSpecifier::plain(Identifier::try_from(NOMINAL)?),
        ),
        ImportedName::IsoTypeAlias(entity) => named_type(
            relative_module(importer, TYPES),
            ImportSpecifier::plain(Identifier::try_from(entity.lookup())?),
        ),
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
