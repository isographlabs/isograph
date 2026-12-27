use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, LibraryFunction, LibraryName, PluginName};
use pico_macros::memo;
use prelude::Postfix;

use crate::field_key::field_key;
use crate::provided_texts::declarations_of_plugin;
use crate::{ClientId, CompilationProfile, IsographDb, SelectableKey, written_field_name};

/// The function of a `field` with `@provided`, and the library that exports it.
#[memo]
pub fn provided_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(LibraryName, LibraryFunction)> {
    let mut functions = db.plugins().iter().filter_map(|plugin| {
        let function = functions_of_plugin(db, client, plugin.name).get(field.reference())?;
        (plugin, function.dereference()).wrap_some()
    });
    let name = || written_field_name(db, client, field);
    match (functions.next(), functions.next()) {
        (Some((plugin, function)), None) => (plugin.library, function).wrap_ok(),
        (None, _) => Diagnostic::new(
            format!("No plugin provides the function of `{}`.", name()),
            None,
        )
        .wrap_err(),
        (Some((first, _)), Some((second, _))) => Diagnostic::new(
            format!(
                "The plugins `{}` and `{}` both provide the function of `{}`.",
                first.name,
                second.name,
                name()
            ),
            None,
        )
        .wrap_err(),
    }
}

/// The function of each field that the plugin provides.
#[memo]
fn functions_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
) -> BTreeMap<SelectableKey, LibraryFunction> {
    declarations_of_plugin(db, client, plugin)
        .iter()
        .flat_map(|provided| provided.fields.as_slice())
        .map(|field| {
            let key = field_key(field.name, field.parent.reference());
            (key, field.function)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        LibraryFunction, LibraryName, Plugin, PluginName, ProvidedDeclarations, ProvidedField,
    };
    use indexmap::set::Slice;
    use intern::string_key::Intern;
    use iso_types::{EntityType, IsoType};
    use pico::Database;
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, TestProfile, config_directory, source_path};
    use crate::{ConfigFile, ConfigText, IsographDb, compiler_errors_in_file, file_contents};

    /// Provides `User.foo`, and `json` on every type.
    const fn plugin(name: &'static str) -> Plugin {
        Plugin {
            name: PluginName(name),
            library: LibraryName(name),
            files: |_| Vec::new().wrap_ok(),
            declarations: |_, _, _| {
                let user = EntityType::declared("User".intern().to(), Slice::new());
                ProvidedDeclarations {
                    fields: vec![
                        field(IsoType::Entity(user), "foo"),
                        field(IsoType::Parameter("T".intern().to()), "json"),
                    ],
                    ..Default::default()
                }
            },
        }
    }

    fn field(parent: IsoType, name: &str) -> ProvidedField {
        ProvidedField {
            parent,
            name: name.intern().to(),
            parameters: Vec::new(),
            target: None,
            function: LibraryFunction("read"),
            description: None,
        }
    }

    const PLUGINS: &[Plugin] = &[plugin("graphql"), plugin("sql")];

    /// The message of each error in `file`, and the text at its location.
    fn errors(plugins: &str, file: &str, author: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut db = IsographDb::<TestProfile>::new(PLUGINS);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(format!(
            r#"{{ "source_files": ["src/**"], "plugins": {plugins} }}"#
        ))));
        db.insert_disk_file(source_path("src/user.iso"), "struct User {}".to_owned());
        for (path, text) in author {
            db.insert_disk_file(source_path(path), text.dereference().to_owned());
        }
        let text = file_contents(db.reference(), CLIENT, source_path(file))
            .as_deref()
            .expect("the file has a text");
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

    const ONE: &str = r#"{ "graphql": null }"#;

    #[test]
    fn exactly_one_plugin_provides_the_function_of_a_field() {
        let text = "__isograph/sources/graphql.iso";
        assert_eq!(errors(ONE, text, &[]), []);
        let of_both = |field| {
            (
                format!("The plugins `graphql` and `sql` both provide the function of `{field}`."),
                "@provided".to_owned(),
            )
        };
        assert_eq!(
            errors(r#"{ "graphql": null, "sql": null }"#, text, &[]),
            [of_both("T.json"), of_both("User.foo")]
        );
    }

    #[test]
    fn only_a_field_in_an_iso_file_that_a_plugin_provides_has_the_directive() {
        for (file, text, message, place) in [
            (
                "src/a.iso",
                "field User.bar @provided",
                "No plugin provides the function of `User.bar`.",
                "@provided",
            ),
            (
                "src/a.ts",
                "iso(`field User.bar @provided`)",
                "The iso call gives `User.bar` its function, so the directive `@provided` \
                 cannot be used here.",
                "@provided",
            ),
            (
                "src/a.iso",
                "field User.bar",
                "A field needs a resolver. Declare it in an embedded iso call.",
                "field",
            ),
        ] {
            assert_eq!(
                errors(ONE, file, &[(file, text)]),
                [(message.to_owned(), place.to_owned())],
                "{text}"
            );
        }
    }
}
