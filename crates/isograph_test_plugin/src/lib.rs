use std::collections::BTreeSet;
use std::path::PathBuf;

use common_lang_types::{
    ConstExportName, Diagnostic, DiagnosticResult, RelativePathToSourceFile, SelectableName,
};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Field, FieldOwner, FieldParameter, FileSpan, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, PlanStep, Plugin,
    SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, field_key, field_step,
    file_contents, plugin_file, reached_plans, root_type, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

/// Defines the field `Root.silly to String`, whose value is the text of a file,
/// and the field `T.log(text: String) @disposable`, which prints its argument
/// and the ID of the record, if the record has one, when it is constructed and
/// at its cleanup. Each `!` in the file is an error. The plan of each `fn` and
/// the plan of the records of `PresidentRef.fetch` start and end with a step of
/// `log`.
#[derive(Debug)]
pub struct TestPlugin;

#[derive(Deserialize)]
pub struct TestConfig {
    file: PathBuf,
}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn files(config: &TestConfig) -> Vec<PathBuf> {
        config.file.clone().wrap_vec()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field> {
        if owner == FieldOwner::EveryType && name == "log" {
            return Field {
                parent: every_type(),
                parameters: FieldParameter {
                    name: "text".intern().to(),
                    type_: string_type(),
                    source: ParameterSource::Caller,
                }
                .wrap_vec(),
                target: None,
                directive_set: SelectableDeclarationDirectiveSet::Disposable(
                    DisposableDirectiveSet::default(),
                ),
                function: name.unchecked_conversion(),
            }
            .wrap_some();
        }
        let on_root = owner == FieldOwner::from(root_type().reference());
        (on_root && name == "silly").to_option().map(|()| Field {
            parent: root_type(),
            parameters: Vec::new(),
            target: string_type().wrap_some(),
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: name.unchecked_conversion(),
        })
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        if owner == FieldOwner::from(root_type().reference()) {
            "silly".intern().to::<SelectableName>().wrap_vec()
        } else if owner == FieldOwner::EveryType {
            "log".intern().to::<SelectableName>().wrap_vec()
        } else {
            Vec::new()
        }
    }

    fn artifact<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        name: ConstExportName,
    ) -> Option<TypeScriptArtifact> {
        let text = match name.lookup() {
            "log" => format!(
                "type Input = {{
  readonly self: {{ readonly id?: unknown }} | null;
  readonly parameters: {{ readonly text: string }};
}};

export const {name} = ({{ self, parameters: {{ text }} }}: Input) => {{
  const subject = self?.id == null ? text : `${{text}} ${{self.id}}`;
  console.log(`created ${{subject}}`);
  return [text, () => console.log(`destroyed ${{subject}}`)] as const;
}};
"
            ),
            "silly" => {
                let path = plugin_file(db, config.file.as_path());
                let text = file_contents(db, client, path)
                    .as_deref()
                    .unwrap_or_default();
                let value = serde_json::Value::from(text);
                format!(
                    "import {{ applyDirectly }} from '@isograph/runtime';

export const {name} = () => applyDirectly({value});
"
                )
            }
            _ => return None,
        };
        TypeScriptArtifact(text).wrap_some()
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
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<Vec<Addition>> {
        let log = |plan: PlanIndex, index: StepIndex, text: &str| -> DiagnosticResult<Addition> {
            let field = field_key("log".intern().to(), every_type().reference());
            let arguments = ArgumentValue::String(text.intern().to()).wrap_vec();
            let step = field_step(db, client, field, arguments)?;
            Addition { plan, index, step }.wrap_ok()
        };
        let fetch = SelectableKey::bare("PresidentRef".intern().to(), "fetch".intern().to());
        let plans = reached_plans(db, client, root.clone()).clone_err()?;
        let mut fetched = BTreeSet::new();
        for plan in plans {
            for (step, nested) in plan.steps(db, client)? {
                if matches!(step, PlanStep::Field(step) if step.field == fetch) {
                    fetched.extend(nested);
                }
            }
        }
        let fetched = fetched.into_iter().map(|plan| (plan, "PresidentRef.fetch"));
        std::iter::once((PlanIndex(0), "fn"))
            .chain(fetched)
            .flat_map(|(plan, name)| {
                let end = StepIndex(plans[plan.0].nested.len());
                [
                    log(plan, StepIndex(0), name),
                    log(plan, end, format!("the last step of {name}").as_str()),
                ]
            })
            .collect()
    }
}

/// The parent of a field that is defined on every type.
fn every_type() -> IsoType {
    IsoType::Parameter("T".intern().to())
}
