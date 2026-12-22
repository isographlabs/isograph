# Standalone `.iso` files

This proposal lets an author put several structs and enums in one file. Isograph discovers the file through the project configuration. The app never imports it. The current compiler skips `.iso` files.

## What does the author write?

Today the photo demo would need one TypeScript call per declaration.

```ts
// from src/photos.ts
import { iso } from './__isograph/iso';

iso(`struct PhotoId(String)`);
iso(`struct Photo { id: PhotoId }`);
iso(`
  enum Decision {
    Unreviewed
    Keep
    Reject(String)
    "The photographer records why the photo was rejected."
  }
`);
```

The author replaces that file with `src/photos.iso`. The first line below identifies the file for this document. The file begins with `struct`.

```text
// from src/photos.iso
struct PhotoId(String)

struct Photo {
  id: PhotoId
}

enum Decision {
  Unreviewed
  Keep
  Reject(String)
  "The photographer records why the photo was rejected."
}
```

The author includes `src/**/*.iso` alongside `src/**/*.ts` and `src/**/*.tsx` in [`source_files`](../../../demos/presidents/isograph.config.json#L2). A glob that already matches the file needs no change.

The [review field](../runtime/mutable-state.md) stays in TypeScript. Its resolver still reads `self.id` and the app still imports `PhotoId` and `Decision` from `./__isograph/types`.

The compiler resolves names across all configured files. A declaration may refer to one in another file or later in the same file. Moving a declaration preserves its name and generated type. Leaving the original in place produces the usual duplicate declaration error. Files introduce no namespaces or import order.

## Which declarations belong here?

- A `struct` or `enum` supplies its entire definition in iso. Wrappers, records, generic parameters, variant payloads and descriptions work as they do inside a literal. A record can refer to an opaque entity declared elsewhere.
- An opaque `entity` needs a host type. A `field` needs a resolver, including a field with a `to` target. Both stay in the host file. A diagnostic on the keyword explains which part requires host code.
- An `entrypoint` has no resolver. Its host expression gives the app a reference to the generated plan through [Babel](../../../libs/isograph-babel-plugin/compileTag.js#L17-L69) or [SWC](../../../crates/swc_isograph_plugin/src/lib.rs#L236-L246). An entrypoint stays embedded so the app can keep that binding.

## What should the editor do?

Go-to-definition on `Photo` in `review.ts` opens `photos.iso` at the name. Hover on `Decision.Reject` shows the variant description. If the author deletes the closing brace of `Photo`, the editor reports the missing brace and still resolves `Decision`.

The [CLI](../../../crates/isograph_cli/src/format.rs#L92-L134) and [editor](../../../crates/isograph_cli/src/adapter.rs#L405-L438) share one formatter. Standalone declarations start at column zero with one blank line between them. The formatter keeps the file’s line endings and leaves malformed declarations intact. The [renderer](../../../crates/isograph_parser/src/layout.rs#L59-L106) measures groups at zero indentation and omits the initial newline that an embedded literal needs.

## How does one file become several declarations?

[Upstream discovery](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_compiler/src/read_files.rs#L16-L35) selects JavaScript and TypeScript files. Its [parser](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_parser/src/parse_iso_literal.rs#L43-L99) consumes one declaration per literal. In i2 the [project filter](../../../crates/isograph_cli/src/watch.rs#L201-L212) should admit configured `.iso` files directly. [Extraction](../../../crates/isograph_compiler/src/iso_literals.rs#L18-L49) can then choose between a standalone document and host calls by file extension.

Each declaration starts on a new line. The parser recognizes a line beginning with `struct` or `enum` followed by a name on that line, even after an unmatched opening brace. A key written as `struct: String` and a variant named `enum` remain valid. The [lexer](../../../crates/isograph_parser/src/token_kind.rs#L177-L196) keeps multiline descriptions intact. An unterminated block string consumes the remaining text because an apparent header could be prose.

A blank file has no declarations. The parser preserves malformed text for diagnostics and recognizes unsupported declarations at the top level, including `field<T> Page<T>.size`. An unfinished `struct Photo` still declares a struct with a missing body.

Extraction keeps the starting byte offset of each declaration. Only its text keys the [parse memo](../../../crates/isograph_compiler/src/iso_literals.rs#L9-L49). Moving a declaration preserves the parse and changes the file offset used by the editor. Separator whitespace belongs to neither range. Each declaration uses the existing resolution paths. Host checks such as missing exports apply only to embedded calls.

## What does TypeScript generate?

[Type generation](../../../crates/typescript_artifacts/src/lib.rs#L56-L100) includes every struct and enum in `types.ts`. Only embedded calls need [overloads in `iso.ts`](../../../crates/typescript_artifacts/src/iso.rs#L75-L85). Moving the three declarations above removes their three `void` overloads. No artifact imports `photos.iso`. A project containing only standalone types still gets the usual `types.ts`, `iso.ts` and `tsconfig.json`, with no field or entrypoint artifacts. With zero overloads, `iso.ts` also drops the unused `MatchesWhitespaceAndString` import.

## How would we verify the change?

The migration above should preserve `types.ts`, the execution plan and every field artifact byte for byte. The current compiler already produces identical artifacts when those three calls move to a separate TypeScript file. The proposed migration to `.iso` should change only `iso.ts`.

The editor check opens both files, removes a brace, checks navigation to the later declaration, then restores the brace. The same project should format identically from the CLI and editor. [VS Code](../../../vscode-extension/src/languageClient.ts#L37-L44) and [Zed](../../../zed-extension/extension.toml#L9-L11) both need to recognize the file and start the language server.
