use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, DescriptionValue, Diagnostic, DiagnosticResult, EntityName, LoadableText,
    Location, RelativePathToSourceFile, SelectableName, TextSource,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, Additions, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, EntityBody, Field, FieldOwner, FieldParameter, FileSpan, IsoType,
    IsographDb, LoadablePlanKey, Member, ParameterSource, PlanIndex, PlanStep, Plugin, PluginFile,
    PluginStep, SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, Struct, Variant,
    WithFiles, file_contents, plans_of_entrypoint, plugin_file, reached_plans, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

#[derive(Debug)]
pub struct TestPlugin;

#[derive(Deserialize)]
pub struct TestConfig {
    file: PathBuf,
}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn files(config: &TestConfig) -> DiagnosticResult<Vec<PathBuf>> {
        config.file.clone().wrap_vec().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        if owner == FieldOwner::EveryType && name == "log" {
            let file = log_file();
            let field = Field {
                description: description(
                    "Prints `text` when it is constructed and at its cleanup.",
                ),
                parent: every_type(),
                type_parameters: Vec::new(),
                parameters: FieldParameter {
                    name: "text".intern().to(),
                    type_: string_type(),
                    source: ParameterSource::Caller,
                    description: description("The text to print."),
                }
                .wrap_vec(),
                target: None,
                directive_set: SelectableDeclarationDirectiveSet::Disposable(
                    DisposableDirectiveSet::default(),
                ),
                function: file.export("log"),
            };
            return WithFiles {
                value: field,
                files: file.wrap_vec(),
            }
            .wrap_some()
            .wrap_ok();
        }
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        let key = (entity.lookup(), name.lookup());
        let (type_parameters, parameters, target, file, imported_files) = match key {
            ("Root", "silly") => (
                Vec::new(),
                Vec::new(),
                string_type().wrap_some(),
                silly_file(),
                text_file(db, client, config)?.wrap_vec(),
            ),
            ("Root", "sillyPet") => (
                Vec::new(),
                Vec::new(),
                entity_type("SillyPet").wrap_some(),
                silly_file(),
                text_file(db, client, config)?.wrap_vec(),
            ),
            ("SillyPet", "shout") => {
                let voice = FieldParameter {
                    name: "voice".intern().to(),
                    type_: entity_type("Voice"),
                    source: ParameterSource::Global,
                    description: description("Changes the name of the pet into a shout."),
                };
                let shout = TypeScriptArtifact(SHOUT.to());
                let file = PluginFile::hashed("functions/shout", shout);
                (Vec::new(), voice.wrap_vec(), None, file, Vec::new())
            }
            ("SillyPet", "bring") => {
                let type_parameter = "U".intern().to();
                let toy = FieldParameter {
                    name: "toy".intern().to(),
                    type_: IsoType::Parameter(type_parameter),
                    source: ParameterSource::Caller,
                    description: description("What the pet brings."),
                };
                let bring = TypeScriptArtifact(BRING.to());
                let file = PluginFile::hashed("functions/bring", bring);
                (
                    type_parameter.wrap_vec(),
                    toy.wrap_vec(),
                    None,
                    file,
                    Vec::new(),
                )
            }
            _ => return None.wrap_ok(),
        };
        let field = Field {
            description: None,
            parent: entity_type(entity.lookup()),
            type_parameters,
            parameters,
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export(name.lookup()),
        };
        WithFiles {
            value: field,
            files: std::iter::once(file).chain(imported_files).collect(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let names: &[&str] = match owner {
            FieldOwner::EveryType => &["log"],
            FieldOwner::Entity(entity) => match entity.lookup() {
                "Root" => &["silly", "sillyPet"],
                "SillyPet" => &["shout", "bring"],
                _ => &[],
            },
        };
        let names = names.iter().map(|name| name.intern().to());
        names.collect::<Vec<_>>().wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        let (text, type_parameters, body, files) = match name.lookup() {
            "Voice" => {
                let file = PluginFile::named("voice", TypeScriptArtifact(VOICE.to()));
                let body = EntityBody::Opaque(file.export("Voice"));
                ("How a pet shouts.", Vec::new(), body, file.wrap_vec())
            }
            "SillyName" => {
                let body = EntityBody::Wrapper(string_type());
                ("The name of a pet.", Vec::new(), body, Vec::new())
            }
            "SillyPair" => {
                let type_parameter = "T".intern().to();
                let body = struct_body([
                    ("first", IsoType::Parameter(type_parameter), "One of them."),
                    (
                        "second",
                        IsoType::Parameter(type_parameter),
                        "The other one.",
                    ),
                ]);
                let text = "Two values of the same type.";
                (text, type_parameter.wrap_vec(), body, Vec::new())
            }
            "SillyPet" => {
                let toys = EntityType::new("SillyPair".intern().to(), string_type().wrap_vec());
                let body = struct_body([
                    ("name", entity_type("SillyName"), "What the pet is called."),
                    ("mood", entity_type("SillyMood"), "How the pet feels."),
                    ("toys", IsoType::Entity(toys), "What the pet hides."),
                ]);
                let text = "A pet that no literal declares.";
                (text, Vec::new(), body, Vec::new())
            }
            "SillyMood" => {
                let variants = [
                    ("Happy", None, "The pet needs nothing."),
                    (
                        "Hungry",
                        entity_type("SillyFood").wrap_some(),
                        "The pet wants something.",
                    ),
                ];
                let variants = variants.map(|(name, payload, text)| {
                    let variant = Variant {
                        payload,
                        description: description(text),
                    };
                    (name.intern().to(), variant)
                });
                let body = EntityBody::Enum(BTreeMap::from(variants));
                ("How a pet feels.", Vec::new(), body, Vec::new())
            }
            "SillyFood" => {
                let body = struct_body([("wants", string_type(), "What the pet wants.")]);
                ("What a hungry pet wants.", Vec::new(), body, Vec::new())
            }
            _ => return None.wrap_ok(),
        };
        let entity = Entity {
            description: description(text),
            type_parameters,
            body,
        };
        WithFiles {
            value: entity,
            files,
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        [
            "SillyPet",
            "SillyMood",
            "SillyFood",
            "SillyName",
            "SillyPair",
            "Voice",
        ]
        .map(|name| name.intern().to())
        .to_vec()
        .wrap_ok()
    }

    fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        (owner == FieldOwner::Entity("Root".intern().to())
            && matches!(name.lookup(), "silly" | "sillyPet"))
        .to_option()?;
        let path = plugin_file(db, config.file.as_path());
        let text = file_contents(db, client, path).as_ref()?;
        DefinitionLocation {
            path,
            span: FileSpan(Span::from_usize(0, text.len())),
        }
        .wrap_some()
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        _: &TestConfig,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        file_contents(db, client, path)
            .iter()
            .flat_map(|text| text.match_indices('!'))
            .map(|(start, mark)| {
                let span = FileSpan(Span::from_usize(start, start + mark.len()));
                Diagnostic::new("Unexpected `!`.", span)
            })
            .collect()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        _: &TestConfig,
        entrypoints: &[LoadableText],
    ) -> Additions<TypeScriptHostLanguage> {
        let plans = entrypoints
            .iter()
            .flat_map(|entrypoint| plans_of_entrypoint(db, client, entrypoint.dereference()))
            .flatten()
            .map(|plan| {
                let logs = logs_of_plan(db, client, plan.clone());
                (plan.clone(), logs.clone())
            })
            .collect();
        let texts = entrypoints.iter().map(|entrypoint| entrypoint.lookup());
        let texts = texts.collect::<serde_json::Value>();
        let text = format!("export const entrypoints = {texts:#};\n");
        let file = PluginFile::named("entrypoints", TypeScriptArtifact(text.to()));
        Additions {
            plans,
            files: file.wrap_vec().wrap_ok(),
        }
    }
}

#[memo]
fn logs_of_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
    let file = log_file();
    let log = |plan: PlanIndex, index: StepIndex, text: &str| {
        let text = ArgumentValue::String(text.intern().to());
        let step = PluginStep {
            function: file.export("log"),
            directive_set: SelectableDeclarationDirectiveSet::Disposable(
                DisposableDirectiveSet::default(),
            ),
            arguments: BTreeMap::from([("text".intern().to(), text)]),
            globals: BTreeMap::new(),
        };
        Addition { plan, index, step }
    };
    let fetch = SelectableKey::bare("PresidentRef".intern().to(), "fetch".intern().to());
    let plans = reached_plans(db, client, root).clone_err()?;
    let mut fetched = BTreeSet::new();
    for plan in plans {
        for (step, nested) in plan.steps(db, client)? {
            if matches!(step, PlanStep::Field(step) if step.field == fetch) {
                fetched.extend(nested);
            }
        }
    }
    let fetched = fetched.into_iter().map(|plan| (plan, "PresidentRef.fetch"));
    let steps = std::iter::once((PlanIndex(0), "fn"))
        .chain(fetched)
        .flat_map(|(plan, name)| {
            let end = StepIndex(plans[plan.0].nested.len());
            [
                log(plan, StepIndex(0), name),
                log(plan, end, format!("the last step of {name}").as_str()),
            ]
        })
        .collect();
    WithFiles {
        value: steps,
        files: file.wrap_vec(),
    }
    .wrap_ok()
}

fn description(text: &str) -> Option<DescriptionValue> {
    DescriptionValue::from(text.intern()).wrap_some()
}

fn struct_body<const N: usize>(members: [(&str, IsoType, &str); N]) -> EntityBody {
    let members = members.map(|(name, type_, text)| {
        let member = Member {
            type_,
            description: description(text),
        };
        (name.intern().to(), member)
    });
    EntityBody::Struct(Struct {
        id: None,
        members: BTreeMap::from(members),
    })
}

fn entity_type(name: &str) -> IsoType {
    IsoType::Entity(EntityType::new(name.intern().to(), Vec::new()))
}

fn every_type() -> IsoType {
    IsoType::Parameter("T".intern().to())
}

fn log_file() -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::hashed("functions/log", TypeScriptArtifact(LOG.to()))
}

fn silly_file() -> PluginFile<TypeScriptHostLanguage> {
    PluginFile::hashed("functions/silly", TypeScriptArtifact(SILLY.to()))
}

fn text_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &TestConfig,
) -> DiagnosticResult<PluginFile<TypeScriptHostLanguage>> {
    let path = plugin_file(db, config.file.as_path());
    let text = file_contents(db, client, path)
        .as_deref()
        .unwrap_or_default();
    if let Some(start) = text.find('?') {
        let source = TextSource {
            relative_path_to_source_file: path,
            span: None,
        };
        let location = Location::new(source, Span::from_usize(start, start + 1));
        return Diagnostic::new("The text cannot be a question.", location.wrap_some()).wrap_err();
    }
    let value = serde_json::Value::from(text);
    let text = TypeScriptArtifact(format!("export const text = {value};\n").to());
    PluginFile::named("text", text).wrap_ok()
}

const LOG: &str = "type Input = {
  readonly self: { readonly id?: unknown } | null;
  readonly parameters: { readonly text: string };
};

export const log = ({ self, parameters: { text } }: Input) => {
  const subject = self?.id == null ? text : `${text} ${self.id}`;
  console.log(`created ${subject}`);
  return [text, () => console.log(`destroyed ${subject}`)] as const;
};
";

const SILLY: &str = "import { applyDirectly } from '@isograph/runtime';
import { text } from '../text';

export const silly = () => applyDirectly(text);

export const sillyPet = () =>
  applyDirectly({
    name: 'Henry',
    mood: { kind: 'SillyMood.Hungry', value: { wants: 'a bone' } },
    toys: { first: 'a sock', second: 'a shoe' },
  });
";

const SHOUT: &str = "import type { SillyPet, Voice } from '../../../types';

type Input = {
  readonly self: SillyPet;
  readonly parameters: { readonly voice: Voice };
};

export const shout = ({ self, parameters: { voice } }: Input) =>
  voice(self.name);
";

const BRING: &str = "type Input<U> = { readonly parameters: { readonly toy: U } };

export const bring = <U>({ parameters: { toy } }: Input<U>) => toy;
";

const VOICE: &str = "export type Voice = (text: string) => string;

export const voice: Voice = (text) => `${text.toUpperCase()}!`;
";
