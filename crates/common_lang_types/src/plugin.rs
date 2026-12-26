use prelude::Postfix;
use span::Span;

use crate::{DefinitionLocation, Diagnostic, LiteralSpan, RelativePathToSourceFile};

/// A plugin that is compiled into the binary.
#[derive(Clone, Copy, Debug, Hash)]
pub struct Plugin {
    pub name: PluginName,
    /// Returns what the plugin declares when it reads these files.
    pub declarations: fn(&[PluginFile<'_>]) -> ProvidedDeclarations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PluginName(pub &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PluginFile<'a> {
    pub path: RelativePathToSourceFile,
    pub contents: &'a str,
}

/// The declarations, and the errors of the files.
pub type ProvidedDeclarations = (
    Vec<ProvidedDeclaration>,
    Vec<Diagnostic<DefinitionLocation>>,
);

/// The text of one declaration, as an iso literal writes it, with a location
/// for each part of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedDeclaration {
    iso_literal_text: String,
    location: DefinitionLocation,
    /// In the order of the text.
    located: Vec<(LiteralSpan, DefinitionLocation)>,
}

impl ProvidedDeclaration {
    /// `location` is the location of the text that `push` adds.
    pub fn new(location: DefinitionLocation) -> Self {
        Self {
            iso_literal_text: String::new(),
            location,
            located: Vec::new(),
        }
    }

    pub fn push(&mut self, text: &str) {
        self.iso_literal_text.push_str(text);
    }

    /// Adds a part with a location of its own, such as a name or a type.
    pub fn push_at(&mut self, text: &str, location: DefinitionLocation) {
        let start = self.iso_literal_text.len();
        self.push(text);
        let span = Span::from_usize(start, self.iso_literal_text.len());
        self.located.push((LiteralSpan(span), location));
    }

    pub fn iso_literal_text(&self) -> &str {
        self.iso_literal_text.as_str()
    }

    pub fn locations(&self) -> impl Iterator<Item = DefinitionLocation> {
        let located = self.located.iter().map(|(_, location)| location);
        std::iter::once(self.location).chain(located.copied())
    }

    /// The location of the part that contains the start of `span`.
    pub fn location_of(&self, LiteralSpan(span): LiteralSpan) -> DefinitionLocation {
        self.located
            .iter()
            .find(|(LiteralSpan(part), _)| part.start <= span.start && span.start < part.end)
            .map_or(self.location, |(_, location)| location.dereference())
    }
}

#[cfg(test)]
mod tests {
    use span::Span;

    use super::ProvidedDeclaration;
    use crate::{DefinitionLocation, FileSpan, LiteralSpan, RelativePathToSourceFile};

    fn at(start: u32) -> DefinitionLocation {
        DefinitionLocation {
            path: RelativePathToSourceFile::config_directory(),
            span: FileSpan(Span::new(start, start + 1)),
        }
    }

    #[test]
    fn each_place_in_the_text_has_the_location_of_its_part() {
        let mut declaration = ProvidedDeclaration::new(at(1));
        declaration.push("struct ");
        declaration.push_at("User", at(2));
        declaration.push(" { ");
        declaration.push_at("name", at(3));
        declaration.push(": String }");
        assert_eq!(
            declaration.iso_literal_text(),
            "struct User { name: String }"
        );
        let location = |start, end| declaration.location_of(LiteralSpan(Span::new(start, end)));
        for (start, end, expected) in [
            (0, 6, at(1)),
            (7, 11, at(2)),
            (11, 12, at(1)),
            (14, 26, at(3)),
            (28, 28, at(1)),
        ] {
            assert_eq!(location(start, end), expected, "{start}..{end}");
        }
    }
}
