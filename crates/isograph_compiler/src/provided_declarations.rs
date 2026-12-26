use std::collections::BTreeSet;

use common_lang_types::{
    DefinitionLocation, Diagnostic, LiteralSpan, Plugin, PluginName, ProvidedDeclaration,
    ProvidedDeclarationId, ProvidedDeclarations, RelativePathToSourceFile,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::{ClientId, CompilationProfile, IsographDb};

const fn assert_different_names(plugins: &[Plugin]) {
    let mut later = 1;
    while later < plugins.len() {
        let mut earlier = 0;
        while earlier < later {
            let name = plugins[later].name.0;
            assert!(
                !name.eq_ignore_ascii_case(plugins[earlier].name.0),
                "Two plugins have the same name."
            );
            earlier += 1;
        }
        later += 1;
    }
}

/// A profile whose plugins do not have different names does not compile.
fn plugins<TProfile: CompilationProfile>() -> impl Iterator<Item = Plugin> {
    const { assert_different_names(TProfile::PLUGINS) };
    TProfile::PLUGINS.iter().copied()
}

fn plugin_named<TProfile: CompilationProfile>(name: PluginName) -> Option<Plugin> {
    plugins::<TProfile>().find(|plugin| plugin.name == name)
}

#[memo]
fn declarations_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: Plugin,
) -> ProvidedDeclarations {
    // The config has no key for the files of a plugin.
    (plugin.declarations)(&[])
}

/// This is a memo because the locations of the declarations can change without
/// their texts.
#[memo]
fn texts_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: Plugin,
) -> Vec<String> {
    let (declarations, _) = declarations_of_plugin(db, plugin);
    declarations
        .iter()
        .map(|declaration| declaration.iso_literal_text().to_owned())
        .collect()
}

fn with_ids<T>(
    client: ClientId,
    plugin: Plugin,
    items: &[T],
) -> impl Iterator<Item = (ProvidedDeclarationId, &T)> {
    items.iter().enumerate().map(move |(index, item)| {
        let id = ProvidedDeclarationId {
            client,
            plugin: plugin.name,
            index,
        };
        (id, item)
    })
}

/// The errors of the files of each plugin.
pub(crate) fn plugin_file_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> impl Iterator<Item = &Diagnostic<DefinitionLocation>> {
    plugins::<TProfile>().flat_map(move |plugin| {
        let (_, errors) = declarations_of_plugin(db, plugin);
        errors
    })
}

/// Each declaration of each plugin with its locations. `provided_texts` returns
/// the texts without them.
pub(crate) fn provided_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (ProvidedDeclarationId, &ProvidedDeclaration)> {
    plugins::<TProfile>().flat_map(move |plugin| {
        let (declarations, _) = declarations_of_plugin(db, plugin);
        with_ids(client, plugin, declarations)
    })
}

/// The files in which something that a plugin provides has its location.
#[memo]
pub fn plugin_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> BTreeSet<RelativePathToSourceFile> {
    plugins::<TProfile>()
        .flat_map(|plugin| {
            let (declarations, errors) = declarations_of_plugin(db, plugin);
            let locations = declarations.iter().flat_map(ProvidedDeclaration::locations);
            locations.chain(errors.iter().map(|error| error.location))
        })
        .map(|location| location.path)
        .collect()
}

/// The text of each declaration of each plugin.
pub fn provided_texts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (ProvidedDeclarationId, &str)> {
    plugins::<TProfile>().flat_map(move |plugin| {
        with_ids(client, plugin, texts_of_plugin(db, plugin)).map(|(id, text)| (id, text.as_str()))
    })
}

/// This is a memo because another text of the plugin can change without this
/// one.
#[memo]
pub(crate) fn provided_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    id: ProvidedDeclarationId,
) -> Option<String> {
    let plugin = plugin_named::<TProfile>(id.plugin)?;
    texts_of_plugin(db, plugin).get(id.index).cloned()
}

fn provided_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    id: ProvidedDeclarationId,
) -> Option<&ProvidedDeclaration> {
    let plugin = plugin_named::<TProfile>(id.plugin)?;
    let (declarations, _) = declarations_of_plugin(db, plugin);
    declarations.get(id.index)
}

/// The location of `span` in the file of the plugin.
pub(crate) fn provided_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    id: ProvidedDeclarationId,
    span: LiteralSpan,
) -> Option<DefinitionLocation> {
    provided_declaration(db, id)?.location_of(span).wrap_some()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{DefinitionLocation, PluginName, ProvidedDeclarationId};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::Span;

    use super::assert_different_names;
    use crate::test_profile::{
        CLIENT, COLORS, COLORS_FILE, PluginTestProfile, SHAPES, SHAPES_FILE, db_of_profile, key,
        source_path,
    };
    use crate::{
        DeclarationId, FileSpan, IsographDb, compiler_errors_in_file, entity_definition_locations,
        entity_literal_context, field_literal_context, selectable_definition_locations,
        variant_definitions,
    };

    fn db_with(text: &str) -> IsographDb<PluginTestProfile> {
        db_of_profile(&[("src/a.ts", text)])
    }

    fn location(path: &str, contents: &str, name: &str) -> DefinitionLocation {
        let start = contents.find(name).expect("the file contains the name");
        DefinitionLocation {
            path: source_path(path),
            span: FileSpan(Span::from_usize(start, start + name.len())),
        }
    }

    /// The definition of `name` in the declaration of `SHAPES` at `index`.
    fn in_shapes(index: usize, name: &str) -> (DeclarationId, DefinitionLocation) {
        (shapes(index), location("shapes.txt", SHAPES_FILE, name))
    }

    fn shapes(index: usize) -> DeclarationId {
        DeclarationId::Provided(ProvidedDeclarationId {
            client: CLIENT,
            plugin: PluginName("shapes"),
            index,
        })
    }

    /// The message of each error, and what the related declarations are.
    fn errors(db: &IsographDb<PluginTestProfile>) -> Vec<(String, Vec<DeclarationId>)> {
        compiler_errors_in_file(db, CLIENT, source_path("src/a.ts"))
            .clone()
            .expect("the file has a text")
            .expect("the file can be read")
            .into_iter()
            .map(|error| {
                let related = error.related_information.iter();
                (
                    error.message.to_string(),
                    related.map(|related| related.literal).collect(),
                )
            })
            .collect()
    }

    #[test]
    fn a_literal_selects_the_fields_of_two_plugins() {
        let db = db_with("iso(`field Root.Page { canvas { shapes { name, color, colour } } }`)");
        assert_eq!(
            errors(db.reference()),
            (
                "Field `Shape.colour` is not defined.".to_owned(),
                Vec::new()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn each_provided_name_is_defined_in_the_file_of_its_plugin() {
        let db = db_with("");
        let db = db.reference();
        assert_eq!(
            entity_definition_locations(db, CLIENT, "Shape".intern().to()).collect::<Vec<_>>(),
            in_shapes(0, "Shape").wrap_some().wrap_vec()
        );
        assert_eq!(
            selectable_definition_locations(db, CLIENT, key("Shape", "name")).collect::<Vec<_>>(),
            location("shapes.txt", SHAPES_FILE, "name").wrap_vec()
        );
        assert_eq!(
            variant_definitions(db, CLIENT, "Kind".intern().to(), "Round".intern().to())
                .collect::<Vec<_>>(),
            in_shapes(1, "Round").wrap_some().wrap_vec()
        );
        assert_eq!(
            selectable_definition_locations(db, CLIENT, key("Shape", "color")).collect::<Vec<_>>(),
            location("colors.txt", COLORS_FILE, "color").wrap_vec()
        );
    }

    #[test]
    fn a_literal_with_a_provided_name_is_the_later_definition() {
        for (literal, message, index) in [
            (
                "entity Shape",
                "Entity `Shape` is defined more than once.",
                0,
            ),
            (
                "field Canvas.shapes",
                "Field `Canvas.shapes` is defined more than once.",
                4,
            ),
            (
                "field Shape.name",
                "Field `Shape.name` is defined more than once.",
                0,
            ),
            (
                "entity SHAPE",
                "The names of the entities `SHAPE` and `Shape` differ only in case.",
                0,
            ),
        ] {
            let db = db_with(format!("iso(`{literal}`)").as_str());
            assert_eq!(
                errors(db.reference()),
                (message.to_owned(), shapes(index).wrap_vec()).wrap_vec(),
                "{literal}"
            );
        }
    }

    #[test]
    fn a_provided_declaration_has_no_host_file() {
        let db = db_with("");
        assert_eq!(
            entity_literal_context(db.reference(), CLIENT, "Canvas".intern().to()),
            None.wrap_ok()
        );
        assert_eq!(
            field_literal_context(db.reference(), CLIENT, key("Root", "canvas")),
            None.wrap_ok()
        );
    }

    #[test]
    #[should_panic(expected = "Two plugins have the same name.")]
    fn two_plugins_cannot_have_the_same_name() {
        assert_different_names(&[SHAPES, COLORS, SHAPES]);
    }
}
