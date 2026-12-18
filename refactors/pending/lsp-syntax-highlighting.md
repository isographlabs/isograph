# Syntax highlighting of iso literals

This is a discussion doc. Nothing in it is implemented, and nothing in it is approved for implementation. It describes what the language server highlights today, which kinds of selectables a highlight could distinguish, and an ordered list of changes. Each change has a held option. The open questions at the end need the owner's answer before any change starts.

The doc sits flat in `refactors/pending/` with the `lsp-` prefix, next to `lsp-nearest-config.md`, `lsp-open-files.md` and `lsp-reconnect.md`. There is no `refactors/pending/lsp/` folder, and one doc does not need a group.

## Today

Highlighting is LSP semantic tokens and nothing else. No TextMate grammar, no tree-sitter grammar and no Prism grammar exists for iso. The editor colors an iso literal as a TypeScript template string, and the server's semantic tokens paint over that string color.

The parser records one `IsographSemanticToken` each time grammar consume commits a token. The token's variant is decided by the call site, so it is a function of grammar position only.

```rust
// from crates/isograph_parser/src/semantic_token.rs
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum IsographSemanticToken {
    Keyword,
    Type,
    FieldName,
    ObjectKey,
    GraphQLTypeName,
    DirectiveName,
    Variable,
    Integer,
    String,
    BooleanOrNull,
    Period,
    Colon,
    Parenthesis,
    Brace,
    Content,
    Bracket,
    Error,
    Description,
    At,
    Comma,
}
```

The tokens live on `ParsedIsoLiteral.tokens`, and `parsed_iso_literal` is a memo keyed by the literal's text (`crates/isograph_compiler/src/iso_literals.rs:16-22`). The tokens therefore cannot depend on the schema. A selection's token does not know which selectable the selection resolves to, or whether it resolves at all.

```text
lsp_semantic_tokens_for_file(client, path)          crates/isograph_lsp/src/file_semantic_tokens.rs:10
  -> parsed_iso_literals_in_file(client, path)
    -> extract_iso_literals(client, path)
    + parsed_iso_literal(text) for each extraction
  + iso_literal_line_index(client, path)
  + lsp_semantic_tokens(index, literals)            plain function, encodes deltas
```

`lsp_type_index` maps each variant to one LSP semantic token type (`crates/isograph_lsp/src/semantic_tokens.rs:330-351`). `token_modifiers_bitset` is always 0 (`crates/isograph_lsp/src/semantic_tokens.rs:138`). The mapping, with the grammar positions that record each variant:

```text
IsographSemanticToken   LSP type        recorded at
Keyword                 keyword         entity, entrypoint, field, to
Type                    class           E in entity E; E in field E.x and entrypoint E.x
GraphQLTypeName         type            T after to; T in a variable declaration (v: T)
FieldName               method          x in field E.x; x in entrypoint E.x; a selection name;
                                        a selection alias
ObjectKey               typeParameter   k in an object literal { k: v }
DirectiveName, At       decorator       @ and the directive name
Variable                function        v in (v: T); a variable passed as an argument
BooleanOrNull           variable        true, false, null
Integer                 number          an integer argument
String                  string          a string argument
Description             string          the description of a field declaration
Period, Colon,          operator        . : ( ) { } [ ]
Parenthesis, Brace,
Bracket
Content                 operator        a token in an unparsed region that is not an error,
                                        a string or an integer, including identifiers
Error                   comment         a token the lexer rejected
Comma                   none            a formatter marker with no span; file_tokens drops it
```

The legend lists 23 token types and 7 modifiers (`crates/isograph_lsp/src/semantic_tokens.rs:270-304`). The mapping uses 12 of the types and none of the modifiers. The server does not offer `range` or `full/delta` requests (`crates/isograph_cli/src/lsp_socket.rs:174-183`).

What each LSP type becomes in the two editors, by default, with no extension or user configuration. VS Code applies its TextMate fallback scope, and only when the theme enables semantic highlighting (`editor.semanticHighlighting.enabled` defaults to `configuredByTheme`; the bundled Dark+ and Light+ themes enable it). Zed applies the first matching rule of its default rules, and only when the user sets `semantic_tokens` to `combined` or `full` for the language.

```text
LSP type, modifiers               VS Code fallback scope                 Zed default style
keyword                           keyword.control                        keyword
class                             entity.name.type.class                 type.class
class.declaration                 entity.name.type.class                 type.class.definition
type                              entity.name.type                       type
type.declaration                  entity.name.type                       type.definition
method                            entity.name.function.member            function.method
property                          variable.other.property                property
typeParameter                     entity.name.type.parameter             type.parameter
parameter                         variable.parameter                     variable.parameter
function                          entity.name.function                   function
variable                          variable.other.readwrite               variable
variable.readonly                 variable.other.constant                variable
variable.defaultLibrary.readonly  support.constant                       variable.builtin
variable + defaultLibrary         support.variable                       constant.builtin
  + constant
decorator                         entity.name.decorator                  function.decorator
number                            constant.numeric                       number
string                            string                                 string
string.documentation              string                                 string.doc
operator                          keyword.operator                       operator
comment                           comment                                comment
a custom type or modifier         nothing unless the extension maps it   nothing unless a rule names it
```

Sources: VS Code's `src/vs/platform/theme/common/tokenClassificationRegistry.ts` (`registerTokenType` and `registerTokenStyleDefault`; a selector matches a token that has at least the selector's modifiers, and the match with the most modifiers wins), and Zed's `assets/settings/default_semantic_token_rules.json`. In Zed, a rule matches when every modifier it lists is on the token, and the first matching rule wins, so `variable` with `defaultLibrary` and `constant` reaches `constant.builtin` before the `defaultLibrary` rule.

Editor side:

- The VS Code extension contributes no `semanticTokenTypes`, `semanticTokenModifiers` or `semanticTokenScopes` (`vscode-extension/package.json`). Its document selector is the four JavaScript and TypeScript languages (`vscode-extension/src/languageClient.ts:36-42`).
- The Zed extension defines no language (`zed-extension/extension.toml`). A Zed extension ships `semantic_token_rules.json` only in the directory of a language it defines, so this extension cannot ship rules for JavaScript or TypeScript. Custom token types and modifiers are visible in Zed only through the user's `global_lsp_settings.semantic_token_rules`.
- A mapping in VS Code's `semanticTokenScopes` and a Zed user rule both apply to every server's tokens in the document. A mapping of a standard selector such as `variable.readonly` would also recolor the TypeScript server's tokens. A mapping that names a custom modifier only reaches our tokens, because no other server emits that modifier.
- Markdown fenced blocks receive the same positional tokens through #1196, which is open against `i2` and not merged at `c1b0f8dca`. Its cleanup makes host files and Markdown documents read one memo, `document_iso_literals(db, client, path)`.

Upstream is positional too. A selection name is `PROPERTY` (`../isograph/crates/isograph_lang_types/src/semantic_token_legend/mod.rs:197`), a client selectable name in a declaration is `METHOD` (`mod.rs:138`), a parent type is `CLASS` (`mod.rs:111`), a type annotation is `TYPE` (`mod.rs:312`), a variable and `true` / `false` / `null` are `VARIABLE` (`mod.rs:261`, `mod.rs:294`), an argument name is `PARAMETER` (`mod.rs:238`), an object key is `PROPERTY` (`mod.rs:303`) and a description is `COMMENT` (`../isograph/crates/isograph_lang_parser/src/description.rs:23`). Upstream records no server vs client distinction in a selection: both kinds of selection are `ST_SELECTION_NAME_OR_ALIAS` (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:492`). Its modifier bitset is always 0 (`../isograph/crates/isograph_lsp/src/semantic_tokens.rs:162`), it offers no range request (`../isograph/crates/isograph_lsp/src/server.rs:67`), and its token memo is keyed by URI (`../isograph/crates/isograph_lsp/src/semantic_tokens.rs:52-53`).

## Problems with today's mapping

Each item names what the reader sees.

- A selection name is `method`, so `{ name avatarUrl }` is colored like function calls. The TypeScript that reads the selection writes `data.name`, which TypeScript colors as a property.
- A variable is `function`. In `field Query.HomePage(id: ID) { user(id) }`, both `id`s are colored like functions.
- An object key is `typeParameter`, so `{ first: 10 }` colors `first` like a generic parameter.
- `true`, `false` and `null` are `variable`, so `user(null)` colors `null` like a mutable local.
- One entity name has two token types. `User` in `field User.x` is `class`, and `User` in `to User` or `(v: User)` is `type`. Zed styles them `type.class` and `type`, which a theme can color differently. The mental model has one kind of entity (`docs-website/docs/design-docs/mental-model.md:5`). `GraphQLTypeName` is a GraphQL-era name for what the parser now records as an `EntityNameWrapper` (`crates/isograph_parser/src/variables.rs:79-87`).
- The name in `field User.x`, the name in `entrypoint User.x`, a selection name and an alias all have the same token. The first declares a selectable, the second and third refer to one, and the alias declares the key under which the reader reads the value. No editor can tell them apart.
- A written comma has no token, so it shows the template string color of the host language. The `Comma` variant is a formatter marker with no span (`crates/isograph_parser/src/chunk.rs:143-146`).
- An identifier in an unparsed region is `Content`, which maps to `operator`. The parse error diagnostic already marks the region.
- The legend declares 11 token types and 7 modifiers that no token uses. AGENTS.md says that we do not have anything we do not use.

## What a highlight can depend on

A token's type and modifiers can come from two layers.

- The positional layer is the parser's tokens. It depends on the literal's text only, it is memoized per text, and moving a literal in its file does not recompute it.
- A schema layer resolves names against the client's schema. It depends on the literal's text and on every source that can define the names the literal uses. Validate on demand applies: the resolution runs when the semantic tokens request asks for it, as a memo that the token memo reads, and not inside the parser.

The invariant in "Where entities and selectables come from" bounds the schema layer: "The compiler core and the runtime do not know how it came to exist, and nothing in either branches on that" (`mental-model.md:31`). "A name is not defined, defined once, or defined more than once. The core has no other fact about where a definition comes from" (`mental-model.md:39`). The language server is a reader of the core. A highlight that encodes where a definition came from makes the editor branch on a fact that the core is defined not to have.

## Distinguishing kinds of selectables

### Facts the core has about a resolved selectable

`selectable_named` returns a `Selectable`, and `selectable_kind` narrows it to `SelectableKind`:

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub name: SelectableName,
    pub parent_entity: EntityName,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    Opaque,
    /// The entity that the type after `to` names.
    To(EntityName),
}
```

Each fact the core could hand to a highlight, and whether it earns a visual distinction:

- `SelectableKind::To(_)` vs `SelectableKind::Opaque`. Every source produces it: the mental model's GraphQL example maps `User.friends` to `User` (`mental-model.md:445-450`). It tells the reader whether a nested selection set can follow the name. A selection of a `To` selectable without a selection set is valid (`crates/isograph_compiler/src/validation.rs:410-422`), so the braces do not always show it. Held: distinguish it.
- Resolves, is not defined, or is defined more than once. The core knows it. Diagnostics already report the two error cases at the name (`UnknownSelectableError`, `DuplicateDefinitionError`). Held: diagnostics carry it, and an unresolved name keeps its positional token. Open question 4.
- Declaration vs reference. The grammar position decides it, so it belongs to the positional layer. Held: distinguish it with the standard `declaration` modifier.
- Has argument definitions. A selection passes every argument that the selectable defines (`mental-model.md:291`), so the parentheses already show it. Held: no distinction.
- `@disposable`. `field_directive_set` reads it from the iso declaration (`crates/isograph_compiler/src/directive_set.rs:59-76`), so it is a fact of iso declarations, not of `Selectable`. It decides the step kind of the plan, and the reader of the selection receives the same kind of value. Held: no distinction.
- Named by an `entrypoint` declaration (`entrypoint_keys`). A selection of it reads like any other selection. Held: no distinction.
- The selection set of the declaration. `selectable_reader_selection_set` reads it from the iso declaration. A provided selectable carries "the same kind of information, supplied by whatever provides it" (`mental-model.md:67`), and the form of that information is not designed (`mental-model.md:78`). Held: no distinction until `Selectable` carries the information for every source.
- `description`. Hover shows it. Held: no distinction.
- `definition: DefinitionLocation`. It is a path and a span. Held: no distinction. The next section says why.

### Server vs client

The user's example. Upstream has server fields, which a GraphQL schema defines and a query fetches, and client fields, which an iso literal declares with a resolver. i2 has neither concept. Each reading of "server vs client" fails the invariant in a specific way:

- "Provided by a plugin vs declared in an iso literal" is the origin of the definition. The core reaches every source through one trait, and a source answers with a definition or with none (`mental-model.md:43-51`). To color by origin, the language server would ask which source answered, or infer it from `DefinitionLocation.path` (a schema file vs a source file). Both are the core branching on how a selectable came to exist. Today iso literals are the only source (`mental-model.md:63`), so every selectable would get the same color anyway.
- "Fetched from the network vs computed" is not a fact anyone has. "Fetching is an implementation detail of certain fields" (`mental-model.md:69`). The function of a field sends a request or does not, and the compiler does not inspect the function.
- "Defined in this layer vs exposed by the layer below" is again the source that answered, read through the set of sources of a context. Contexts and layers are not designed (`mental-model.md:73-79`).
- The standard `defaultLibrary` modifier is tempting because both editors color it by default (`support.*` in VS Code, `*.builtin` in Zed). It means "part of the language's standard library". A selectable that a plugin provides is not that, so the modifier would state a false fact and would also encode origin.

What a reader used the server and client colors for in upstream is mostly the shape of the data: a leaf value or a link to another record. `SelectableKind` gives that shape without origin, because a GraphQL scalar field and an iso field without `to` are both `Opaque`, and a GraphQL object field and an iso field with `to` are both `To`. Upstream's naming convention already separates components (`Avatar`) from data (`name`), and the color does not need to repeat it.

Held: no server vs client distinction. If the owner wants one, the model changes first. The source trait would expose a fact about the selectable that is not its origin, the mental model would name that fact, and the highlight would read it. Open question 1.

### How a distinction becomes visible

A semantic token has one type and a set of modifiers. Three channels exist:

- A different standard type. Every theme in both editors colors it with no configuration. No standard type means "a selectable whose target is a named entity". `namespace`, `class` or `struct` would each state something false about the selection.
- A standard modifier with a default style: `declaration` on `class` and `type` in Zed, `readonly` and `defaultLibrary` on `variable` and `property` in VS Code, `documentation` on `string` in Zed, `constant` and `defaultLibrary` on `variable` in Zed. None of them means `To`.
- A custom modifier. VS Code shows it when the extension contributes the modifier and maps a selector that names it in `semanticTokenScopes`. Zed shows it when the user adds a rule. An editor without a mapping shows the token's type, so the selection keeps the `property` color.

Held: a custom modifier for `SelectableKind::To`, on the `property` type, with a VS Code mapping in the extension and a Zed rule in the extension's README. The modifier's id and the TextMate scope it maps to are open question 2.

## Changes, in order

Changes 1 to 3 touch only the positional layer, and each ships alone. Change 4 is the schema layer, change 5 keeps its tokens current, and change 6 makes its modifier visible. Changes 4 to 6 ship together or not at all.

### 1. The legend is a typed enum (prefactor)

Before, the legend is a slice and the indexes are hand-written constants that must agree with it:

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
const LEGEND_TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::NAMESPACE,
    SemanticTokenType::TYPE,
    SemanticTokenType::CLASS,
    // 20 more
];

const TYPE: u32 = 1;
const CLASS: u32 = 2;
// 11 more
```

After, an enum lists exactly the types and modifiers that the mapping uses. A variant's index in the legend is its discriminant, so the two cannot disagree. `strum` is already a workspace dependency (`Cargo.toml:45`); `isograph_lsp` adds it.

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumIter)]
#[repr(u32)]
enum LspTokenType {
    Keyword,
    Class,
    Type,
    Method,
    TypeParameter,
    Decorator,
    Function,
    Variable,
    Number,
    String,
    Operator,
    Comment,
}

impl LspTokenType {
    fn semantic_token_type(self) -> SemanticTokenType {
        match self {
            LspTokenType::Keyword => SemanticTokenType::KEYWORD,
            LspTokenType::Class => SemanticTokenType::CLASS,
            LspTokenType::Type => SemanticTokenType::TYPE,
            LspTokenType::Method => SemanticTokenType::METHOD,
            LspTokenType::TypeParameter => SemanticTokenType::TYPE_PARAMETER,
            LspTokenType::Decorator => SemanticTokenType::DECORATOR,
            LspTokenType::Function => SemanticTokenType::FUNCTION,
            LspTokenType::Variable => SemanticTokenType::VARIABLE,
            LspTokenType::Number => SemanticTokenType::NUMBER,
            LspTokenType::String => SemanticTokenType::STRING,
            LspTokenType::Operator => SemanticTokenType::OPERATOR,
            LspTokenType::Comment => SemanticTokenType::COMMENT,
        }
    }
}

pub fn semantic_token_legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: LspTokenType::iter()
            .map(LspTokenType::semantic_token_type)
            .collect(),
        token_modifiers: Vec::new(),
    }
}

fn lsp_token_type(token: IsographSemanticToken) -> LspTokenType {
    match token {
        IsographSemanticToken::Keyword => LspTokenType::Keyword,
        IsographSemanticToken::Type => LspTokenType::Class,
        IsographSemanticToken::FieldName => LspTokenType::Method,
        IsographSemanticToken::ObjectKey => LspTokenType::TypeParameter,
        IsographSemanticToken::GraphQLTypeName => LspTokenType::Type,
        IsographSemanticToken::DirectiveName | IsographSemanticToken::At => {
            LspTokenType::Decorator
        }
        IsographSemanticToken::Variable => LspTokenType::Function,
        IsographSemanticToken::BooleanOrNull => LspTokenType::Variable,
        IsographSemanticToken::Integer => LspTokenType::Number,
        IsographSemanticToken::String | IsographSemanticToken::Description => {
            LspTokenType::String
        }
        IsographSemanticToken::Period
        | IsographSemanticToken::Colon
        | IsographSemanticToken::Parenthesis
        | IsographSemanticToken::Brace
        | IsographSemanticToken::Content
        | IsographSemanticToken::Bracket
        | IsographSemanticToken::Comma => LspTokenType::Operator,
        IsographSemanticToken::Error => LspTokenType::Comment,
    }
}
```

`lsp_semantic_token` writes `token_type: lsp_token_type(token) as u32`. The colors do not change, because the client reads the legend from `initialize` and maps indexes through it. Tests that compare `token_type` with a constant compare with `LspTokenType::Keyword as u32`. The `#[cfg_attr(not(test), expect(dead_code))]` constants `PARAMETER` and `PROPERTY` go away.

Upstream keeps the full 23-entry list and hand-written constants (`../isograph/crates/isograph_lang_types/src/semantic_token_legend/mod.rs:9-84`). The deviation follows the rule that we do not have anything we do not use, and the enum enforces the index agreement that upstream leaves to discipline.

### 2. Mapping fixes

A change to the LSP mapping only. The parser does not change. After this change:

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumIter)]
#[repr(u32)]
enum LspTokenType {
    Keyword,
    Type,
    Property,
    Parameter,
    Variable,
    Decorator,
    Number,
    String,
    Operator,
    Comment,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumIter)]
#[repr(u32)]
enum LspTokenModifier {
    Readonly,
    DefaultLibrary,
    Constant,
    Documentation,
}

impl LspTokenModifier {
    fn semantic_token_modifier(self) -> SemanticTokenModifier {
        match self {
            LspTokenModifier::Readonly => SemanticTokenModifier::READONLY,
            LspTokenModifier::DefaultLibrary => SemanticTokenModifier::DEFAULT_LIBRARY,
            LspTokenModifier::Constant => SemanticTokenModifier::new("constant"),
            LspTokenModifier::Documentation => SemanticTokenModifier::DOCUMENTATION,
        }
    }
}

fn lsp_token(token: IsographSemanticToken) -> (LspTokenType, &'static [LspTokenModifier]) {
    match token {
        IsographSemanticToken::Keyword => (LspTokenType::Keyword, &[]),
        IsographSemanticToken::Type | IsographSemanticToken::GraphQLTypeName => {
            (LspTokenType::Type, &[])
        }
        IsographSemanticToken::FieldName | IsographSemanticToken::ObjectKey => {
            (LspTokenType::Property, &[])
        }
        IsographSemanticToken::DirectiveName | IsographSemanticToken::At => {
            (LspTokenType::Decorator, &[])
        }
        IsographSemanticToken::Variable => (LspTokenType::Parameter, &[]),
        IsographSemanticToken::BooleanOrNull => (
            LspTokenType::Variable,
            &[
                LspTokenModifier::Readonly,
                LspTokenModifier::DefaultLibrary,
                LspTokenModifier::Constant,
            ],
        ),
        IsographSemanticToken::Integer => (LspTokenType::Number, &[]),
        IsographSemanticToken::String => (LspTokenType::String, &[]),
        IsographSemanticToken::Description => {
            (LspTokenType::String, &[LspTokenModifier::Documentation])
        }
        IsographSemanticToken::Period
        | IsographSemanticToken::Colon
        | IsographSemanticToken::Parenthesis
        | IsographSemanticToken::Brace
        | IsographSemanticToken::Content
        | IsographSemanticToken::Bracket
        | IsographSemanticToken::Comma => (LspTokenType::Operator, &[]),
        IsographSemanticToken::Error => (LspTokenType::Comment, &[]),
    }
}

fn modifier_bits(modifiers: impl IntoIterator<Item = LspTokenModifier>) -> u32 {
    modifiers
        .into_iter()
        .fold(0, |bits, modifier| bits | 1 << modifier as u32)
}
```

`lsp_semantic_token` takes the pair instead of the `IsographSemanticToken`, and writes `token_modifiers_bitset: modifier_bits(modifiers.iter().copied())`. `semantic_token_legend` lists `LspTokenModifier::iter()`.

Each line of the mapping and its reason:

- `Type` and `GraphQLTypeName` are `type`. Both are entity names, and the mental model has one kind of entity. Upstream splits them into `CLASS` and `TYPE` (`mod.rs:111`, `mod.rs:312`). The deviation follows the model. `type` rather than `class` because `ID`, `String` and `MaybeInt` are entities that are not classes.
- `FieldName` is `property`. The reader receives a selection as a property of `data`, and TypeScript colors `data.name` as a property. Upstream uses `PROPERTY` for a selection (`mod.rs:197`) and `METHOD` for a declared name (`mod.rs:138`). Change 3 marks the declared name with `declaration` instead of a second type, because the declaration and the selection name one selectable.
- `ObjectKey` is `property`, as upstream (`mod.rs:303`).
- `Variable` is `parameter`. A variable names an argument definition of the enclosing selectable declaration, and the field's function receives it in `parameters` (`mental-model.md:293-297`). Upstream uses `VARIABLE` (`mod.rs:261`). The deviation follows the model, and it keeps `variable` free for the literals below.
- `BooleanOrNull` is `variable` with `readonly`, `defaultLibrary` and `constant`. VS Code resolves it to `support.constant` and Zed to `constant.builtin`, which is the closest that both editors give by default to how TypeScript colors `true` and `null`. `constant` is not an LSP standard modifier. It is the modifier that Zed's default rules read and that rust-analyzer emits. Upstream uses `VARIABLE` with no modifier (`mod.rs:294`). Open question 3 lists the alternatives.
- `Description` is `string` with `documentation`. Zed colors it `string.doc`. VS Code has no default for the modifier and keeps `string`. Upstream uses `COMMENT` (`description.rs:23`). The text is a string literal in the grammar, and `documentation` states its role without changing its type.
- Punctuation stays `operator`, as upstream. LSP has no standard punctuation type. rust-analyzer's custom `punctuation` type has no rule in Zed's defaults, so a Zed user without a rule would see the template string color on every brace.
- `Error` stays `comment`, as upstream (`../isograph/crates/isograph_lang_parser/src/peekable_lexer.rs:92`). Iso has no comments, so the color only means "this text does nothing", and the parse error diagnostic marks it.

### 3. Declaration vs reference in the parser

Three variants gain a payload. `GraphQLTypeName` goes away, and its two call sites record `Type`.

```rust
// from crates/isograph_parser/src/semantic_token.rs
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum DeclarationOrReference {
    Declaration,
    Reference,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum IsographSemanticToken {
    Keyword,
    Type(DeclarationOrReference),
    FieldName(DeclarationOrReference),
    ObjectKey,
    DirectiveName,
    Variable(DeclarationOrReference),
    Integer,
    String,
    BooleanOrNull,
    Period,
    Colon,
    Parenthesis,
    Brace,
    Content,
    Bracket,
    Error,
    Description,
    At,
    Comma,
}
```

Call sites:

- `parse_entity` records `Type(Declaration)` at `E` in `entity E` (`crates/isograph_parser/src/parse_iso_literal.rs:261-272`).
- `parse_type_dot_name` records `Type(Reference)` at `E` in `E.x` (`parse_iso_literal.rs:239-259`). It takes the `DeclarationOrReference` of `x` as a parameter: `parse_selectable_declaration` passes `Declaration`, and `parse_entrypoint` passes `Reference`, because an entrypoint marks a selectable that exists (`mental-model.md:355`).
- `parse_type_annotation` records `Type(Reference)` (`crates/isograph_parser/src/variables.rs:79-87`). It covers `to T` and `(v: T)`.
- `parse_variable_declaration` records `Variable(Declaration)` (`variables.rs:57-77`). `parse_identifier_value` records `Variable(Reference)` (`crates/isograph_parser/src/arguments.rs:272-296`).
- `parse_selection` records `FieldName(Reference)` at a selection name and `FieldName(Declaration)` at an alias (`crates/isograph_parser/src/selections.rs:72-104`). The alias declares the key under which the reader reads the value (`mental-model.md:317`).

`parse_selection` consumes the first identifier before it sees the colon. The cursor has one item of lookahead (`SafePeekable`, `crates/safe_peekable/src/lib.rs:5-33`), and a token is recorded when it is committed. To record the alias as a declaration, `parse_selection` needs to see the item after the identifier before it commits the identifier:

```rust
// from crates/isograph_parser/src/chunk_stream.rs
impl<'a> ItemCursor<'a> {
    /// Returns the kind of the item after the next one, skipping line breaks.
    pub(crate) fn peek_kind_after_next(&mut self) -> Option<&'a ChunkContentItem>;
}
```

```rust
// from crates/isograph_parser/src/selections.rs
fn parse_selection(cursor: &mut ItemCursor<'_>) -> Result<Selection, WithSpan<AstError>> {
    let first_role = match cursor.peek_kind_after_next() {
        Some(ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Colon))) => {
            DeclarationOrReference::Declaration
        }
        _ => DeclarationOrReference::Reference,
    };
    let first = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::FieldName(first_role),
        )
        .map_err(|()| cursor.expected(Expectation::Selection))?;
    // the rest is unchanged; the name after the colon records
    // FieldName(DeclarationOrReference::Reference)
}
```

`peek_kind_after_next` needs `SafePeekable` to look one item further. The items iterate a slice (`nonempty::Iter`), which is `Clone`, so `SafePeekable` can clone its inner iterator to read past the peeked item without consuming it. That is a new method on a shared crate, and open question 5 asks whether to add it.

The formatter matches only `Comma`, `Brace`, `Parenthesis`, `Bracket` and `Description` (`crates/isograph_parser/src/format.rs:42`, `:96-103`, `:120`), and document highlight reads only spans (`crates/isograph_lsp/src/document_highlight.rs:66-73`), so neither changes.

The LSP mapping after this change:

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
fn lsp_token(token: IsographSemanticToken) -> (LspTokenType, &'static [LspTokenModifier]) {
    match token {
        IsographSemanticToken::Type(role) => (LspTokenType::Type, declaration_modifiers(role)),
        IsographSemanticToken::FieldName(role) => {
            (LspTokenType::Property, declaration_modifiers(role))
        }
        IsographSemanticToken::Variable(role) => {
            (LspTokenType::Parameter, declaration_modifiers(role))
        }
        // the other arms are unchanged from change 2
    }
}

fn declaration_modifiers(role: DeclarationOrReference) -> &'static [LspTokenModifier] {
    match role {
        DeclarationOrReference::Declaration => &[LspTokenModifier::Declaration],
        DeclarationOrReference::Reference => &[],
    }
}
```

`LspTokenModifier` gains `Declaration` (`SemanticTokenModifier::DECLARATION`). By default, Zed colors `type.declaration` as `type.definition`. Neither editor has a default style for `property.declaration` or `parameter.declaration`, so the declared field name keeps the property color until a theme or a user rule styles it.

### 4. The schema layer

A memo resolves each selectable name in a literal and returns the kind of each name that resolves. It is keyed by the client and the literal's text, the narrowest input that determines the result. The literal's position in its file does not enter it, so typing above a literal does not recompute it, and two files with the same literal text share it.

```rust
// from crates/isograph_compiler/src/selectable_kinds.rs
/// The kind of the selectable at each selectable name of the literal that
/// resolves, in source order. Spans are relative to the literal.
#[memo]
pub fn selectable_kinds_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Vec<WithSpan<SelectableKind>> {
    let parsed = parsed_iso_literal(db, iso_literal_text);
    let mut kinds = Vec::new();
    if let Ok(parse) = parsed.item.reference() {
        item_selectable_kinds(db, client, parse.item.item.item.reference(), &mut |kind| {
            kinds.push(kind)
        });
    }
    kinds
}

fn item_selectable_kinds<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &IsoLiteralItem,
    push: &mut impl FnMut(WithSpan<SelectableKind>),
) {
    match item {
        IsoLiteralItem::Entity(_) => {}
        IsoLiteralItem::Entrypoint(declaration) => {
            if let Ok(kind) = selectable_kind(
                db,
                client,
                declaration.parent_type.item.0,
                declaration.name.item.0,
            ) {
                push(kind.dereference().with_span(declaration.name.location));
            }
        }
        IsoLiteralItem::Selectable(declaration) => {
            push(
                selectable_kind_of_declaration(declaration)
                    .with_span(declaration.name.location),
            );
            if let Some(selection_set) = declaration.selection_set.as_ref() {
                selection_set_kinds(
                    db,
                    client,
                    declaration.parent_type.item.0,
                    selection_set.item.reference(),
                    push,
                );
            }
        }
    }
}

fn selection_set_kinds<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &SelectionSet,
    push: &mut impl FnMut(WithSpan<SelectableKind>),
) {
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        let selection = selection.item.reference();
        let Ok(kind) = selectable_kind(
            db,
            client,
            parent,
            selection.name.item.0.unchecked_conversion(),
        ) else {
            return;
        };
        push(kind.dereference().with_span(selection.name.location));
        if let (SelectableKind::To(target), Some(nested)) =
            (kind.dereference(), selection.selection_set.as_ref())
        {
            selection_set_kinds(db, client, target, nested.item.reference(), push);
        }
    });
}
```

The walk follows `references_in_file` (`crates/isograph_compiler/src/references.rs:23-160`), which resolves the same names. It differs in three ways. It is keyed by `(client, iso_literal_text)` instead of `(client, path)`, so its spans are relative to the literal. It reads `selectable_kind` instead of `selectable_named` and `entity_named`. And the name in `field E.x` takes its kind from the declaration's own text (`selectable_kind_of_declaration`, `crates/isograph_compiler/src/schema.rs:394-402`), because the `to` clause is in the same literal.

`selectable_kind` is the right dependency. `selectable_named` returns a `Selectable` that holds `DefinitionLocation`, so it is `!=` whenever text is typed above a declaration in another file. `selectable_kind` re-invokes then, its result is `==`, and it backdates, so the token memo does not re-invoke. A missing entity needs no separate read: `selectable_kind` of a name on an entity that is not defined is `Err`.

The token memo reads it next to the parse:

```rust
// from crates/isograph_lsp/src/file_semantic_tokens.rs
#[memo]
pub fn lsp_semantic_tokens_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::SemanticToken>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    lsp_semantic_tokens(
        index,
        literals.iter().map(|(extraction, parsed)| LiteralTokens {
            start: extraction.iso_literal_start_index,
            tokens: parsed.tokens.as_slice(),
            selectable_kinds: selectable_kinds_in_literal(
                db,
                client,
                extraction.iso_literal_text.clone(),
            )
            .as_slice(),
        }),
    )
    .wrap_some()
}
```

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
pub struct LiteralTokens<'a> {
    pub start: IsoLiteralStartIndex,
    pub tokens: &'a [WithOptionalSpan<IsographSemanticToken>],
    pub selectable_kinds: &'a [WithSpan<SelectableKind>],
}
```

`lsp_semantic_tokens` and `lsp_semantic_tokens_with` take `impl IntoIterator<Item = LiteralTokens<'a>>` instead of the pair. Inside the loop over one literal's tokens, a `Peekable` over `selectable_kinds` is advanced with `next_if` when the kind's span equals the token's span. Every span in `selectable_kinds` is the span of a `FieldName` token of the same parse, and both lists are in source order, so the merge is one pass.

```rust
// from crates/isograph_lsp/src/semantic_tokens.rs
fn selectable_kind_modifier(kind: SelectableKind) -> Option<LspTokenModifier> {
    match kind {
        SelectableKind::Opaque => None,
        SelectableKind::To(_) => LspTokenModifier::To.wrap_some(),
    }
}
```

`LspTokenModifier` gains `To`, whose `SemanticTokenModifier` id is open question 2. The bitset of a token is `modifier_bits` of its positional modifiers chained with `selectable_kind_modifier` of its kind.

What the user sees: in `field Query.HomePage { viewer { Avatar } }`, `viewer` carries the `To` modifier and `Avatar` does not. With change 6 installed, VS Code colors `viewer` with the mapped scope. In Zed, `viewer` and `Avatar` look the same until the user adds the rule from the README.

Documents outside the project. A Markdown document from #1196 holds examples whose entities are not in the project, so resolving them would mark nothing, or would mark a name that happens to match the project's schema. The Markdown path passes an empty `selectable_kinds`. How the token memo tells a Markdown document from a host file depends on the shape of `document_iso_literals` after the #1196 cleanup, and open question 6 asks for it.

Cost, traced through pico:

- Typing inside literal `L` of file `A`. `parsed_iso_literal` runs on the new text, as today. `selectable_kinds_in_literal(client, new text)` is a new key and runs. Each `selectable_kind` it reads verifies `selectable_named`, then `source_selectable_definitions`, which re-invokes because `parsed_iso_literals_in_file(A)` changed. Each re-invocation walks every parsed item of every source file (`crates/isograph_compiler/src/schema.rs:319-350`) and backdates. The other literals of `A` keep their text and their memo.
- Typing above a literal. `selectable_kinds_in_literal` does not re-invoke. The encoding re-runs, as today.
- Typing above a declaration in file `B`. `selectable_named` is `!=`, `selectable_kind` is `==` and backdates. No token memo re-invokes.
- Adding `to User` to `field User.x` in `B`. `selectable_kind(User, x)` changes. Every literal that selects `User.x` gets new kinds, and the encoded tokens of each open file that holds such a literal change. The editor does not know about it, which change 5 handles.

The semantic tokens request is the first reader of the schema after a keystroke, because diagnostics wait for a debounce. Today that request reads the parse only. After this change it pays the per-key walk of `source_selectable_definitions` that validation pays later. Nothing has measured either. The change measures the request's latency on `demos/presidents` before and after, through `isograph lsp` over stdio, and reports the numbers in its PR.

Two alternatives for latency, not held:

- Return positional tokens at once and the modifiers after a refresh. The editor would draw every literal twice per edit, and the server would keep a second, partial result per document.
- Index the selectables of each entity once per change (`selectables_for_entity` exists, `schema.rs:252-294`) and look names up in it. That changes validation and hover too, and it belongs in its own doc if the measurement asks for it.

### 5. Refresh after a schema change

An editor requests semantic tokens for a document when that document changes. A change in file `B` that alters the kinds in file `A` leaves `A`'s tokens stale until `A` is edited. LSP's answer is `workspace/semanticTokens/refresh`, a request from the server that asks the editor to request tokens again for every open document.

Today only the proxy sends it, once, after it replays a reconnect (`crates/isograph_cli/src/lsp_proxy.rs:337-380`). The daemon sends no request to an editor, and it ignores every response (`crates/isograph_cli/src/state.rs:145-148`). The proxy forwards a request from the daemon to the editor (`lsp_proxy.rs:268-270`).

Held: when the diagnostics debounce fires, `handle` publishes diagnostics as today and, for each live session whose client sets `workspace.semanticTokens.refreshSupport`, returns one refresh effect. The debounce is armed by a change to a file (`crates/isograph_cli/src/state.rs:364`), so an idle server sends nothing.

```rust
// from crates/isograph_cli/src/event.rs
pub struct LiveSession {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub capabilities: lsp_types::ClientCapabilities,
    pub published_diagnostics: crate::diagnostics::PublishedDiagnostics,
    pub outstanding: std::collections::BTreeSet<lsp_server::RequestId>,
    pub next_daemon_request: u64,
}
```

```rust
// from crates/isograph_cli/src/effect.rs
#[derive(Debug)]
pub enum IsographEffect {
    LogHelloWorld,
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    RefreshSemanticTokens(Box<RefreshSemanticTokensEffect>),
    AssignClientId(AssignClientIdEffect),
    Timer(TimerEffect<TimerPayload>),
    WriteArtifacts(Box<WriteArtifactsEffect>),
}

#[derive(Debug)]
pub struct RefreshSemanticTokensEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub request: lsp_server::Request,
}
```

The request id is `isograph/semantic-tokens-refresh/{next_daemon_request}`, and `handle` increments the field. The proxy's ids start with `isograph-lsp/refresh/`, so an editor's response reaches the proxy's `proxy_requests` check only for the proxy's own requests and goes to the daemon otherwise, where `handle` ignores it as today.

A refresh after the debounce is often redundant: the editor already re-requested the document it edited. The second request is a memo hit. The alternative is to store each session's last encoded tokens per open path, as `PublishedDiagnostics` does, and refresh only when one changed. That alternative still refreshes after nearly every edit, because an edit changes the encoded tokens of its own document, and it adds per-session state. Open question 7.

### 6. Editor contributions

VS Code, in `vscode-extension/package.json`:

```json
{
  "contributes": {
    "semanticTokenModifiers": [
      {
        "id": "to",
        "description": "A selectable declared with `to`, whose target is a named entity."
      }
    ],
    "semanticTokenScopes": [
      {
        "scopes": {
          "property.to": ["entity.name.type"]
        }
      }
    ]
  }
}
```

The id and the scope are placeholders for open question 2. The selector names the custom modifier, so it does not touch the TypeScript server's tokens. `constant` from change 2 needs no contribution. A VS Code selector matches a token that has at least the selector's modifiers, and the match with the most modifiers wins (`match` in `tokenClassificationRegistry.ts`), so the extra `constant` does not stop `variable.defaultLibrary.readonly` from reaching `support.constant`.

Zed, in `zed-extension/README.md` under "Coloring of iso literals", next to the `semantic_tokens` setting:

```json
{
  "global_lsp_settings": {
    "semantic_token_rules": [
      {
        "token_type": "property",
        "token_modifiers": ["to"],
        "style": ["type"]
      }
    ]
  }
}
```

Neither config has been checked in the editor UI. The change checks both by hand on `demos/presidents` and says so in its PR.

## Not proposed

- An `unresolvedReference` token type, as rust-analyzer emits and Zed's docs use as an example. Diagnostics already underline an unknown name. Open question 4.
- `deprecated`. Nothing in i2 marks a selectable deprecated. A GraphQL plugin would read `@deprecated`, and an iso `@deprecated` directive would need validation to accept it. When `Selectable` carries the fact, the standard `deprecated` modifier and a diagnostic with `DiagnosticTag::Deprecated` (which VS Code draws as strikethrough regardless of the theme) are the two channels.
- `readonly` on selections. Every selection is read. `refactors/pending/runtime/mutable-state.md` lists a `@mutable` field as open, and a highlight for it waits on that design.
- `range` and `full/delta` requests. A host file holds few literals, and the encoded vec for a file is a memo. Nothing has measured a need.
- A TextMate injection grammar in the VS Code extension that removes the template string scope inside `iso(...)`. It would locate literals with a second regex next to `EXTRACT_ISO_LITERAL`, it would do nothing for Zed, and the server can cover the remaining characters itself (open question 8).
- `editor.semanticHighlighting.enabled` in the extension's `configurationDefaults` for TypeScript. It would also turn on the TypeScript server's semantic tokens for a user whose theme does not, which changes how their TypeScript looks.

## Related: the docs site

The docs site highlights code blocks with Prism (`docs-website/docusaurus.config.ts:174-177`). A hand-written Prism grammar for iso was closed in #1195 because it is a second definition of iso highlighting. The option that keeps one definition is to highlight at build time with the real parser: a remark or rehype plugin runs `parse_iso_literal` (through a wasm or napi build of `isograph_parser`, or through the `isograph` binary) and writes one span per positional token, with a class named after the LSP type. The schema layer does not apply, for the reason given for Markdown documents. This is a separate doc if the owner wants it.

## Open questions

1. Server vs client. Held: no distinction, because every reading of it encodes the origin of a definition or a fact (fetching) that the model does not have. If the owner wants one, which fact of the selectable, other than its origin, should the source trait expose and the mental model name?
2. The id of the custom modifier for `SelectableKind::To`, and the TextMate scope that VS Code maps it to. Held: id `to`, after the iso keyword and the variant, and scope `entity.name.type`, so that a selection that leads to an entity takes the color of an entity name. Alternatives for the id: `namedTarget` (after "a selectable whose target is the named entity", `mental-model.md:226`), `pointer` (upstream's former keyword). Alternatives for the scope: `variable.other.object.property`, which TypeScript's grammar gives to `b` in `a.b.c` but which most themes color like any property.
3. `true`, `false` and `null`. Held: `variable` with `readonly`, `defaultLibrary` and `constant`, which reaches `support.constant` in VS Code and `constant.builtin` in Zed with no configuration. Alternatives: `keyword`, which reaches `keyword.control` (the color of `if` and `return`) and adds no modifiers; `enumMember`, which GraphQL servers use for enum values and which states something false about `null`.
4. Unresolved names. Held: diagnostics only, and an unresolved name keeps its positional token. Alternative: a custom `unresolvedReference` type or modifier, which costs a second mapping in each editor and repeats the underline.
5. Aliases. Held: record the alias as `FieldName(Declaration)` through `ItemCursor::peek_kind_after_next`, a two-item lookahead that `SafePeekable` provides by cloning its inner iterator. Alternative: record the alias as `FieldName(Reference)` like the name, which states a false fact about the alias and needs no new primitive.
6. Markdown documents and the schema layer. Held: a Markdown document gets positional tokens only. The memo that knows a document is Markdown is part of #1196's cleanup, so this change waits for #1196 to merge and reads whatever that memo exposes.
7. When the daemon sends `workspace/semanticTokens/refresh`. Held: once per diagnostics debounce to each client that supports it. Alternative: store each session's last encoded tokens per open path and refresh only when one differs.
8. Written commas. Held: a written comma records `Comma` with its span and maps to `operator`, like the other punctuation. That needs the formatter's spanless `Comma` marker to become a different variant or a different list, which is the open item on the spanless `Comma` in the backlog. Alternative: leave written commas in the host's string color.
9. Changes 4 to 6 as a whole. They add a schema read to every semantic tokens request and the daemon's first request to an editor, for one modifier that is visible only after change 6 in VS Code and after a user rule in Zed. Held: build them, measure latency on `demos/presidents` as change 4 states, and drop the layer if the request slows down visibly. Alternative: ship changes 1 to 3 only.
