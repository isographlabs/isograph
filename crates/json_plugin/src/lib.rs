use common_lang_types::{
    DescriptionValue, LibraryFunction, LibraryName, Plugin, PluginName, ProvidedDeclarations,
    ProvidedField,
};
use intern::string_key::Intern;
use iso_types::IsoType;
use prelude::Postfix;

/// A plugin that provides `field<T> T.json`.
pub const fn plugin(library: LibraryName) -> Plugin {
    Plugin {
        name: PluginName("json"),
        library,
        files: |_| Vec::new().wrap_ok(),
        declarations: |_, _, _| ProvidedDeclarations {
            fields: ProvidedField {
                parent: IsoType::Parameter("T".intern().to()),
                name: "json".intern().to(),
                parameters: Vec::new(),
                target: None,
                function: LibraryFunction("json"),
                description: "What `JSON.stringify` returns for the record."
                    .intern()
                    .to::<DescriptionValue>()
                    .wrap_some(),
            }
            .wrap_vec(),
            ..Default::default()
        },
    }
}
