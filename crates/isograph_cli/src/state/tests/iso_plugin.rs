use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, LoadableText, Location,
    RelativePathToSourceFile, SelectableName, TextSource, TypeParameterName,
};
use indexmap::IndexMap;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, Additions, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, EntityBody, Field, FieldOwner, FieldParameter, FileSpan,
    HostLanguage, IsoLiteralExtraction, IsoType, IsographDb, LiteralSpan, LoadablePlanKey,
    LocalOrGlobal, Member, ParameterSource, PlanIndex, PlanVariable, Plugin, PluginExport,
    PluginFile, PluginStep, SelectableDeclarationDirectiveSet, SourcePosition, StepIndex, Struct,
    Variant, WithFiles, file_contents, loadable_record_plan_key, plans_of_entrypoint, plugin_file,
    reached_plans, string_type, written_description, written_source,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use isograph_parser::{
    EntityDeclaration, IsoLiteralItem, IsographFieldDirectiveList, ParsedIsoLiteral,
    SelectableDeclaration, TypeAnnotation, TypeParameterList, VariableDeclaration, WrappedType,
    items_that_parsed, parse_iso_literal,
};
use prelude::Postfix;
use serde::Deserialize;
use span::{Span, WithSpan};
use typescript_artifacts::{TypeScriptArtifact, TypeScriptLiteralContext};

/// The first file can have these comments, one on a line:
///
/// - `// error Root.pet: No.` makes the function for this name return an error
///   at the text `No.`. The name is a type, a field, `entity_names`,
///   `field_names Root`, `errors`, `additions` for the files of the project, or
///   an entrypoint for its plan.
/// - `// error without location Root.pet: No.` is an error without a location.
/// - `// unlisted Pet` leaves the name out of the list of names, and `// listed
///   Pet` adds a name to it.
/// - `// step { "function": "log" }` is a `Step`.
/// - `// file helper` is a file of the project, and `// file helper for
///   Root.pet` one that this field, this type or this entrypoint needs.
#[derive(Debug)]
pub(super) struct IsoPlugin<const IS_B: bool>;

pub(super) type Call = (Option<ClientId>, String);

thread_local! {
    static CALLS: RefCell<BTreeSet<Call>> = const { RefCell::new(BTreeSet::new()) };
}

pub(super) fn calls(run: impl FnOnce()) -> BTreeSet<Call> {
    CALLS.take();
    run();
    CALLS.take()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    function: String,
    #[serde(default)]
    entrypoint: Option<String>,
    #[serde(default)]
    plan: usize,
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    disposable: bool,
    #[serde(default)]
    arguments: BTreeMap<String, StepArgument>,
    #[serde(default)]
    globals: Vec<String>,
}

#[derive(Deserialize)]
enum StepArgument {
    Text(String),
    Variable(usize),
    Global(String),
}

impl From<&StepArgument> for ArgumentValue<LocalOrGlobal> {
    fn from(argument: &StepArgument) -> Self {
        match argument {
            StepArgument::Text(text) => Self::String(text.as_str().intern().to()),
            StepArgument::Variable(position) => {
                Self::Variable(LocalOrGlobal::Local(PlanVariable(position.dereference())))
            }
            StepArgument::Global(name) => {
                Self::Variable(LocalOrGlobal::Global(name.as_str().intern().to()))
            }
        }
    }
}

struct Declaration {
    literal: IsoLiteralExtraction<TypeScriptLiteralContext>,
    parsed: ParsedIsoLiteral,
}

struct Declarations {
    path: RelativePathToSourceFile,
    text: String,
    literals: Vec<Declaration>,
}

const PARSES: &str = "the test writes literals that parse";

fn declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &[PathBuf],
) -> Declarations {
    let file = config.first().expect("the test writes a file").as_path();
    let path = plugin_file(db, file);
    let text = file_contents(db, client, path).clone().unwrap_or_default();
    let (literals, _) = TypeScriptHostLanguage::extract_iso_literals_from_text(file, text.as_str());
    let literals = literals.into_iter().map(|literal| Declaration {
        parsed: parse_iso_literal(literal.literal.iso_literal_text.as_str()),
        literal,
    });
    Declarations {
        path,
        literals: literals.collect(),
        text,
    }
}

impl Declaration {
    fn entity(&self) -> Option<&EntityDeclaration> {
        self.parsed.entity()
    }

    fn field(&self) -> Option<&SelectableDeclaration> {
        match self.parsed.declaration()? {
            IsoLiteralItem::Selectable(field) => field.wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Loadable(_) => None,
        }
    }

    fn export(&self, file: &PluginFile<TypeScriptHostLanguage>) -> PluginExport {
        match self.literal.literal.context {
            Some(TypeScriptLiteralContext::Exported(name)) => file.export(name.lookup()),
            _ => panic!("the test exports the literal"),
        }
    }
}

impl Declarations {
    fn named_entity(&self, name: EntityName) -> Option<(&Declaration, &EntityDeclaration)> {
        let entities = self
            .literals
            .iter()
            .filter_map(|declaration| (declaration, declaration.entity()?).wrap_some());
        entities
            .into_iter()
            .find(|(_, entity)| entity.name.item.0 == name)
    }

    fn named_field(
        &self,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<(&Declaration, &SelectableDeclaration)> {
        let mut fields = self
            .literals
            .iter()
            .filter_map(|declaration| (declaration, declaration.field()?).wrap_some());
        fields.find(|(_, field)| {
            field.name.item.0 == name && FieldOwner::from(parent(field).reference()) == owner
        })
    }

    fn comments<'a>(&'a self, start: &'a str) -> impl Iterator<Item = (&'a str, Span)> {
        self.text.match_indices(start).map(move |(at, _)| {
            let from = at + start.len();
            let text = self.text[from..].lines().next().unwrap_or_default();
            (text, Span::from_usize(from, from + text.len()))
        })
    }

    fn check_for_error(&self, name: &str) -> DiagnosticResult<()> {
        let without_location = format!("// error without location {name}: ");
        let at_text = format!("// error {name}: ");
        if let Some((message, _)) = self.comments(without_location.as_str()).next() {
            return Diagnostic::new(message, None).wrap_err();
        }
        if let Some((message, span)) = self.comments(at_text.as_str()).next() {
            let source = TextSource {
                relative_path_to_source_file: self.path,
                span: None,
            };
            let location = Location::new(source, span);
            return Diagnostic::new(message, location.wrap_some()).wrap_err();
        }
        ().wrap_ok()
    }

    fn listed(&self, names: impl Iterator<Item = String>, prefix: &str) -> Vec<String> {
        let with_errors = ["// error without location ", "// error "]
            .into_iter()
            .flat_map(|start| self.comments(start))
            .filter_map(|(text, _)| text.split_once(": "))
            .map(|(name, _)| name);
        let listed = self.comments("// listed ").map(|(name, _)| name);
        let added = with_errors
            .chain(listed)
            .filter_map(|name| name.strip_prefix(prefix))
            .filter(|name| !name.contains([' ', '.', '(', '_']))
            .filter(|name| !matches!(name.dereference(), "errors" | "additions"));
        let unlisted = self
            .comments("// unlisted ")
            .map(|(name, _)| name)
            .collect::<Vec<_>>();
        names
            .chain(added.map(str::to_owned))
            .filter(|name| !unlisted.contains(&format!("{prefix}{name}").as_str()))
            .collect()
    }

    fn files(&self, name: &str) -> Vec<PluginFile<TypeScriptHostLanguage>> {
        let suffix = format!(" for {name}");
        let of_name = self
            .comments("// file ")
            .filter_map(|(text, _)| text.strip_suffix(suffix.as_str()));
        of_name
            .map(|file| PluginFile::named(file, TypeScriptArtifact("".to())))
            .chain(std::iter::once(functions()))
            .collect()
    }

    fn location(
        &self,
        declaration: &Declaration,
        name: Span,
        directives: Option<&WithSpan<IsographFieldDirectiveList>>,
        text_of: impl Fn(&str) -> (RelativePathToSourceFile, String),
    ) -> DefinitionLocation {
        let Some(source) = written_source(directives) else {
            return DefinitionLocation {
                path: self.path,
                span: LiteralSpan(name).in_file(declaration.literal.iso_literal_start_index),
            };
        };
        let (path, text) = text_of(source.file);
        let start = source
            .position
            .map_or(0, |SourcePosition { line, column }| {
                let lines = text.split_inclusive('\n').take(line as usize - 1);
                lines.map(str::len).sum::<usize>() + column as usize - 1
            });
        DefinitionLocation {
            path,
            span: FileSpan(Span::from_usize(start, start)),
        }
    }
}

fn functions() -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::named("functions", TypeScriptArtifact("".to()))
}

fn type_parameters(list: Option<&TypeParameterList>) -> Vec<TypeParameterName> {
    let parameters = list.into_iter().flat_map(|list| items_that_parsed(&list.0));
    parameters.map(|parameter| parameter.item.0).collect()
}

fn iso_type(scope: &[TypeParameterName], annotation: &TypeAnnotation) -> IsoType {
    let name = annotation.name.item.0;
    let parameter = name.unchecked_conversion::<TypeParameterName>();
    if scope.contains(parameter.reference()) {
        return IsoType::Parameter(parameter);
    }
    let arguments = annotation
        .arguments
        .iter()
        .flat_map(|list| items_that_parsed(&list.as_ref().expect(PARSES).item.0))
        .map(|argument| iso_type(scope, argument.item.reference()));
    IsoType::Entity(EntityType::new(name, arguments.collect()))
}

fn wrapped_type(scope: &[TypeParameterName], wrapped: &WrappedType) -> IsoType {
    let item = items_that_parsed(&wrapped.0).next().expect(PARSES);
    iso_type(scope, item.item.0.item.reference())
}

fn parent_type_parameters(field: &SelectableDeclaration) -> Vec<TypeParameterName> {
    let list = field.parent_type_parameters.as_ref();
    type_parameters(list.map(|list| list.as_ref().expect(PARSES).item.as_ref()))
}

fn parent(field: &SelectableDeclaration) -> IsoType {
    let scope = parent_type_parameters(field);
    iso_type(scope.as_slice(), field.parent_type.item.reference())
}

fn has_directive(
    directives: Option<&WithSpan<IsographFieldDirectiveList>>,
    name: &str,
) -> Option<()> {
    let mut directives = directives?.item.0.iter().flatten();
    directives
        .any(|directive| directive.item.name.item.0.lookup() == name)
        .to_option()
}

fn directive_set(is_disposable: Option<()>) -> SelectableDeclarationDirectiveSet {
    match is_disposable {
        Some(()) => {
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
        }
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
}

fn entity_of_literal(declaration: &Declaration, entity: &EntityDeclaration) -> Entity {
    let list = entity.type_parameters.as_ref();
    let type_parameters =
        type_parameters(list.map(|list| list.as_ref().expect(PARSES).item.reference()));
    let scope = type_parameters.as_slice();
    let body = match entity.body.as_ref() {
        None => EntityBody::Opaque(declaration.export(functions().reference())),
        Some(body) => match body.as_ref().expect(PARSES).item.reference() {
            isograph_parser::EntityBody::Wrapper(payload) => {
                EntityBody::Wrapper(wrapped_type(scope, payload))
            }
            isograph_parser::EntityBody::Record(record) => {
                let mut id = None;
                let mut members = BTreeMap::new();
                for key in items_that_parsed(&record.0) {
                    let key = key.item.reference();
                    let member = Member {
                        type_: iso_type(scope, key.type_.item.reference()),
                        description: written_description(key.directive_set.as_ref()),
                    };
                    match has_directive(key.directive_set.as_ref(), "id") {
                        Some(()) => id = (key.key.item.0, member).wrap_some(),
                        None => {
                            members.insert(key.key.item.0, member);
                        }
                    }
                }
                EntityBody::Struct(Struct { id, members })
            }
            isograph_parser::EntityBody::Enum(variants) => {
                let variants = items_that_parsed(&variants.0).map(|variant| {
                    let variant = variant.item.reference();
                    let payload = variant.payload.as_ref();
                    let definition = Variant {
                        payload: payload
                            .map(|payload| wrapped_type(scope, payload.item.reference())),
                        description: written_description(variant.directive_set.as_ref()),
                    };
                    (variant.name.item.0, definition)
                });
                EntityBody::Enum(variants.collect())
            }
        },
    };
    Entity {
        description: written_description(entity.directive_set.as_ref()),
        type_parameters,
        body,
    }
}

fn field_of_literal(declaration: &Declaration, field: &SelectableDeclaration) -> Field {
    let list = field.type_parameters.as_ref();
    let type_parameters =
        type_parameters(list.map(|list| list.as_ref().expect(PARSES).item.as_ref()));
    let scope = parent_type_parameters(field)
        .into_iter()
        .chain(type_parameters.iter().copied())
        .collect::<Vec<_>>();
    let parameters = field
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(&list.item.0))
        .map(|parameter: &WithSpan<VariableDeclaration>| {
            let parameter = parameter.item.reference();
            let directives = parameter.directive_set.as_ref();
            FieldParameter {
                name: parameter.name.item.0,
                type_: iso_type(scope.as_slice(), parameter.type_.item.reference()),
                source: match has_directive(directives, "global") {
                    Some(()) => ParameterSource::Global,
                    None => ParameterSource::Caller,
                },
                description: written_description(directives),
            }
        });
    let target = field.target_type.as_ref();
    let directives = field.directive_set.as_ref();
    Field {
        description: written_description(directives),
        parent: parent(field),
        type_parameters,
        parameters: parameters.collect(),
        target: target.map(|target| {
            let target = target.as_ref().expect(PARSES);
            iso_type(scope.as_slice(), target.item.reference())
        }),
        directive_set: directive_set(has_directive(directives, "disposable")),
        function: declaration.export(functions().reference()),
    }
}

impl<const IS_B: bool> IsoPlugin<IS_B> {
    fn record_call(client: impl Into<Option<ClientId>>, call: &str) {
        let name = <Self as Plugin<TypeScriptHostLanguage>>::NAME;
        CALLS.with_borrow_mut(|calls| calls.insert((client.to(), format!("{name}.{call}"))));
    }
}

impl<const IS_B: bool> Plugin<TypeScriptHostLanguage> for IsoPlugin<IS_B> {
    const NAME: &'static str = if IS_B { "b" } else { "a" };

    type Config = Vec<PathBuf>;

    fn files(config: &Self::Config) -> DiagnosticResult<Vec<PathBuf>> {
        Self::record_call(None, "files");
        if config.is_empty() {
            return Diagnostic::new("The plugin needs a file.", None).wrap_err();
        }
        config.clone().wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        Self::record_call(client, format!("entity {name}").as_str());
        let declarations = declarations(db, client, config);
        declarations.check_for_error(name.lookup())?;
        declarations
            .named_entity(name)
            .map(|(declaration, entity)| WithFiles {
                value: entity_of_literal(declaration, entity),
                files: declarations.files(name.lookup()),
            })
            .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
    ) -> DiagnosticResult<Vec<EntityName>> {
        Self::record_call(client, "entity_names");
        let declarations = declarations(db, client, config);
        declarations.check_for_error("entity_names")?;
        let entities = declarations.literals.iter().filter_map(Declaration::entity);
        let names = entities.map(|entity| entity.name.item.0.to_string());
        let names = declarations.listed(names, "").into_iter();
        names
            .map(|name| name.as_str().intern().to())
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let key = format!("{owner}.{name}");
        Self::record_call(client, format!("field {key}").as_str());
        let declarations = declarations(db, client, config);
        declarations.check_for_error(key.as_str())?;
        declarations
            .named_field(owner, name)
            .map(|(declaration, field)| WithFiles {
                value: field_of_literal(declaration, field),
                files: declarations.files(key.as_str()),
            })
            .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let key = format!("field_names {owner}");
        Self::record_call(client, key.as_str());
        let declarations = declarations(db, client, config);
        declarations.check_for_error(key.as_str())?;
        let fields = declarations.literals.iter().filter_map(Declaration::field);
        let names = fields
            .filter(|field| FieldOwner::from(parent(field).reference()) == owner)
            .map(|field| field.name.item.0.to_string());
        let names = declarations.listed(names, format!("{owner}.").as_str());
        names
            .into_iter()
            .map(|name| name.as_str().intern().to())
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn entity_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        Self::record_call(client, format!("entity_location {entity}").as_str());
        let declarations = declarations(db, client, config);
        let (declaration, entity) = declarations.named_entity(entity)?;
        declarations
            .location(
                declaration,
                entity.name.location,
                entity.directive_set.as_ref(),
                |file| text_of(db, client, file),
            )
            .wrap_some()
    }

    fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        Self::record_call(client, format!("field_location {owner}.{name}").as_str());
        let declarations = declarations(db, client, config);
        let text_of = |file: &str| text_of(db, client, file);
        if let Some((declaration, field)) = declarations.named_field(owner, name) {
            let directives = field.directive_set.as_ref();
            return declarations
                .location(declaration, field.name.location, directives, text_of)
                .wrap_some();
        }
        let FieldOwner::Entity(entity) = owner else {
            return None;
        };
        let (declaration, entity) = declarations.named_entity(entity)?;
        let Some(Ok(body)) = entity.body.as_ref() else {
            return None;
        };
        let isograph_parser::EntityBody::Record(record) = body.item.reference() else {
            return None;
        };
        let key = items_that_parsed(&record.0)
            .find(|key| key.item.key.item.0.lookup() == name.lookup())?;
        let directives = key.item.directive_set.as_ref();
        declarations
            .location(declaration, key.item.key.location, directives, text_of)
            .wrap_some()
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        Self::record_call(client, format!("errors {path}").as_str());
        let declarations = declarations(db, client, config);
        if path != declarations.path {
            return Vec::new();
        }
        declarations
            .comments("// error errors: ")
            .map(|(message, span)| Diagnostic::new(message, FileSpan(span)))
            .collect()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        entrypoints: &[LoadableText],
    ) -> Additions<TypeScriptHostLanguage> {
        let texts = entrypoints.iter().map(|text| text.lookup());
        let texts = texts.collect::<Vec<_>>().join(", ");
        Self::record_call(client, format!("additions {texts}").trim_end());
        let declarations = declarations(db, client, config);
        let mut plans = IndexMap::new();
        for entrypoint in entrypoints {
            let own = loadable_record_plan_key(db, client, entrypoint.dereference());
            let own = own.as_ref().ok();
            for plan in plans_of_entrypoint(db, client, entrypoint.dereference())
                .iter()
                .flatten()
            {
                let entrypoint = (own == plan.wrap_some())
                    .to_option()
                    .map(|()| entrypoint.lookup());
                let steps = steps(db, client, declarations.reference(), plan, entrypoint);
                plans.insert(plan.clone(), steps);
            }
        }
        let files = declarations.comments("// file ").map(|(name, _)| name);
        let files = files
            .filter(|name| !name.contains(" for "))
            .map(|name| PluginFile::named(name, TypeScriptArtifact("".to())));
        Additions {
            plans,
            files: declarations
                .check_for_error("additions")
                .map(|()| files.collect()),
        }
    }
}

fn steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declarations: &Declarations,
    plan: &LoadablePlanKey,
    entrypoint: Option<&str>,
) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
    if let Some(entrypoint) = entrypoint {
        declarations.check_for_error(entrypoint)?;
    }
    let steps = declarations
        .comments("// step ")
        .map(|(text, _)| serde_json::from_str::<Step>(text).expect("the test writes a `Step`"));
    let steps = steps
        .filter(|step| step.entrypoint.is_none() || step.entrypoint.as_deref() == entrypoint)
        .map(|step| Addition {
            plan: PlanIndex(step.plan),
            index: StepIndex(step.index.unwrap_or_else(|| {
                let plans = reached_plans(db, client, plan.clone());
                let plans = plans
                    .as_ref()
                    .expect("`plans_of_entrypoint` returned the plan");
                plans.get(step.plan).map_or(0, |plan| plan.nested.len())
            })),
            step: PluginStep {
                function: functions().export(step.function.as_str()),
                directive_set: directive_set(step.disposable.to_option()),
                arguments: step
                    .arguments
                    .iter()
                    .map(|(name, argument)| (name.as_str().intern().to(), argument.to()))
                    .collect(),
                globals: step
                    .globals
                    .iter()
                    .map(|name| (name.as_str().intern().to(), string_type()))
                    .collect(),
            },
        });
    WithFiles {
        value: steps.collect(),
        files: declarations.files(entrypoint.unwrap_or_default()),
    }
    .wrap_ok()
}

fn text_of<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    file: &str,
) -> (RelativePathToSourceFile, String) {
    let path = plugin_file(db, file.as_ref());
    let text = file_contents(db, client, path).clone();
    (path, text.expect("the config has the file"))
}
