# Parameters: how variables and the context reach every field

Status: under discussion. Nothing here is implemented. No implementation starts until the open decisions below are settled.

In the construction model (`refactors/past/runtime/construction.md`) every field is `({ data, parameters, self }) => ItemCleanupPair<T>`, and `loadEntrypoint(plan, variables)` (`libs/isograph-runtime/src/loadPlan.ts:74`) substitutes each node's `args` into `parameters`. This doc decides how the rest of the tree gets its inputs: entrypoint variables, values that are not variables (the fetch function, the store, a clock, test fakes, the fetch policy), per-subtree overrides, item plans, `@loadable`, and the types of all of them.

Upstream references are the checkout at `/Users/rbalicki/code/isograph` (commit `e27306460`). Paths under `libs/` there are under `libs/isograph-react/src`.

## Decisions

Decided by the user:

- D1. A field's parameters come from the arguments in the literal that selects it. `field User.Avatar($size: Int!)` declares them. `Avatar(size: 48)` and `Avatar(size: 32)` are two positions, constructed separately.
- D2. Variables are substituted along each path by the compiler and the runtime.
- D3. Parents never pass runtime values to children. Anything a parent wants to influence goes through arguments, so every constructor call is statically known.

Open, each with the option this doc holds:

- P1. Entrypoint variables reaching nested fields: (a) only through arguments in each literal, (b) also implicitly, so any field may read the entrypoint's `$id`. Held: (a). Upstream has no global variables: every variable a field uses is declared by that field (`../isograph/docs-website/docs/parameters.md:5`, checked at `../isograph/crates/isograph_schema/src/validate_argument_types.rs:476`). Under (b) a field's parameters depend on which entrypoint reached it, so `parameters` has no per-field type, and a field reused by two entrypoints reads two unrelated `$id`s.
- P2. Where arguments are composed into the plan's variables: (a) by the compiler, once per load plan node, (b) by the runtime at each nesting level. Held: (a). Upstream does (b) (`generateChildVariableMap`, `../isograph/libs/core/read.ts:465`, called at `:563`, `:573`, `:681`). A load plan is flat (`loadPlan.ts:11`), so there are no levels at runtime to compose along, and deduplication compares the `args` of two nodes, which only works when every node's `args` are in the plan's variables. i2 already composes this way for query text (`crates/isograph_compiler/src/merged_selection.rs:653`).
- P3. Unused declared variables: (a) allowed, (b) an error. Held: (a). Upstream rejects a variable no selection uses (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:300`). In construction the field body reads `parameters`: `Query.userById($id)` has no selection set and `User.Avatar($size)` reads `size` only in its body; upstream's rule rejects both.
- P4. Absent variables with defaults: (a) the compiler writes a default into each `Variable` argument and the runtime uses it when the variable is absent, (b) an absent variable omits the argument, as `loadPlan.ts:154` does today. Held: (a). Upstream does (b) and relies on the GraphQL server to apply defaults (`read.ts:479`). A source-declared field has no server, so under (b) `FriendAvatar($size: Int = 32)` would see no `size` while its generated type says `number`.
- P5. Inputs that are not variables: (a) explicit arguments everywhere, (b) a context object in the field input, `({ data, parameters, self, context })`, (c) module imports, (d) a module the compiler generates from config, (e) values carried on records (`self`). Held: (b). Upstream keeps the network function and the store on an environment object (`../isograph/libs/core/IsographEnvironment.ts:73-93`), handed down through React context (`../isograph/libs/react/IsographEnvironmentProvider.tsx:6-34`); resolvers do not receive it (`../isograph/libs/core/reader.ts:53-55`) because upstream resolvers never fetch. i2 fields fetch (`demos/presidents/src/User.tsx`, `userById`), so they need what upstream keeps on the environment. (a) fails because arguments are JSON (`FieldParameters`, `loadPlan.ts:37`), so a function cannot be one, and every field between the root and a fetching field would declare and forward it. (c) and (d) hold one value per process, so two loads with different fetch functions (parallel tests, two server-side renders) cannot coexist; (d) is (c) with the module path moved into config. (e) makes every `to` field copy the services into its target's backing data and mixes services into every entity's backing type.
- P6. Context lifetime: (a) one object per load, which the caller builds from its app-wide and per-load parts, (b) two inputs, an app-wide environment and per-load options. Held: (a). Upstream has (b): an environment created once per app (`../isograph/demos/pet-demo/pages/_app.tsx:68`) and fetch options per load (`../isograph/libs/react/useLazyReference.ts:32-34`). The runtime reads neither; it passes the object through. (b) adds a second field input and a second configured type for a split that only the caller makes.
- P7. The context's type: (a) one project type named in `isograph.config.json`, (b) a type the runtime defines, (c) per entrypoint, the intersection of what each reached field declares. Held: (a). Upstream has (b) (`IsographEnvironment.ts:73-93`). Under (b) the runtime would name a fetch function, a store and a policy, while the construction runtime knows nothing about fetching. Under (c) every field must annotate its own context type, and a conflict between two fields is reported at the entrypoint call, not at either field. Under (a) the generated param type gives `context` its type the way upstream's generated `param_type.ts` gives `parameters` its type (`../isograph/demos/pet-demo/src/components/__isograph/Query/PetDetailRoute/param_type.ts:31`), so the user writes no annotation.
- P8. An abort signal in the context: (a) none, (b) one signal per load. Held: (a). A load's cleanup already calls every field's cleanup in reverse (`loadPlan.ts:74`). A field that calls `fetch` creates its own `AbortController` and aborts it in its cleanup. A load-wide signal is a second cancellation path that fires without running any cleanup. Upstream cancels through the request's dispose function (`read.ts:349-357`), not a signal.
- P9. Per-subtree overrides: (a) the unit of override is a load: a nested load can replace the context, (b) a directive on a selection inside one plan, (c) a field passes a modified context to its children. Held: (a). Upstream's fetch options belong to one network request: an entrypoint load (`useLazyReference.ts:32-34`) or a loadable field load (`reader.ts:176-181`). (b) and (c) make the context vary inside one flat plan, so a node needs a context index, and two nodes with equal `field`, `args` and `parentRecord` stop being one node. (c) also breaks D3. Inside one load, a field that must behave differently takes an argument.
- P10. The context of a nested load when the caller does not replace it: (a) the outer load's context, (b) a default. Held: (a). Upstream does (b): `useClientSideDefer` passes `fetchOptions ?? {}` (`../isograph/libs/loadable-hooks/useClientSideDefer.ts:42`). The runtime cannot build a default context, because the context's type is the project's (P7).
- P11. Item plan variables: (a) the list node carries `item.variables`, arguments in the outer plan's variables that the runtime substitutes when it constructs the list node; the item plan's variables are those of the literal holding the selection, (b) the item plan reads the outer plan's variables (`refactors/past/language/iso-type-annotations.md`, Runtime: `construct(node.item, variables, element)`). Held: (a). iso-type-annotations.md O7 generates one item plan per selection site. Under (b) the item plan's `args` would have to be in the entrypoint's variables, which differ for each entrypoint that reaches the site. Upstream has no item plans; it reads plural links from the store (`read.ts:705-726`).
- P12. `@loadable` arguments: (a) arguments the literal omits become the nested plan's variables, which the caller supplies when it loads, (b) the literal supplies every argument. Held: (a), upstream's rule (`../isograph/docs-website/docs/parameters.md:36-58`, `validate_use_of_arguments.rs:161-165`). Values that exist only after an event, such as search text or a page cursor, have no other route into a nested plan except mutable state. Within one load every constructor call is still fixed by the plan, the variables and the context; a `load` call starts a separate load.
- P13. Where argument checks live: (a) in the core compiler, for every selection with arguments, (b) only in the GraphQL protocol, as today (`crates/graphql_network_protocol/src/argument_errors.rs:19-47`). Held: (a). Upstream checks arguments in the core (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:38`). Source-declared fields (`field User.Avatar($size: Int!)`) exist without a schema, so a project with no GraphQL protocol still needs the checks.

## Design

### The literals

```tsx
// from demos/presidents/src/context.ts (new). The project's context type, named in isograph.config.json.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';

export type Context = {
  readonly fetchJson: <T>(url: string) => ItemCleanupPair<PromiseWrapper<T>>;
  readonly fetchImage: (url: string) => ItemCleanupPair<PromiseWrapper<string>>;
};
```

```json
// from demos/presidents/isograph.config.json
{
  "source_files": ["src/**/*.tsx"],
  "output_directory": "src",
  "context_type": { "module": "src/context.ts", "export": "Context" }
}
```

```rust
// from crates/isograph_config/src/compilation_options.rs, after: the new field of IsographProjectConfig, and its type
    /// The project's context type: every field receives a value of it as `context`, and every entrypoint takes one.
    /// Absent: the context is `null`.
    #[serde(default)]
    pub context_type: Option<ContextTypeConfig>,

/// A TypeScript type exported from a module.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ContextTypeConfig {
    /// Relative to the config file's directory. Generated artifacts import the type from it by a relative path.
    pub module: PathBuf,
    /// The name the module exports the type under.
    pub export: String,
}
```

```tsx
// from demos/presidents/src/User.tsx, after. Each field receives `context`; no field imports a fetch function.
export const user = iso(`
  field Query.user to User
`)(({ context }) => context.fetchJson<UserJson | null>('/user'));

export const bestFriend = iso(`
  field User.bestFriend to User {
    bestFriendId
  }
`)(({ data, context }) =>
  chainDisposable(data.bestFriendId, (id) =>
    id == null ? [wrapResolvedValue(null), () => {}] : context.fetchJson<UserJson | null>(`/users/${id}`),
  ),
);

export const image = iso(`
  field User.image {
    avatarUrl
  }
`)(({ data, context }) =>
  chainDisposable<string | null, string | null>(data.avatarUrl, (url) =>
    url == null ? [wrapResolvedValue(null), () => {}] : context.fetchImage(url),
  ),
);

// `size` was a render prop; it is now a parameter. Two sizes are two positions, constructed separately (D1).
export const Avatar = iso(`
  field User.Avatar($size: Int!) {
    avatarUrl
  }
`)(({ data, parameters }) => {
  log('creating Avatar');
  return [
    () => {
      const url = readPromise(data.avatarUrl);
      return url == null ? null : <img src={url} width={parameters.size} />;
    },
    () => log('destroying Avatar'),
  ];
});

export const FriendAvatar = iso(`
  field User.FriendAvatar($size: Int!) {
    image
  }
`)(({ data, parameters }) => {
  log('creating FriendAvatar');
  return [
    () => {
      const url = readPromise(data.image);
      return url == null ? null : <img src={url} width={parameters.size} />;
    },
    () => log('destroying FriendAvatar'),
  ];
});
```

```tsx
// from demos/presidents/src/friends.tsx, after. `item` closes over the load's variables and context (P11); the
// list field passes only the element. The `to Array<User>` signature is iso-type-annotations.md's. FriendList renders
// `<friend.FriendAvatar />`, and `Friend.FriendAvatar` is `Component<{}>`.
export const friends = iso(`
  field User.friends to Array<User>
`)(({ self, context, item }) =>
  chainDisposable(self, (u) => {
    const items = (u?.friendIds ?? []).map((id) => {
      const [friend, cancelFetch] = context.fetchJson<UserJson | null>(`/users/${id}`);
      const [value, destroy] = item(friend);
      return [value, () => { destroy(); cancelFetch(); }] as const;
    });
    return [wrapResolvedValue(items.map(([value]) => value)), () => items.forEach(([, cleanup]) => cleanup())];
  }),
);
```

```tsx
// from demos/presidents/src/HomePage.tsx, after. `$friendAvatarSize` reaches FriendAvatar only because the literal
// passes it (P1). The entrypoint may omit it; the default applies (P4).
export const HomePage = iso(`
  field Query.HomePage($friendAvatarSize: Int = 32) {
    user {
      Avatar(size: 48)
      bestFriend { Avatar(size: 32) }
      friends { FriendAvatar(size: $friendAvatarSize) }
    }
  }
`)(({ data }) => [
  () => (
    <main>
      <Suspense fallback={<p>Loading user...</p>}><data.user.Avatar /></Suspense>
      <Suspense fallback={<p>Loading best friend...</p>}><data.user.bestFriend.Avatar /></Suspense>
      <Suspense fallback={<p>Loading friends...</p>}><FriendList friends={data.user.friends} /></Suspense>
    </main>
  ),
  () => log('destroying HomePage'),
]);
```

```tsx
// from demos/presidents/src/App.tsx, after. The caller builds the context per load (P6). A test passes fakes the
// same way.
useEffect(() => {
  const [value, cleanup] = loadHomePage({}, { fetchJson: fetchDisposable, fetchImage: fetchImageDisposable });
  setHomePage(() => value);
  return cleanup;
}, []);
```

A change of variables or context is a new load: the caller runs the old load's cleanup and calls the entrypoint again. Upstream does the same by keying its request cache on the variables (`../isograph/libs/core/getOrCreateCacheForArtifact.ts:42-52`). A node's `parameters` and `context` never change during its life.

### Generated load plans

```ts
// generated by the compiler: src/__isograph/Query/HomePage/load_plan.ts, the nodes this doc changes. Every other node
// gains `item: null`.
// 5. User.Avatar on the user, at size 48.
{ field: () => Avatar, args: { size: { kind: 'Literal', value: 48 } }, parentRecord: 1, selects: [{ alias: 'avatarUrl', node: 4 }], item: null },
// 7. User.Avatar on the best friend, at size 32.
{ field: () => Avatar, args: { size: { kind: 'Literal', value: 32 } }, parentRecord: 3, selects: [{ alias: 'avatarUrl', node: 6 }], item: null },
// 9. User.friends. Its item plan's one variable is HomePage's `$friendAvatarSize`, here in the entrypoint's variables.
{
  field: () => friends,
  args: {},
  parentRecord: 1,
  selects: null,
  item: {
    plan: () => friendsItemPlan,
    variables: { friendAvatarSize: { kind: 'Variable', name: 'friendAvatarSize', default: { value: 32 } } },
  },
},
// 11. Query.HomePage, the entrypoint's field.
{
  field: () => HomePage,
  args: { friendAvatarSize: { kind: 'Variable', name: 'friendAvatarSize', default: { value: 32 } } },
  parentRecord: 0,
  selects: [{ alias: 'user', node: 10 }],
  item: null,
},
```

```ts
// generated by the compiler: src/__isograph/Query/HomePage/user.friends/load_plan.ts. One item plan per selection site
// (iso-type-annotations.md O7). Its variables are HomePage's, the literal that holds `friends { ... }` (P11). The
// `default` here is FriendAvatar's own, which it does not declare; HomePage's default was applied in node 9 above.
import { element, identity, type LoadPlan } from '@isograph/runtime';
import { avatarUrl, FriendAvatar, image } from '../../../../User';

const loadPlan: LoadPlan = [
  { field: () => element, args: {}, parentRecord: null, selects: null, item: null },
  { field: () => avatarUrl, args: {}, parentRecord: 0, selects: null, item: null },
  { field: () => image, args: {}, parentRecord: 0, selects: [{ alias: 'avatarUrl', node: 1 }], item: null },
  {
    field: () => FriendAvatar,
    args: { size: { kind: 'Variable', name: 'friendAvatarSize', default: null } },
    parentRecord: 0,
    selects: [{ alias: 'image', node: 2 }],
    item: null,
  },
  { field: () => identity, args: {}, parentRecord: 0, selects: [{ alias: 'FriendAvatar', node: 3 }], item: null },
];
export default loadPlan;
```

A `Variable` argument's `default` is the default of the outermost field, within the plan, on the path from the variable's declaration to the argument, that declares one. `HomePage($s: Int | Null = 5) { Mid(m: $s) }`, `Mid($m: Int | Null = 7) { ContactCard(size: $m) }` gives ContactCard's node `{ kind: 'Variable', name: 's', default: { value: 5 } }`; without HomePage's default it is `{ value: 7 }`. An argument the literal omits composes to the callee's default as a `Literal`.

### `@loadable`

```tsx
// A field that loads the friend avatars of its user on demand. `size` is omitted in the literal, so it is a variable of
// the nested plan, supplied by `load` (P12).
export const UserCard = iso(`
  field User.UserCard {
    FriendAvatar @loadable
  }
`)(({ data }) => [
  () => {
    const [Avatar, setAvatar] = useState<Component<{}> | null>(null);
    useEffect(() => {
      // A project whose context has a fetch policy replaces it for this load only (P9).
      const [value, cleanup] = data.FriendAvatar({ size: 64 }, (context) => ({ ...context, fetchPolicy: 'NetworkOnly' }));
      setAvatar(() => value);
      return cleanup;
    }, []);
    return Avatar == null ? null : <Suspense fallback={null}><Avatar /></Suspense>;
  },
  () => {},
]);
```

```ts
// generated by the compiler: src/__isograph/User/UserCard/load_plan.ts, the loadable node. The supplied arguments
// (none here) become `parameters`; `load` adds the omitted ones.
{ field: () => loadable(() => userCardFriendAvatarPlan), args: {}, parentRecord: 0, selects: null, item: null },
```

The nested plan has the same shape as an item plan: node 0 is `element`, whose value is the record the `@loadable` selection sits on, and its variables are the loadable field's declared parameters.

### Types

```ts
// generated by crates/typescript_artifacts: src/__isograph/User/Avatar/param_type.ts. As upstream's param_type.ts and
// parameters_type.ts (../isograph/crates/artifact_content/src/eager_reader_artifact.rs:172-179), plus `self` and
// `context`.
import type { Context } from '../../../context';
import type { User } from '../../../User';
import type { User__avatarUrl__output_type } from '../avatarUrl/output_type';

export type User__Avatar__param = {
  readonly data: { readonly avatarUrl: User__avatarUrl__output_type };
  readonly parameters: User__Avatar__parameters;
  readonly self: User;
  readonly context: Context;
};
// A parameter with a default, or of a non-null type, is required. `$x: Int | Null` with no default is `x?: number | null`.
export type User__Avatar__parameters = { readonly size: number };
```

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/entrypoint.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { loadEntrypoint } from '@isograph/runtime';
import type { Context } from '../../../context';
import type { Query__HomePage__output_type } from './output_type';
import loadPlan from './load_plan';

// A variable with a default is optional here.
export type Query__HomePage__variables = { readonly friendAvatarSize?: number };

export default (variables: Query__HomePage__variables, context: Context) =>
  loadEntrypoint(loadPlan, variables, context) as ItemCleanupPair<Query__HomePage__output_type>;
```

```ts
// generated by crates/typescript_artifacts: the type of `data.FriendAvatar` in User__UserCard__param. The variables are
// FriendAvatar's parameters minus the ones the literal supplied, as upstream's
// Omit<ExtractParameters<...>, keyof TProvidedArgs> (../isograph/libs/loadable-hooks/useClientSideDefer.ts:14-17).
readonly FriendAvatar: Loadable<{ readonly size: number }, User__FriendAvatar__output_type, Context>;
```

With no `context_type` in config, the context's type is `null`, the generated entrypoint takes `(variables)` and passes `null`, and param types have `context: null`.

The compiler checks, for every selection with arguments, in the core (P13): every argument names a declared parameter (`UnknownArgument`); every required parameter is supplied (`MissingArgument`), except under `@loadable`, where an omitted one becomes a `load` variable; every variable is declared by the enclosing field (`UndefinedVariable`); every value's type matches (`VariableTypeMismatch`, `LiteralTypeMismatch`, `NullForNonNull`). These are today's `GraphQLArgumentError` variants (`crates/graphql_network_protocol/src/argument_errors.rs:19-47`), moved to the core. There is no unused-variable check (P3). The compiler does not check the context; the generated param types and the entrypoint's `context: Context` make TypeScript check it.

## Runtime changes

```ts
// from libs/isograph-runtime/src/normalizationAst.ts, before
  | { readonly kind: 'Variable'; readonly name: string }
```

```ts
// from libs/isograph-runtime/src/normalizationAst.ts, after
  | { readonly kind: 'Variable'; readonly name: string; readonly default: VariableDefault | null }

/** The value of a `Variable` argument whose variable is absent (P4). */
export type VariableDefault = { readonly value: JsonValue };
```

`crates/typescript_artifacts/src/normalization_ast.rs:161` emits `default: null` for GraphQL normalization ASTs, where the server applies defaults.

```ts
// from libs/isograph-runtime/src/loadPlan.ts, after. The changed declarations. The null rule and `refinement` are
// iso-type-annotations.md's and not repeated; `element` is its node 0 field for item plans, reused for loadable plans.
export type LoadPlanNode = {
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly parentRecord: number | null;
  readonly selects: Selects | null;
  /** The plan the field runs once per element; non-null only for a `to Array<T>` field. */
  readonly item: ItemPlan | null;
};

/** The plan of the selection set under a list field. */
export type ItemPlan = {
  readonly plan: () => LoadPlan;
  /** The item plan's variables, which are those of the literal holding the selection, as arguments in this plan's
   * variables. */
  readonly variables: Args;
};

/** What `construct` calls a field with. */
export type FieldInput = {
  /** The values of the nodes in `selects`, by alias; `null` when `selects` is null. */
  readonly data: unknown;
  readonly parameters: FieldParameters;
  /** The backing data of the record the field sits on; for node 0, the plan's root value. */
  readonly self: unknown;
  /** The object the load's caller passed. Every node of one load, and every item plan it starts, receives the same
   * object. */
  readonly context: unknown;
  /** Constructs the item plan on one element's backing data; `null` when the node's `item` is null. */
  readonly item: ((element: unknown) => ItemCleanupPair<unknown>) | null;
};

/** The value of a `@loadable` selection. Each call starts a separate load of the selected field on the record the
 * selection sits on, and the caller owns the returned cleanup. `withContext` maps the outer load's context to this
 * load's; the identity when omitted (P10). */
export type Loadable<TVariables, TValue, TContext> = (
  variables: TVariables,
  withContext?: (context: TContext) => TContext,
) => ItemCleanupPair<TValue>;

/** Constructs an entrypoint's plan. Node 0 receives `self: null`. */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  context: unknown,
): ItemCleanupPair<unknown> {
  return construct(plan, variables, context, null);
}

/**
 * One forward pass, synchronously: for each node, call its field with `data` (its selects' values), `parameters` (its
 * args with `variables` substituted), `self` (its parent record's value, or `rootSelf` for node 0), `context`, and
 * `item`. Returns the last node's value and a cleanup that calls every field's cleanup once, in reverse order.
 * Error handling and the second-call check are unchanged from `loadEntrypoint` before.
 */
function construct(
  plan: LoadPlan,
  variables: Variables,
  context: unknown,
  rootSelf: unknown,
): ItemCleanupPair<unknown> {
  const values: unknown[] = [];
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of plan.entries()) {
      const field = node.field() as UntypedFieldFn;
      const [value, cleanup] = field({
        data:
          node.selects == null
            ? null
            : selectionData(node.selects, values, index),
        parameters: substitute(node.args, variables),
        self:
          node.parentRecord == null
            ? rootSelf
            : earlierValue(values, node.parentRecord, index),
        context,
        item:
          node.item == null
            ? null
            : itemConstructor(node.item, variables, context),
      });
      values.push(value);
      cleanups.push(cleanup);
    }
  } catch (error) {
    throwAll(
      [error, ...runInReverse(cleanups)],
      'loadEntrypoint: a field threw, and cleaning up the constructed fields threw.',
    );
  }
  // unchanged from loadEntrypoint before: return the last value and the once-only cleanup.
}

/** `item.variables` are substituted once, when the list node is constructed. */
function itemConstructor(
  item: ItemPlan,
  variables: Variables,
  context: unknown,
): (element: unknown) => ItemCleanupPair<unknown> {
  const itemVariables = substitute(item.variables, variables);
  return (element) => construct(item.plan(), itemVariables, context, element);
}

/** The field of a `@loadable` selection. Its value is a `Loadable`; constructing it starts nothing. */
export const loadable =
  (plan: () => LoadPlan) =>
  ({
    parameters,
    self,
    context,
  }: {
    readonly parameters: FieldParameters;
    readonly self: unknown;
    readonly context: unknown;
  }): ItemCleanupPair<Loadable<Variables, unknown, unknown>> => [
    (variables, withContext = (outer) => outer) =>
      construct(plan(), { ...parameters, ...variables }, withContext(context), self),
    () => {},
  ];

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
): JsonValue | undefined {
  switch (value.kind) {
    case 'Variable':
      return Object.hasOwn(variables, value.name)
        ? variables[value.name]
        : value.default?.value;
    // the other cases are unchanged
  }
}
```

`index.ts` additionally exports `ItemPlan`, `Loadable` and `loadable`. The `parameters` spread in `loadable` cannot collide with `variables`: the supplied and the omitted arguments of one selection are disjoint, and `Loadable`'s generated variables type admits only the omitted ones.

## Where this meets other docs

- `refactors/past/runtime/construction.md`: `FieldFn`'s input gains `context` and `item`; `loadEntrypoint` gains `context`.
- `refactors/past/language/iso-type-annotations.md`: `LoadPlanNode.item` becomes `ItemPlan` (P11), and its `construct(plan, variables, rootSelf)` gains `context`. Its `friends` example passes `fetchDisposable(...)`'s pair to `item`; `friends` above passes the wrapper and owns the fetch's cleanup.
- `refactors/past/runtime/store-integration.md` (absent when this doc was written): the store is a member of the project's context, and a fetch policy is a context member that the store's fetch reads. The runtime reads neither.
- The [earlier Pico cell design](https://github.com/isographlabs/isograph/blob/6437186b4a/refactors/pending/runtime/mutable-state.md) describes how its record table (decision 6) and `keyedCells` registries (decision 7) are module-scoped because `FieldInput` has no environment, and its Costs section names per-request isolation as needing one. With this doc they can be context members, so each test or server-side render gets its own; that doc holds module scope until it adopts this. Its list fields call `loadEntrypoint(friendPlan, { id })` inside `keyedItems` (decision 9); with this doc they call `item(element)`, which carries the load's variables and context. A value that changes after construction is mutable state, not a parameter: parameters are fixed for a node's life, and a changed variable is a new load.
- `refactors/past/graphql-protocol/node-entrypoints-and-loadable.md` validates where `@loadable` may appear; this doc gives `@loadable` its value and its variables.
