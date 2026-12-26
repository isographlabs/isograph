use common_lang_types::{Diagnostic, DiagnosticResult, LibraryFunction, PluginName};
use pico_macros::memo;
use prelude::Postfix;

use crate::provided_texts::declarations_of_plugin;
use crate::{
    ClientId, CompilationProfile, FieldOwner, IsographDb, SelectableKey, configured_plugins,
    written_field_name,
};

/// The function of a `field` with `@provided`, and the plugin whose library
/// exports it.
#[memo]
pub fn provided_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(PluginName, LibraryFunction)> {
    let (configured, _) = configured_plugins(db);
    let mut functions = configured.iter().filter_map(|configured| {
        let FieldOwner::Entity(entity) = field.entity() else {
            return None;
        };
        let provided = declarations_of_plugin(db, client, configured.plugin).as_ref()?;
        let function = provided
            .functions
            .get((entity, field.selectable).reference())?;
        (configured.plugin, function.dereference()).wrap_some()
    });
    let name = || written_field_name(db, client, field);
    match (functions.next(), functions.next()) {
        (Some(function), None) => function.wrap_ok(),
        (None, _) => Diagnostic::new(
            format!("No plugin provides the function of `{}`.", name()),
            None,
        )
        .wrap_err(),
        (Some((first, _)), Some((second, _))) => Diagnostic::new(
            format!(
                "The plugins `{first}` and `{second}` both provide the function of `{}`.",
                name()
            ),
            None,
        )
        .wrap_err(),
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{LibraryFunction, Plugin, PluginName, ProvidedDeclarations};
    use intern::string_key::Intern;
    use pico::Database;
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, TestProfile, config_directory, source_path};
    use crate::{ConfigFile, ConfigText, IsographDb, compiler_errors_in_file};

    /// Provides the function of `User.foo`, and not the field.
    const fn plugin(name: &'static str) -> Plugin<()> {
        Plugin {
            name: PluginName(name),
            library: (),
            files: |_| Vec::new().wrap_ok(),
            declarations: |_, _, _| ProvidedDeclarations {
                functions: [(
                    ("User".intern().to(), "foo".intern().to()),
                    LibraryFunction("readFoo"),
                )]
                .into_iter()
                .collect(),
                ..Default::default()
            },
        }
    }

    const PLUGINS: &[Plugin<()>] = &[plugin("graphql"), plugin("sql")];

    /// The message of each error in `file`, and the text at its location.
    fn errors(plugins: &str, file: &str, text: &str) -> Vec<(String, String)> {
        let mut db = IsographDb::<TestProfile>::new(PLUGINS);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(format!(
            r#"{{ "source_files": ["src/**"], "plugins": {plugins} }}"#
        ))));
        db.insert_disk_file(source_path("src/user.iso"), "struct User {}".to_owned());
        db.insert_disk_file(source_path(file), text.to_owned());
        compiler_errors_in_file(db.reference(), CLIENT, source_path(file))
            .clone()
            .expect("the file exists")
            .expect("the file has a text")
            .into_iter()
            .map(|error| {
                (
                    error.message.to_string(),
                    text[error.location.0.as_usize_range()].to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn one_plugin_provides_the_function_of_a_field_in_an_iso_file() {
        const ONE: &str = r#"{ "graphql": null }"#;
        const FOO: &str = "field User.foo @provided";
        for (plugins, file, text, expected) in [
            (ONE, "src/a.iso", FOO, None),
            (
                ONE,
                "src/a.iso",
                "field User.bar @provided",
                (
                    "No plugin provides the function of `User.bar`.",
                    "@provided",
                )
                    .wrap_some(),
            ),
            (
                r#"{ "graphql": null, "sql": null }"#,
                "src/a.iso",
                FOO,
                (
                    "The plugins `graphql` and `sql` both provide the function of `User.foo`.",
                    "@provided",
                )
                    .wrap_some(),
            ),
            (
                ONE,
                "src/a.ts",
                "iso(`field User.foo @provided`)",
                (
                    "The iso call gives `User.foo` its function, so the directive `@provided` \
                     cannot be used here.",
                    "@provided",
                )
                    .wrap_some(),
            ),
            (
                ONE,
                "src/a.iso",
                "field User.foo",
                (
                    "A field needs a resolver. Declare it in an embedded iso call.",
                    "field",
                )
                    .wrap_some(),
            ),
        ] {
            assert_eq!(
                errors(plugins, file, text),
                expected
                    .into_iter()
                    .map(|(message, text)| (message.to_owned(), text.to_owned()))
                    .collect::<Vec<_>>(),
                "{plugins} {text}"
            );
        }
    }
}
