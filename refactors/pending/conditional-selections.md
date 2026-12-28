# A conditional selection is a step that runs only when a predicate holds

This doc is under discussion. Nothing here is implemented, and this doc changes no code. The code this doc reads is `4810d1ab4`.

The owner set the requirement in these words: "We should have a doc that essentially allows us to do if statements in the literals and select things conditionally. You might imagine that you have an input which is some sort of union of A or B, and if we pass A, then we want to fetch name, and if we pass B, then we want to fetch email." About the mechanism the owner said: "No, it would be doing it at runtime", and "We just construct the name field, which is just a constructor, if it matches some predicate."

Four positions stand and are not reopened here. Arguments are positional and have no `$` ([positional-arguments.md](../past/positional-arguments.md)). A selection set is a namespace of aliases without duplicates ([selection-set-namespace.md](../past/selection-set-namespace.md)). The runtime and the generated code know nothing about the values that fields return, and the model has no network protocol ([isograph-standards.md](../../docs-website/docs/design-docs/isograph-standards.md), "Layers"). An invalid construct breaks only what depends on it (isograph-standards.md, "Validate on demand"). Every literal in this doc is written in the syntax that [positional-arguments.md](../past/positional-arguments.md) holds.

## The model

Constructing a field on a record is a step, and a step is one call of the field's function. A conditional selection is a selection whose step the runtime runs only when a predicate holds. A predicate is a function that the user writes. It takes the values of arguments and returns a boolean. The runtime substitutes the arguments, calls the predicate, and reads nothing but the boolean.

The plan has every step. The compiler chooses nothing, and the plan has no construct for a branch. A step gains a guard, which names the predicate, its arguments and the result that the call must have. A step whose guard does not hold is not constructed, and neither is a step that only such steps need. The object of a reader does not have the property of a selection whose guard does not hold.

The question "is this value an A or a B" is the predicate. The framework has no notion of a member of a union.

## What the user writes

```tsx
// from demos/presidents/src/HomePage.tsx, an example; the demo is not changed by this doc
type ByName = { readonly kind: 'Name' };
type ByEmail = { readonly kind: 'Email' };
export const ContactBy = iso(`entity ContactBy`)<ByName | ByEmail>();

export const isByName = iso(`
  predicate isByName(by: ContactBy!)
`)((by): by is ByName => by.kind === 'Name');

export const Contact = iso(`
  field User.Contact(by: ContactBy!) {
    if isByName(by) {
      name
    } else {
      email
    }
  }
`)(({ data }) => ('name' in data ? data.name : data.email));

export const Page = iso(`
  field Root.Page(by: ContactBy!) {
    viewer {
      Contact(by)
    }
  }
`)(({ data }) => data.viewer.Contact);

const loadPage = iso(`loadable(by: ContactBy) Page(by)`);
loadPage({ kind: 'Name' });
```

The union of A or B is the backing type of the entity `ContactBy`, which only the user's TypeScript knows. `loadPage({ kind: 'Name' })` constructs `User.name` and `User.Contact` on the viewer and does not call the function of `User.email`. `loadPage({ kind: 'Email' })` constructs `User.email` and `User.Contact` and does not call the function of `User.name`.

The second example nests. Its first selection of `Contact` is inside a condition, inside the selection set of a field with `to`, and it passes the parameter on. Its second selection of `Contact` passes a literal.

```tsx
// from demos/presidents/src/HomePage.tsx, an example; the demo is not changed by this doc
export const FriendsPage = iso(`
  field Root.FriendsPage(by: ContactBy!) {
    viewer {
      friends {
        if isByName(by) {
          Contact(by)
        }
      }
      bestFriend {
        Contact({ kind: "Email" })
      }
    }
  }
`)(({ data }) => friendsPage(data));
```

On each friend, `Contact` and `name` are constructed when `isByName` holds for the entrypoint's argument, and nothing is constructed otherwise. On the best friend, the runtime calls `isByName` with the object `{ kind: 'Email' }` from the literal, so `email` is constructed and `name` is not. A value known only at run time and a value written as a literal go through the same call.

## Upstream

Upstream has no conditional selection. A selection's directive set is `@loadable`, `@updatable` or nothing (`../isograph/crates/isograph_lang_types/src/selection_directive_set.rs:7-20`), and upstream has no `@skip` and no `@include`. Two things in upstream are close.

- Upstream has `as<Concrete>` fields. Upstream adds a field such as `asAdItem` to an abstract type for each concrete type (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:375`), with a nullable target (`:379-389`). The field reads `__typename` and `__link` (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:1565-1588`), and its generated resolver is `({ data }) => data.__typename === "AdItem" ? data.__link : null` (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:251`). The runtime calls that resolver as the `condition` of the linked field while it reads (`../isograph/libs/isograph-react/src/core/read.ts:652-703`). The reader's type is the nested object or `null` (`../isograph/demos/pet-demo/src/components/__isograph/NewsfeedItem/NewsfeedAdOrBlog/param_type.ts:11-22`).
- Upstream has `@loadable`. The value of the selection is a function, and the field is constructed when the user's code calls it (`LoadableField`, `../isograph/libs/isograph-react/src/core/reader.ts:171`, and the generated type at `../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:232`).

So upstream's one condition is a predicate that the compiler generates, on the data of a record, and the false case is `null`. This doc deviates in three ways. The user writes the predicate, because the framework here knows no `__typename` and no other fact about a value. The predicate reads arguments and never a record, because a field's value can be a promise and the runtime cannot wait for one. The false case is an absent property, for the reason in "The plan and the runtime".

## Today

A selection set holds selections and nothing else, and a selection has no condition.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    pub selection_set: Option<ReaderSelectionSet>,
}
```

`runPlan` in `libs/isograph-runtime/src/executionPlan.ts` runs every step of a plan, and `selectionData` gives a reader's object every alias of its selection set. The planner rejects a field that declares variables (`declared_field_without_variables` in `crates/isograph_compiler/src/execution_plan.rs`). A condition that reads a parameter therefore reaches a plan only after change 5 of [positional-arguments.md](../past/positional-arguments.md).

## The plan and the runtime

A condition is one call of a predicate and the result that the call must have. Its arguments are composed by the compiler exactly as the arguments of a step are (section 7 of [positional-arguments.md](../past/positional-arguments.md)), so each is a constant or a position in the entrypoint's field, and a condition means the same thing in every record plan of one execution. A guard is a list of alternatives, and each alternative is a list of conditions. A guard holds when every condition of at least one alternative has its expected result. `null` is the guard that always holds.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after: the new types, and the property that every step type and `Selection` gain
type Condition = {
  readonly predicate: (...parameters: never) => boolean;
  readonly args: Args;
  readonly expected: boolean;
};

type Guard = ReadonlyArray<ReadonlyArray<Condition>> | null;

// on each of the four step types and on `Selection`
  readonly guard: Guard;
```

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs: the `steps` of the record plan of `viewer` in Root.Page; the step of User.email differs from the step of User.name in `field` and in `expected: false`
{
  kind: 'ConstructOpaqueField',
  field: User__name__resolver,
  args: [],
  guard: [[{ predicate: isByName__predicate, args: [{ kind: 'Variable', index: 0 }], expected: true }]],
  data: null,
},
{
  kind: 'ConstructOpaqueField',
  field: User__Contact__resolver,
  args: [{ kind: 'Variable', index: 0 }],
  guard: null,
  data: [
    { alias: 'email' as SelectionName, valueIndex: 0, guard: [[{ predicate: isByName__predicate, args: [{ kind: 'Variable', index: 0 }], expected: false }]] },
    { alias: 'name' as SelectionName, valueIndex: 1, guard: [[{ predicate: isByName__predicate, args: [{ kind: 'Variable', index: 0 }], expected: true }]] },
  ],
},
```

The runtime gains these lines. `substitute` returns a list here, as it does after change 5 of [positional-arguments.md](../past/positional-arguments.md).

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
function holds(guard: Guard, variables: Variables): boolean {
  return (
    guard == null ||
    guard.some((alternative) =>
      alternative.every(
        ({ predicate, args, expected }) =>
          (predicate as (...parameters: ReadonlyArray<JsonValue>) => boolean)(
            ...substitute(args, variables),
          ) === expected,
      ),
    )
  );
}

// in `runPlan`, the first statement of the loop over the steps
    if (!holds(step.guard, variables)) {
      values.length += valueCount(step);
      continue;
    }

// in `selectionData`, which gains the parameter `variables`
  for (const { alias, valueIndex, guard } of selectionSet) {
    if (holds(guard, variables)) {
      data[alias] = values[valueIndex];
    }
  }
```

`valueCount` returns 1 for a step of a field without `to`. For a step of a field with `to` it returns the number of values that the step appends, which is 1 when `selectedWithoutSelectionSet` is true, plus the length of `nested().selectionSets` when `nested` is not null. A skipped step leaves that many positions empty, so every `valueIndex` keeps its meaning. A skipped step calls no function and adds no cleanup.

The object of a reader has a property only when the guard of its selection holds. The alternatives are `null` and `undefined` as the value of the property. `null` is upstream's choice. This doc holds the absent property, because a field can return `null`, and a reader must be able to tell that value from a field that was not constructed. The guard on the selection is needed in addition to the guard on the step. A step that runs for the sake of another reader must not appear in the object of a reader whose own condition is false.

The compiler writes the guards as follows.

- A selection as written holds the condition of each `if` and `else` block that it is inside of. All of them must have their expected result, so a selection as written has one alternative.
- The guard of a step is the union, over every selection that needs the step, of the guard of the step that reads the selection, with the conditions of the selection added to each alternative. A selection of a selection set in the record plan key adds the guard that the key holds for it. The planner computes the guards after the walk of one record, from the last step to the first, because a step that reads a selection comes after the step of that selection.
- A step that some selection needs without a condition, from a step that always runs, has the guard `null`. `name` selected once under a condition and once without one is one step that always runs.
- When a selection of a field with `to` has a nested selection set, each selection of the nested selection set gets the guard of the step that reads the outer selection, with the conditions of the outer selection added. The record plan key holds the nested selection set with these guards.
- The planner removes duplicate conditions and duplicate alternatives and simplifies nothing else. It evaluates no predicate.

The second and the fourth rule make the skipping exact. Take `if isAdmin(role) { AdminPanel }`, where `AdminPanel` reads `user { secrets }`, and another reader that reads `user { name }` without a condition. The step of `user` always runs. The selection of `secrets` has the guard of `AdminPanel` in the record plan key of the user, so the function of `secrets` is not called when `isAdmin` does not hold.

In the compiler, `ExecutionPlanStep` gains `guard: Guard`, and `PlanSelectionSet` maps an alias to a `PlanSelection`, which holds the `ValueIndex` and a `Guard`. `Guard` is `BTreeSet<BTreeSet<Condition>>` in a newtype, and section 3 writes `Condition`. A guard with an empty alternative always holds, and the printer writes it as `null`. The planner never builds a guard without an alternative.

`expected` is a `bool`, and [rust-standards.md](../../docs-website/docs/design-docs/rust-standards.md) asks for an enum in place of a `bool`. Its two cases are that the predicate must return `true`, for a selection in an `if` block, and that it must return `false`, for a selection in an `else` block. It is compared with the boolean that the predicate returns and has no other meaning. This is open question 3.

A record plan key keeps its shape, the entity and the composed selection sets. One key covers every outcome of every predicate. The text that is hashed into the file name of a record plan writes the guard after the selection. It writes `?`, then the alternatives separated by `|`, the conditions of one alternative separated by `&`, and each condition as the predicate's name and its arguments in the form of section 5 of [positional-arguments.md](../past/positional-arguments.md), with `!` before a condition whose expected result is `false`. The nested selection set of `friends` in the second example is `{Contact($0)?isByName($0)}`. The characters `?`, `|`, `&` and `!` occur nowhere else outside a quoted string, so two different keys have different texts. Sorting needs no rule of its own, because `Guard` and `Condition` derive `Ord`.

A predicate is called once for each guard that names it, on each record. The alternative is a table of conditions per execution, evaluated once. This doc holds the repeated call, because it adds no state to the runtime, and it requires that a predicate is a pure function of its arguments.

The other design for skipping keeps the guard on selections only and lets the runtime find the needed steps, with a pass from the last step to the first before each run of a plan. It needs no guard on a step and no guards in a record plan key, so more record plans are shared. It costs a pass per record and a runtime that computes which steps are needed, where under the held design the generated plan states it. This is open question 6.

## 1. What a predicate is, and who writes it

Something must decide at run time whether the value is an A or a B, and the runtime does not inspect values.

- Option (a) is a function that the user writes, declared in an iso literal so that the compiler can import it, as it imports a field's function. The runtime calls it and reads the boolean. The user's TypeScript knows that `ContactBy` is `ByName | ByEmail`, and the framework does not. The runtime executes `predicate(...substitute(args, variables)) === expected`.
- Option (b) is a set of tests that the language defines, such as equality with a literal, a test for `null`, or a test of a tag that a union type carries by construction. The runtime executes the comparison itself, `value === 'name'` or `value.tag === 'ByName'`. The runtime then knows the representation of a value of an entity, whose backing type is the user's. The equality test also needs literal types, which i2 does not have, and the tag needs a union annotation with a defined representation, which [language/iso-type-annotations.md](../past/language/iso-type-annotations.md) plans for `to` and has not settled.
- Option (c) is a field of the parameter's entity, `field ContactBy.isByName`, whose value the runtime tests. The runtime would read the value that a field returns, which the invariant forbids, and that value can be a promise.

This doc holds (a). The owner said "some predicate", and (a) is the only option under which the runtime learns nothing about a value. Under (a), equality with a literal is a predicate with two parameters, `if equals(mode, "compact")`, and needs nothing from the language.

A predicate is declared as `predicate name(parameters)`, with the parameter list of a `field` and at least one parameter. Its name is global, as an entity's name is. A condition calls it with the argument list that a selection has, so a condition's arguments are variables of the enclosing field and literals. A condition therefore reads parameters and literals and can never read the value of a field. The alternative form is `predicate ContactBy.isByName`, a name on the entity of the one value that it tests. That form fits the regular expression of the two transforms unchanged apart from the keyword, and it cannot take a second argument. This is open question 2.

A predicate is a third kind of definition next to an entity and a selectable, and `mental-model.md` gains it. The generated `iso.ts` gains one overload per predicate, with the prefix `predicate isByName` and the following type, which keeps a type guard.

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after
export type PredicateWithParameters<TParameters extends ReadonlyArray<unknown>> = <
  TPredicate extends (...parameters: TParameters) => boolean,
>(
  predicate: TPredicate,
) => TPredicate;
```

## 2. The syntax in the literal

- Option (a) is an `if` block in a selection set, with an optional `else` block. A block holds any number of selections and further blocks.
- Option (b) is a directive on a selection, `name @if(isByName, by)`. Under positional arguments an identifier in value position is a variable, so the predicate's name needs a form of its own inside the directive. `ValueDeserializer` rejects a variable today. A group of selections repeats the directive, and nothing says that two directives are opposites.
- Option (c) is a suffix on a selection, `name if isByName(by)`. It has the costs of (b) without the directive.

This doc holds (a), which is the owner's "if statements in the literals". The grammar change is exactly this.

```text
// from crates/isograph_parser/src/selections.rs, the grammar that this file implements, before and after
before:  selection_set := "{" [ selection { separator selection } ] "}"
after:   selection_set := "{" [ item { separator item } ] "}"
         item          := selection | conditional
         conditional   := "if" identifier arguments selection_set [ "else" selection_set ]
         predicate     := "predicate" identifier variable_declarations
```

An item that starts with the identifier `if` followed by another identifier is a conditional. Today that input is an error, because `parse_selection` reads `if` as the name of a selection and the rest of the item is reported as unexpected. No literal that is valid today changes its meaning, and a field named `if` can still be selected. `else` stands on the line of the closing brace of the `if` block, because a line break at the top level of a selection set ends an item. No token is added.

The parser's `SelectionSet` holds items where it holds selections today.

```rust
// from crates/isograph_parser/src/selections.rs, after: the new types, without their derives and resolve attributes
pub enum SelectionSetItem {
    Selection(Selection),
    Conditional(ConditionalSelections),
}

pub struct ConditionalSelections {
    pub predicate: WithSpan<PredicateNameWrapper>,
    pub arguments: WithSpan<ArgumentList>,
    pub then: WithSpan<SelectionSet>,
    pub otherwise: Option<WithSpan<SelectionSet>>,
}
```

`IsoLiteralItem` gains `Predicate(PredicateDeclaration)`, which holds the name and the `VariableDeclarationList`. The formatter prints `if isByName(by) {`, the selections one level deeper, and `} else {`. `if`, `else` and `predicate` get the semantic token `Keyword`, and a predicate's name gets a new token, which the LSP maps to a function. Hover on the name shows the declaration, and go to definition leads to it. The Babel and swc transforms replace `iso(...)(fn)` of a `predicate` literal with `fn`, as they do for a `field`, and each needs a pattern for the form without an entity.

The parser records the condition as written. Validation, when asked, reports a predicate that is not defined or is defined twice, a number of arguments that differs from the declaration, and the errors that a selection's arguments have today for an undefined variable and for a variable of the wrong type. A literal with an unknown predicate still formats, highlights and hovers. The planner and `param_type.ts` of that one field receive the error.

`else if` is not in the grammar. An `else` block that holds one `if` block is the same thing. A condition has no `&&`, `||` or `!`. A nested `if` is the conjunction, `else` is the negation, and a predicate with two parameters is any other combination.

## 3. Aliases under conditions

The compiler knows that two conditions exclude each other in one case only, the `if` block and the `else` block of one conditional. Two predicates are opaque functions, and both can hold.

- Option (a) keeps one namespace per selection set. An alias occurs once among all the selections of a selection set, counting the selections inside its blocks at every depth. `if isByName(by) { label: name } else { label: email }` is the error that two selections under one alias are today.
- Option (b) allows one alias in the `if` block and in the `else` block of one conditional. The reader's object has `label` in both cases, and its type is the type of `name` in one and of `email` in the other.

Under (a) `ReaderSelectionSet` stays a map from alias to selection, and a selection gains its conditions.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub struct ReaderSelectionSet(pub BTreeMap<SelectionName, ReaderSelection>);

pub struct ReaderSelection {
    pub name: SelectableName,
    pub arguments: SelectionArguments,
    /// The condition of each `if` and `else` block that the selection is
    /// written inside of. All of them must have their expected result.
    pub conditions: BTreeSet<Condition>,
    pub selection_set: Option<ReaderSelectionSet>,
}

/// One call of a predicate and the result that the call must have.
pub struct Condition {
    pub predicate: PredicateName,
    pub arguments: SelectionArguments,
    pub expected: bool,
}
```

`SelectionArguments` is the list of values that change 3 of [positional-arguments.md](../past/positional-arguments.md) gives a selection. In a record plan key the arguments are composed. The three types derive what `ReaderSelection` derives today.

Under (b) the value of the map is a selection for each of the two results of one condition, at any depth of nesting, so the map's value becomes a tree of conditions with selections at the leaves. The steps do not change, because `name` and `email` are two steps under either option.

This doc holds (a). It is the owner's rule that a selection set is a namespace of aliases without duplicates, with nothing added. Under (a) the user's function writes `'name' in data ? data.name : data.email` where under (b) it would write `data.label`. This is open question 4.

## 4. The type that the field's function receives

- Option (a) gives every selection under a condition an optional property, `{ readonly email?: ...; readonly name?: ... }`. The type says less than the compiler knows. It admits an object with both properties and one with neither, and the user's function needs `data.name!`.
- Option (b) gives a union that is correlated with the type of the parameter, when the predicate is a type guard. `tsc` computes the union from the guard. A predicate that returns a plain `boolean` gives the optional property of (a).

Under (b) the runtime exports three types and the printer writes the `data` of a field as one distributive conditional type over the backing type of each parameter that a condition tests.

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after
export type GuardedType<TPredicate> = TPredicate extends (
  value: any,
  ...rest: any
) => value is infer TGuarded
  ? TGuarded
  : never;

export type WhenHolds<TMember, TGuarded, TSelected> = [TMember] extends [TGuarded]
  ? TSelected
  : [TGuarded] extends [TMember]
    ? Partial<TSelected>
    : {};

export type WhenDoesNotHold<TMember, TGuarded, TSelected> = [TMember] extends [TGuarded]
  ? {}
  : [TGuarded] extends [TMember]
    ? Partial<TSelected>
    : TSelected;
```

```ts
// generated by crates/typescript_artifacts/src/param_type.rs: src/__isograph/User/fields/Contact/param_type.ts, the types without their imports
type User__Contact__data<TBy> = TBy extends unknown
  ? WhenHolds<TBy, GuardedType<typeof isByName__predicate>, { readonly name: User__name__output_type }> &
      WhenDoesNotHold<TBy, GuardedType<typeof isByName__predicate>, { readonly email: User__email__output_type }>
  : never;

export type User__Contact__param = {
  readonly data: User__Contact__data<typeof ContactBy__entity>;
  readonly self: typeof User__entity;
};
```

For the running example `data` is `{ readonly name: ... } | { readonly email: ... }`. A member of the parameter's type that the guard accepts gets the property, a member that the guard excludes does not, and a member that the guard cannot decide gets the optional property. `GuardedType` of a predicate that is not a type guard is `never`, which is the third case for every member. `GuardedType` reads a type guard on the first parameter of the predicate, so the union exists when the condition passes a parameter of the field in that position. A condition that passes a literal there gives the optional property. A condition inside a nested selection set is inside the same conditional type, so it is correlated with the conditions outside it.

`tsc --strict --exactOptionalPropertyTypes` 5.6.3 compiled these shapes and the runtime lines above outside the repository. `'name' in data` narrows `data` to the member with `name`, and `data.email` is then an error. A test of `by` does not narrow `data`, because they are two parameters. If the function's type is a union of argument tuples, one per member, a test of `by` narrows the first parameter only when the backing type is a union of literal types and the function does not destructure that parameter. This doc does not hold the tuple form.

The type is as exact as the type guard. A guard that claims `by is ByName` and returns `true` for a `ByEmail` gives a type that the object does not have, as it would for any narrowing in the user's own code.

This doc holds (b). The function's signature in the example depends on open question 2 of [positional-arguments.md](../past/positional-arguments.md), and nothing else in this section does. This is open question 5.

## 5. The step key

The step key of [positional-arguments.md](../past/positional-arguments.md) (section 5) is the field and its composed arguments.

- If the guard is part of the key, `name` under `isByName(by)` and `name` without a condition are two steps. When the predicate holds, the function of `User.name` is called twice on one record. A field that fetches sends two requests, and the two readers hold two values.
- If the guard is not part of the key, the two selections are one step, and the guard of the step is the union of the alternatives of the two.

This doc holds the second. A step is its field and its arguments, and the guard says when the step runs. Two steps of one field that differ only in their guards do not exist.

## 6. Conditions and a field with `to`

A selection that has a nested selection set can stand inside a condition, and a nested selection set can hold a condition. Both are in the second example, and both become guards in the record plan of the records that the field points to.

- The step of `friends` on the viewer has the guard `null`, because its selection is outside every block. The nested selection set of that selection is `{Contact($0)?isByName($0)}`.
- In the record plan of a friend, the step of `Contact` has the guard `isByName($0)`. The step of `name` has the alternative `isByName($0) & isByName($0)`, which is one condition after duplicates are removed. The step of `email` has the alternative `isByName($0) & !isByName($0)`, which never holds, and the plan keeps the step.
- When `isByName` does not hold, no function is called on any friend, and the reader's object for each friend is `{}`. `friends` itself is still constructed. Writing the block around `friends { ... }` gives the step of `friends` the guard and skips that call as well.
- In the record plan of the best friend, the guards of `name` and `email` hold the condition `isByName({kind:"Email"})`, and the runtime calls the predicate with that object.

`mergedSelectionSet` and `readerSelectionSet` are called as today for a step that runs. A list needs nothing of its own. The runtime runs the record plan once per record, and each run evaluates the same guards to the same results. A condition whose arguments are all literals has one result in every execution, so a later change could decide it before run time, and this doc does not design that.

## 7. A field that selects itself, and `@disposable`

A field can select itself under a condition through a field with `to`, as `field User.Tree(mode: Mode!) { name, if isExpanded(mode) { friends { Tree(mode) } } }`. The record plan key of `friends` reaches itself, as in [../past/recursive-record-plans.md](../past/recursive-record-plans.md), and the plan is finite. The condition has the same arguments on every record, so it holds on all of them or on none. The recursion still ends by data. A recursion that ends by a condition on a parameter needs an argument that changes at each level, and an argument is a variable or a literal. The one form that changes is a literal that wraps the variable, which is open question 5 of [positional-arguments.md](../past/positional-arguments.md) and has no finite set of record plan keys.

A field that selects itself on the same record stays an error when the selection is under a condition. The walk does not know the result of a predicate, and the steps of one record need one order.

A `@disposable` field under a condition needs no rule. A skipped step calls no function, so it has no cleanup, and a step that runs adds its cleanup as today. The arguments of an execution never change ([runtime/parameters.md](../past/runtime/parameters.md), "A change of variables or context is a new load"), so a guard has one result for the life of an execution. No step is constructed or cleaned up because a condition changed.

## 8. What this needs from positional-arguments.md

No held option of that doc changes. Composition stays in the compiler (its section 7), and the test happens at run time on the substituted value. That doc gains three things. The hashed text of its section 5 writes guards. The types that its change 5 writes for a step and for a selection of a record plan key gain the guard. Its `substitute` is called for a condition's arguments as well. A literal that a condition passes to a predicate is not checked against the type of the predicate's parameter, as no literal is checked today.

This doc depends on that doc's unanswered questions as follows.

- Its open question 1 (named arguments) decides the form of a condition's argument list, which is a selection's.
- Its open question 2 (what the function receives) decides the signature of the functions in this doc's examples, and its open question 4 (the entrypoint) decides the form of `loadPage({ kind: 'Name' })`.
- Its section 1 (no `$`) decides how a predicate's parameters and a condition's variables are written.
- Its section 7 decides where a condition's arguments are composed. Under run-time composition a guard would need the arguments of the reader that wrote it, as a step would.
- Its open question 5 decides whether a recursion can end by a condition (section 7 above).

## 9. What is excluded

- The language defines no test of its own (section 1, option (b)).
- A condition does not test which entity a record is, for a field with `to A | B`. A field's function decides that for each record while it constructs. That is another mechanism, and [language/iso-type-annotations.md](../past/language/iso-type-annotations.md) discusses it.
- A condition does not read the value of a field, because the runtime does not read values.
- An `if` block and its `else` block do not share an alias (section 3).
- The compiler evaluates no predicate.

The smallest first change is the `if` block without `else`, with the optional property of section 4(a). It has the whole mechanism, and `else` and the correlated type are additions to it.

## Properties this changes

The language changes in these ways.

- An iso literal can declare a predicate. A predicate is a third kind of definition next to an entity and a selectable, with a global name.
- A selection set holds `if` blocks with an optional `else` block. An item that starts with `if` and another identifier is a conditional. Today it is a parse error.
- The alias namespace of a selection set includes the selections inside its blocks.
- Validation gains the errors of section 2.

The compiler's types change in these ways.

- The parser's `SelectionSet` holds `SelectionSetItem` where it holds `Selection`.
- `ReaderSelection` gains `conditions`, between `arguments` and `selection_set`, which takes part in the derived order of selection sets.
- `PlanSelectionSet` maps an alias to a position and a guard. Today it maps an alias to a position.
- A selection in a record plan key holds a guard.

The generated files change in these ways.

- Every step and every selection of a step's `data` and of `selectionSets` has `guard`.
- A plan imports predicates.
- The text hashed into a record plan's file name writes guards. The file name of a record plan without a condition does not change.
- `param_type.ts` of a field with a condition has a conditional type for `data`, and `iso.ts` has an overload per predicate.

The runtime changes in these ways.

- `runPlan` skips a step whose guard does not hold. Today every step of a plan runs.
- A reader's object can lack a property that its selection set writes. Today it has every alias.
- The runtime calls functions other than the functions of fields.
- `isoTypes.ts` exports `PredicateWithParameters`, `GuardedType`, `WhenHolds` and `WhenDoesNotHold`.

## Open questions

1. Section 1 asks what a predicate is. This doc holds a function that the user writes and an iso literal declares. The alternative is a set of tests that the language defines, which puts knowledge of values into the runtime.
2. Section 1 also asks how a predicate is declared. This doc holds a global name with a parameter list, `predicate isByName(by: ContactBy!)`. The alternative is `predicate ContactBy.isByName`, which tests one value and takes no other argument.
3. Section 2 asks whether an `if` block has an `else` block. This doc holds that it has, with `expected: bool` on a condition. Without `else` the user writes a second predicate, and the compiler never knows that two conditions exclude each other.
4. Section 3 asks whether an `if` block and its `else` block can share an alias. This doc rejects that and keeps `ReaderSelectionSet` a map from alias to selection.
5. Section 4 asks for the type of `data`. This doc holds the union that `tsc` computes from a type guard, with an optional property for any other predicate. The alternative is the optional property always.
6. "The plan and the runtime" asks who computes which steps are needed. This doc holds guards that the compiler writes on steps and into record plan keys. The alternative is a pass in the runtime before each run of a plan, with conditions on selections only.
7. "The plan and the runtime" asks what a reader's object has for a selection whose guard does not hold. This doc holds an absent property. Upstream's `as<Concrete>` fields give `null`.

## Changes in order

Each item ships on its own. Items 1 and 2 need changes 1 to 3 of [positional-arguments.md](../past/positional-arguments.md) for their syntax, and item 3 needs its change 5.

1. The parser reads `predicate` declarations and `if` blocks. The formatter, the semantic tokens, resolve, hover and go to definition follow, and the two transforms accept a `predicate` literal. The generated `iso.ts` has the overload of a predicate. Validation reports the errors of section 2 and counts the selections inside blocks when it reports two selections under one alias. The planner rejects a selection under a condition, as it rejects arguments today.
2. `ReaderSelection` holds its conditions, and `param_type.ts` gives a selection under a condition an optional property.
3. The planner writes guards on steps, on the selections of a step and into record plan keys. The printer writes `guard` and the hashed text, and the runtime skips. `mental-model.md` is updated in the same change.
4. The parser reads the `else` block, a condition gains `expected`, and the formatter, the planner, the printer and the runtime follow.
5. `param_type.ts` has the correlated type of section 4(b), and `isoTypes.ts` exports the three types that it uses.
