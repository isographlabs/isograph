# Which words of iso are keywords and which are directives

This doc decides which facts a literal states with a keyword, such as `to`, and which with a directive, such as `@disposable`. It decides only the text of literals. Nothing in it is approved or implemented.

The recommendation has three steps:

1. A description is written as `/// text` in front of what it describes.
2. `@readonly`, `@source` and `@provided` go, because nobody needs to write them.
3. The words that are left, `disposable` and `global`, become keywords. Every word of the language is then a keyword, and `@name` is always a name that a project or a plugin declares.

Step 3 needs step 1. If descriptions stay directives, no directive becomes a keyword. Step 2 is right in both cases.

## What exists

Keywords: `field`, `fn`, `entity`, `struct` and `enum` start a declaration. `to` stands before the target type of a field. In a selection set, `when` stands before a variant, `match` before a field or after the `=>` of an arm, `fn` before parameters and `=>`, and `_` is the arm for all other variants. None of these words is reserved, because the parser looks at the place and at what follows. Only `true` and `false` cannot be the name of a parameter.

Directives ([directive_set.rs](../../../crates/isograph_compiler/src/directive_set.rs), [directives.rs](../../../crates/isograph_compiler/src/validation/directives.rs)):

- `@disposable` on a `field`: the function returns a pair of the value and a cleanup.
- `@global` on a parameter: the app passes the value where it starts a page, and a selection does not pass it.
- `@id` on a key of a struct: the function of each field on the struct receives this key as `self`.
- `@description(text)` on a declaration, a key, a variant or a parameter: the text is shown on hover and is a comment in the generated types.
- `@source(file, position)` on a declaration or a variant: go to definition opens this place.
- `@readonly` on an `entity`, `struct` or `enum`: rename is refused, the declaration comes before the others of its name, and its type parameters can have the name of a type.
- `@provided` on an `entity`: the host language has the type.

A selection and a `fn` accept no directive. The demos contain 77 `@description`, 11 `@disposable`, 10 `@global` and 2 `@id`. Only `built_ins.iso` and tests contain `@readonly` and `@provided`, and only tests contain `@source`.

## The independent choices

The feature decides the first five:

1. What the fact is about: a field, a type, a key, a variant, a parameter, a selection or a `fn`.
2. Who defines the word: the language, or a project or a plugin.
3. What the fact changes: types and behavior, or only what the editor and the generated comments show.
4. What follows the word: nothing, constants, or a name, a type or selections.
5. Whether the order of several facts matters.

The language decides the others:

6. The form: a keyword, `@name`, or a syntax of its own.
7. The place of a keyword: in front of what it is about, or after it.

One combination is forced. The parser cannot know the names of projects and plugins, so these names need a mark. In all other cases the form is free, and `to Term` and `@disposable` show it: both say what the function of a field returns.

## The rule for the form

A rule can use one of the choices 2, 3 and 4.

What follows the word (choice 4) is the rule of today. A word is a keyword if a name, a type or selections follow it, and a directive if nothing or constants follow. It has no exception, the parser and the checks share it, and keeping it costs nothing.

What the fact changes (choice 3) is not a usable rule. `@component` changes the type and still needs the mark. `@readonly` is a message to the editor and also decides which definition counts. `@noInline` has one answer if it changes only the size of the generated code, and another one if it changes how often a function runs.

Who defines the word (choice 2) is one question, and each feature has one answer: every word of the language is grammar, and `@name` is a name that something declares.

Choice 2 is better than choice 4 as soon as authors define directives, which is a [decided goal](build-time-transforms.md):

- Under the rule of today, the language and the authors share one set of names. An author cannot define `@global`. If the language later gets `@canonical`, a project that has its own `@canonical` breaks.
- One list then contains two kinds of things. The order of `@component @logged` matters, because one transform receives the result of the other. The order of `@disposable @global` has no meaning.
- `@name` can work like every other name: the compiler reports a name that is not defined, and go to definition leads to its declaration. For `@disposable` there is no declaration.

TypeScript has this rule: `readonly` and `async` are keywords, and the expression after `@` [must be a function](https://www.typescriptlang.org/docs/handbook/decorators.html). Kotlin has 29 [modifier keywords](https://kotlinlang.org/docs/keyword-reference.html) that can still be names elsewhere. Rust (`#[repr]`), Swift (`@escaping`) and GraphQL (`@skip`) use the mark for words of the language too.

## Step 1: descriptions

`@description` comes first, because it is the most frequent directive and the only one with arguments that authors write. As a keyword, `description("…")` is the directive without its mark and with the same rules. In TypeScript, Kotlin, Rust and Swift, documentation is a comment. In GraphQL, it is a string.

```iso
enum TermEnd @description("How the president left office.") {
  Completed @description(
    "The president served until the scheduled end of the term."
  )
  Resigned(Resignation) @description("Nixon resigned on August 9, 1974.")
}
```

```text
/// How the president left office.
enum TermEnd {
  /// The president served until the scheduled end of the term.
  Completed
  /// Nixon resigned on August 9, 1974.
  Resigned(Resignation)
}
```

Better: the text needs no quotes, no `\"` and no brackets, and it can have several lines. An unfinished `@description("The clock` opens a bracket that takes the items after it, and a line cannot do that.

The costs:

- `//` has no meaning for the compiler, and `///` has one. Somebody who writes `//` by mistake gets no description and no error.
- `///` needs a token of its own, which the parser reads in front of a declaration, a key, a variant and a parameter. In all other places it is an error, also in front of a `fn`. Its line break must not end the item.
- A parameter with a description needs a line of its own, so its list cannot be on one line. The formatter has no layout for a comment inside brackets yet.
- In a `.iso` file, the text of a declaration has to start at its `///`. Today it starts at the keyword (`standalone.rs`).
- The overloads in `iso.ts` compare the start of a literal with `'field Root.term'`. The type `MatchesWhitespaceAndString` has to skip lines with `///`. I tested such a type with TypeScript 5.6.3. The regular expressions of the Babel and SWC plugins already skip them as comments.

The other candidate is a string, as in GraphQL. In front of an item, `"How the president left office."` hides the first word from all code that looks for the keyword. After an item, as in `start: Year "A calendar year"`, it needs a rule for a string on the next line. In both places it needs escapes.

## Step 2: three directives that nobody writes

- `@readonly`: the compiler knows which declarations are its own, because they are in the file `built_ins.iso`. Its three readers can ask for the file (`declaration_index.rs`, `declaration.rs`, `rename.rs`).
- `@source`: it is for iso text that a tool generates from another file. A plugin returns values and not iso text, and it gives the place with `entity_location` and `field_location`. The struct `SourcePosition` exists only for this directive.
- `@provided`: the compiler has a list of the six types that the host language provides, and the directive is an error on every other type. An `entity` in a `.iso` file is then correct if it is in this list.

```iso
entity String @readonly @provided @description("A piece of text.")
```

```text
/// A piece of text.
entity String
```

`@readonly` and `@source` are needed again if a tool that is not a plugin writes `.iso` files. They would then be keywords.

After the steps 1 and 2, no word of the language has arguments. The code that reads the arguments of a directive into Rust values, about 130 lines, has no reader left. It is needed as long as `@description` or `@source` exists.

## Step 3: `disposable` and `global`

```ts
export const neighbor = iso(`
  field Root.neighbor(
    termId: TermId @description("The term whose neighbor is returned.")
    side: Neighbor
    cache: ResponseCache @global
  ) to Option<Term> @disposable @description(
    "The demo returns None before Washington and after Nixon."
  )
`)(({ parameters: { termId, side, cache } }) => …);
```

```text
/// The demo returns None before Washington and after Nixon.
field Root.neighbor(
  /// The term whose neighbor is returned.
  termId: TermId
  side: Neighbor
  cache: ResponseCache global
) to Option<Term> disposable
```

The keyword stands where the directive stands today. Only `@`, `=>`, a separator, a closing bracket or the end can follow there, so no name becomes reserved. A key can still be called `global`. A keyword has one place, so it cannot be written twice.

A keyword in front, as in `disposable field Root.term`, is seen first. It costs more, because the Babel and SWC plugins, the splitting of a `.iso` file and the overloads in `iso.ts` read the first word. In front of a parameter, `global cache: ResponseCache` costs nothing extra, because `global` is the keyword only if a name follows.

The costs:

- Typing mistakes. I ran both forms. `@disposible => { … }` gives "`field` declarations do not accept the directive `@disposible`", and the selections are still checked. `disposible => { … }` gives "Expected the end of the declaration, found identifier", and they are not. The parser has to report an unknown word in this place, skip it and go on.
- Completion offers directives after `@` and offers no keyword anywhere. It has to offer `disposable` and `global`. Hover needs a node for each, as `LoadableKeyword` is for `fn`.

`@id` does not decide anything here. [global-variables.md](../../past/runtime/global-variables.md) proposes to delete it. If it stays, it becomes a keyword by the same rule.

## What the rule says about other proposals

- Keywords: `canonical` ([canonical-fetch.md](canonical-fetch.md)), `default` on a variant ([default-values.md](default-values.md)), `if` ([conditional-selections.md](../conditional-selections.md)) and `noInline`.
- Names with `@`: `@component` and every other transform of an author or a plugin.

```text
field Pet.PetCard disposable @component @logged => {
  name
}
```

A plugin defines no keyword. In its API, `@global` and `@id` are already ordinary fields, `FieldParameter::source` and `Struct::id`.

## What does not depend on this decision

`DisposableDirectiveSet`, `DisposableDirectiveParameters`, `EmptyDirectiveSet` and `IdDirectiveParameters` contain no information. `enum SelectableDeclarationDirectiveSet { Disposable, None }` is enough for a field, with either syntax. So this cleanup is no reason for or against a keyword.

## The strongest argument against the recommendation

The rule of today is also one question, and the parser and the checks already share it. It costs nothing, its errors for typing mistakes are better, and the problems of the shared names start only when an author can define a directive. The new rule needs a new syntax for descriptions first.

The answer is that the goal of author-defined directives is decided, and that the names of the language have to leave `@` before the first author uses it. This answer needs step 1. If `@description` stays, `@` contains a word of the language in any case, the new rule has an exception in 77 of 100 places, and moving two words is not worth a second form.

## Questions for the owner

Question 1 decides question 2, and question 2 decides questions 3 and 4. Question 5 is independent.

1. Is a description written as `/// text`, or does it stay `@description("…")`? If it stays, no directive becomes a keyword, and questions 2 to 4 are gone.
2. Is every word of the language a keyword, and is `@` only for names that a project or a plugin declares?
3. Do `disposable` and `global` stand after the type, as here, or in front?
4. Only if `@id` stays: which word marks the ID? `id: TermId id` has one word with two meanings.
5. Will a tool that is not a plugin write `.iso` files? If not, `@readonly` and `@source` go. `@provided` can go in both cases, unless fields of plugins are declared in iso text, as in a sketch in [runtime-model.md](../runtime/runtime-model.md).
