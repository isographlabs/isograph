use std::path::PathBuf;

use common_lang_types::{Diagnostic, SelectableName};
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, DisposableDirectiveSet, EmptyDirectiveSet,
    Field, FieldOwner, FieldParameter, FileSpan, IsoType, IsographDb, ParameterSource, Plugin,
    PluginError, SelectableDeclarationDirectiveSet, file_contents, plugin_file, root_type,
    string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

const LOG: &str = "import { applyDirectly } from '@isograph/runtime';

type Input = { readonly parameters: { readonly text: string } };

export const log = ({ parameters: { text } }: Input) => {
  console.log(`created ${text}`);
  return [
    applyDirectly(text),
    () => console.log(`destroyed ${text}`),
  ] as const;
};
";

/// Defines the field `Root.silly to String`, whose value is the text of a file,
/// and the field `T.log(text: String) to String @disposable`, which prints its
/// argument when it is constructed and at its cleanup. Each `!` in the file is
/// an error.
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
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
        _: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<TypeScriptHostLanguage>> {
        if name == "log" {
            return Field {
                parent: IsoType::Parameter("T".intern().to()),
                parameters: FieldParameter {
                    name: "text".intern().to(),
                    type_: string_type(),
                    source: ParameterSource::Caller,
                }
                .wrap_vec(),
                target: string_type().wrap_some(),
                directive_set: SelectableDeclarationDirectiveSet::Disposable(
                    DisposableDirectiveSet::default(),
                ),
                function: TypeScriptArtifact {
                    name: name.unchecked_conversion(),
                    contents: LOG.to_owned(),
                },
            }
            .wrap_some();
        }
        (name == "silly").to_option().map(|()| {
            let path = plugin_file(db, config.file.as_path());
            let text = file_contents(db, client, path)
                .as_deref()
                .unwrap_or_default();
            let value = serde_json::Value::from(text);
            Field {
                parent: root_type(),
                parameters: Vec::new(),
                target: string_type().wrap_some(),
                directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
                function: TypeScriptArtifact {
                    name: name.unchecked_conversion(),
                    contents: format!(
                        "import {{ applyDirectly }} from '@isograph/runtime';\n\nexport const silly = () => applyDirectly({value});\n"
                    ),
                },
            }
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

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &TestConfig,
    ) -> Vec<PluginError> {
        let path = plugin_file(db, config.file.as_path());
        file_contents(db, client, path)
            .iter()
            .flat_map(|text| text.match_indices('!'))
            .map(|(start, mark)| {
                let location = DefinitionLocation {
                    path,
                    span: FileSpan(Span::from_usize(start, start + mark.len())),
                };
                Diagnostic::new("Unexpected `!`.", location)
            })
            .collect()
    }
}
