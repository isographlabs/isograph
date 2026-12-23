# The API through which a React application uses an entrypoint

A React application gets the value of an entrypoint by calling a hook from a new package, `@isograph/react`. `useLazyReference` executes the entrypoint during render and returns its value. `useImperativeReference` executes the entrypoint when the application calls a function, for example in an event handler. Each hook calls the cleanup of an execution when the component stops using that execution. `loadEntrypoint` executes the entrypoint outside a component, for example in the loader of a router, and a component that calls `useLazyReference` with equal parameters within 5 seconds takes that execution over. This doc designs the two hooks, the function, the provider that `useLazyReference` reads, and the two packages that hold them. The compiler, the generated files, the two transforms, `@isograph/runtime` and `@isograph/disposable-types` do not change.

The baseline is upstream's `@isograph/react` (`../isograph` at `262ee53df`). Each numbered section first states what upstream does. A deviation names its reason. [mental-model.md](../../docs-website/docs/design-docs/mental-model.md) defines entity, record, selectable, field, entrypoint and value.

A claim about React or about React Router carries a link when the documentation of that library states it, and the mark "(tested)" when a test in a scratch project showed it. The tests ran with React 18.3.1, `react-dom` 18.3.1 and `react-router` 7.18.7.

## Questions for the owner

The demo changed after this doc was written. These questions come from that change. Each states the option that this doc holds until the owner answers, and what each option changes.

1. The demo already has the page in the first render. `App.tsx` executes the entrypoint of the first address when the module is evaluated and the entrypoint of every later address in the `hashchange` listener, before the listener sets state (`demos/presidents/src/application/App.tsx:115-135`). The state holds the route with its pair, and an effect only calls the cleanup of the previous pair (`demos/presidents/src/application/App.tsx:129`). So the render in which the route changes has the page, and the new execution starts before the old cleanup runs. This doc was written when the demo had neither property, and it gave their absence as two of its three reasons. Section 3 has no option of this shape. Call it option (D): execute in the handler of the event that changes what is shown, and outside React for the first value, keep the pair in state, and call the cleanup in an effect.
   - (B), held: section "The demo" replaces the execution in the listener and at module evaluation with `useLazyReference` during render. The field functions then run during a render, so `log` notifies its listeners in a microtask. The page and the order of the log do not change.
   - (D) with the demo's own code: the demo does not change in change 2, and Strict Mode stays off for today's reason, because the effect's cleanup runs once after mount under Strict Mode and destroys the execution on show (`demos/presidents/src/main.tsx:9-10`). `useLazyReference` then has no reader in the repository except its tests.
   - (D) with `useImperativeReference`: the listener calls `load`, whose pair `useUpdatableDisposableState` keeps under Strict Mode. `load` throws during render (section 5), so the first address executes in an effect, and the first render has no page. `useLazyReference` again has no reader in the demo. Section 3 would gain option (D) and its comparison with (B).
2. The form of the call in `App`. The table `constructPage` that this doc passed a function of to the hook no longer exists. The nearest form, which this doc holds, passes the module-level function `load` and the `Route` object: `useLazyReference(load, route)`. `load` returns `ItemCleanupPair<Component<SelectProps>>`, and `LoadedRoute` is deleted. The route is compared by identity, and `routeOf` returns a new object for each address, so each change of the address executes, as today. The alternative is one component for each kind of route, which calls the hook with the generated entrypoint, `null` and the number, as section "What the application writes" shows. It deletes `load`, compares primitives, so an address that resolves to the route on show executes nothing, and a change of the kind unmounts one component and mounts another. This doc has not tested the order of the new execution and the old cleanup when the component that held the old execution unmounts. Under the held form `loadAddress` no longer loads, so the after snippet renames it `routeAtAddress` and renames `initiallyLoaded` to `initialAddress`. Keeping the old names is the alternative.
3. A loader's temporary retain outlives the commit. `CacheItem` leaves its `ParentCache` only when its temporary retains reach zero, and it calls the cleanup only when the permanent retains reach zero as well (`libs/isograph-disposable-types/src/CacheItem.ts:330-348`). A script against `@isograph/disposable-types` showed this: with the retain of `loadEntrypoint` alive, the commit of `useLazyReference` leaves the execution in the cache, a second `loadEntrypoint` with an equal list takes it and executes nothing, the component's release does not call the cleanup, and the cleanup runs when the loader's retain is released. Section 12 now states this behavior in its rules and in the case of a revalidation, and it keeps option (d). The consequence for (d): a page that the user leaves within 5 seconds of the call of `loadEntrypoint` keeps its execution, and each request that it started, until those 5 seconds end, unless the router aborts the loader's `request.signal`.
   - (a), held: accept the delay. Its cost is the one that open question 8 states for Strict Mode: `destroying` and `request cancelled` entries up to 5 seconds after the navigation.
   - (b): the commit of `useLazyReference` releases every temporary retain of the item. That changes `CacheItem`, which this doc does not touch, as open question 12 does.
   - (c): the code that called `loadEntrypoint` calls the release function after the route's component commits. A loader of React Router receives no event for that commit (section 12). Code that runs in the application, such as the demo's `hashchange` listener, can only reach the commit through state or an effect of a component.
4. Change 4 assumes that the demo gets a router with loaders. The demo now routes on the fragment of the URL in `App.tsx`, with no router library, no loader and no `request.signal`, and no doc plans a router.
   - (a), held: change 4 waits for a router with loaders, and its demo part is written when the router lands.
   - (b): change 4 uses the hash routing. The `hashchange` listener and the module-level first address call `loadEntrypoint(environment, load, route)`, and `App` passes the same route object to `useLazyReference`, which takes the execution over. Nothing is awaited between the listener and the render, so the execution starts earlier only by the time that React takes to schedule the render (section 12). The listener has no abort event to call the release function on, so by question 3 every route that the user leaves within 5 seconds of its navigation is destroyed when those seconds end. The check of change 4 that two quick clicks on Next write `request cancelled` for the skipped page does not hold under (b).
   - (c): change 4 ships `loadEntrypoint` with its tests and without a use in the demo. Its tests are then its only reader.
5. `demos/presidents/tsconfig.json` maps `@isograph/disposable-types` and `@isograph/runtime` to their sources with `paths` (`demos/presidents/tsconfig.json:17-22`). This doc held only the dependency in `package.json`, so the demo's typecheck reads the types of `@isograph/react` from its `dist`, which `pnpm compile-libs` writes before the typecheck in changes 2 to 4. The alternative adds `"@isograph/react": ["../../libs/isograph-react/src/index.ts"]` to `paths`, as for the two other packages. The sources of `@isograph/react` import `@isograph/react-disposable-state`, whose types the typecheck then still reads from its `dist` unless `paths` maps it too.
6. The test `the_presidents_demo_has_no_errors_and_generates_its_artifacts` now also asserts a list of written files (`crates/isograph_cli/src/compile.rs:847-860`). This doc holds that change 3 adds `LineageButton.tsx` to its sources only. The alternative also asserts `President/fields/Lineage/entrypoint.ts`, the entrypoint of a field on an entity other than `Root`, which no assertion covers today.
7. Where the Gallery renders `LineageButton`. The doc rendered it beside `president.Stepper`, and the Stepper is now the field `Root.Stepper(number: Int)`, rendered outside the read of `data.president` (`demos/presidents/src/application/pages/GalleryPage.tsx:107`). This doc holds that the button stays under the Previous and Next buttons and is read from `data.president` in a `Suspense` boundary of its own, with the fallback `null`. The alternative renders it in the figure under the `Nameplate`, inside the read of `data.president` that exists, with no new boundary, and the button is then above the Stepper.

## Words

- An execution is one call of an entrypoint's generated function. The call constructs the entrypoint's field on a record and returns `[value, cleanup]`.
- The value is what the entrypoint's field returns. The framework does not inspect it. In the presidents demo the value of every entrypoint is a React component.
- The cleanup destroys the execution. It calls the cleanup of every field that the execution constructed.
- The parameters of an entrypoint are the record of the field's entity and then the field's arguments in declared order ([positional-arguments.md](../past/positional-arguments.md) section 6). An entrypoint on a field without arguments has one parameter, the record.
- A list is an entrypoint function followed by the parameters of one call of it. Section 4 defines when two lists are equal.

## Today

The generated file of an entrypoint exports a function. That function is everything an application has.

```ts
// from demos/presidents/src/__isograph/Root/fields/GalleryPage/entrypoint.ts
export default (
  record: typeof Root__entity,
  ...parameters: Root__GalleryPage__parameters
) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

The demo calls it outside React and keeps the pair in component state. `load` calls the entrypoint of a route (`demos/presidents/src/application/App.tsx:40-49`). The entrypoint of the first address is executed when the module is evaluated, and the entrypoint of every later address in the `hashchange` listener, before the listener sets state. An effect calls the cleanup of the previous pair after the commit that replaces it.

```tsx
// from demos/presidents/src/application/App.tsx
function loadAddress(): LoadedRoute {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  return load(route);
}

const initiallyLoaded = loadAddress();

export function App() {
  const [loaded, setLoaded] = useState(initiallyLoaded);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's entrypoint constructed and cancels each request still
  // in flight.
  useEffect(() => loaded.entrypoint[1], [loaded]);

  useEffect(() => {
    const onHashChange = (): void => setLoaded(loadAddress());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);
  ...
  const [Page] = loaded.entrypoint;
```

The render in which the route changes has the page, and the new execution starts before the cleanup of the old one runs, because the execution happens before React renders. Two properties of that code remain as reasons for this doc. Question 1 for the owner asks whether they are enough.

- `React.StrictMode` runs every effect's cleanup once after mounting ([React docs](https://react.dev/reference/react/StrictMode)), so the effect would destroy the execution of the route on show while its page stays on screen. The demo turns Strict Mode off for that reason (`demos/presidents/src/main.tsx:9-10`).
- Every application writes the state that holds the route with its pair, the type of that state (`LoadedRoute`, `demos/presidents/src/application/App.tsx:24-38`), the effect that calls the cleanup, and the execution of the first value outside React.

`@isograph/disposable-types` exports `ParentCache` and `CacheItem` (`libs/isograph-disposable-types/src/index.ts:30-31`). Nothing in i2 reads them.

The demo's pages are fields on `Root`, whose backing type is `null` (`demos/presidents/src/data-layer/entities.ts:3`). `Root.GalleryPage` and `Root.LineagePage` declare the argument `number`, so their entrypoints take the record `null` and then the number. `Root.MountRushmorePage` declares no argument, so its entrypoint takes the record alone.

## What the application writes

The application creates one environment and renders one provider.

```tsx
// from demos/presidents/src/main.tsx
const environment = createIsographEnvironment();
...
createRoot(container).render(
  <IsographEnvironmentProvider environment={environment}>
    <App />
  </IsographEnvironmentProvider>,
);
```

A component passes the entrypoint and the entrypoint's parameters to `useLazyReference`. The hook returns the value. The first parameter is the record, and the arguments follow it.

```tsx
// from src/GalleryRoute.tsx, a file of an application
// `GalleryPage` is a field on Root that declares the argument `number`. The
// Root record is null, and the argument follows it.
export function GalleryRoute({
  number,
  onSelect,
}: { readonly number: number } & SelectProps) {
  const GalleryPage = useLazyReference(
    iso(`entrypoint Root.GalleryPage`),
    null,
    number,
  );
  return <GalleryPage onSelect={onSelect} />;
}

// `MountRushmorePage` declares no argument.
export function MountRushmoreRoute({ onSelect }: SelectProps) {
  const MountRushmorePage = useLazyReference(
    iso(`entrypoint Root.MountRushmorePage`),
    null,
  );
  return <MountRushmorePage onSelect={onSelect} />;
}
```

The two components above compile against the demo's generated files. The demo's own `App` passes its function `load` and the route to the hook (section "The demo").

The value has the type that the field returns. It does not have to be a component. `Root.presidentCount` here and `Root.SearchPage` below are not fields of the demo. The snippets that use them compile against stand-ins with the type that the compiler writes for such a field: the record, then a rest parameter with the field's tuple type.

```tsx
// from src/PresidentCount.tsx, a file of an application
export function PresidentCount() {
  const count = useLazyReference(iso(`entrypoint Root.presidentCount`), null);
  return <p>{count ?? 'unknown'}</p>;
}
```

TypeScript rejects a missing record, a missing argument, an extra argument, an argument of the wrong type, a record of the wrong entity and an object-literal argument with a property that the parameter's type does not have. Every call but the last compiles against the demo's generated files.

```tsx
// from src/TypeErrors.tsx, a file of an application
  // @ts-expect-error The argument is missing.
  useLazyReference(iso(`entrypoint Root.GalleryPage`), null);
  // @ts-expect-error The argument has the wrong type.
  useLazyReference(iso(`entrypoint Root.GalleryPage`), null, 'three');
  // @ts-expect-error There is one argument too many.
  useLazyReference(iso(`entrypoint Root.GalleryPage`), null, 3, 4);
  // @ts-expect-error The record is not a Root record.
  useLazyReference(iso(`entrypoint Root.GalleryPage`), 3, 3);
  // @ts-expect-error The record is not a Root record.
  useLazyReference(iso(`entrypoint Root.MountRushmorePage`), 3);
  // @ts-expect-error The record is missing.
  useLazyReference(iso(`entrypoint Root.MountRushmorePage`));
  useLazyReference(iso(`entrypoint Root.SearchPage`), null, {
    party: 'Whig',
    century: 19,
    // @ts-expect-error Filter has no property `extra`.
    extra: 1,
  });
```

`useImperativeReference` executes the entrypoint when the application calls `load`. `load` takes the same parameters as the entrypoint, the record first. The demo's new field `President.LineageButton` is the example (section "The demo" has the file).

```tsx
// from demos/presidents/src/application/components/LineageButton.tsx
    const { state, load } = useImperativeReference(
      iso(`entrypoint President.Lineage`),
    );
    switch (state.kind) {
      case 'Unassigned':
        return (
          <button type="button" className="step" onClick={() => load(self)}>
            Show who came before
          </button>
        );
      case 'Assigned':
        return (
          <ol className="lineage">
            <state.value onSelect={onSelect} />
          </ol>
        );
    }
```

### From a route

A route's parameter becomes a parameter of the entrypoint. The API names no router. React Router's data router is the example here, and section 12 states which properties of the API the example relies on. The snippets compiled against the types of `react-router` 7.18.7 and a stand-in with the type of the demo's `entrypoint Root.GalleryPage`.

The route's component calls the hook with the number from the URL. React Router keeps the component mounted while only the parameter changes (tested), and the hook executes the entrypoint for the new number and destroys the execution of the old number.

```tsx
// from src/routes.tsx, a file of an application
// The route's parameter is the entrypoint's argument. The hook executes the
// entrypoint when the parameter changes and destroys the execution of the
// parameter before it.
function GalleryRoute() {
  const number = Number(useParams().number);
  const navigate = useNavigate();
  const GalleryPage = useLazyReference(
    iso(`entrypoint Root.GalleryPage`),
    null,
    number,
  );
  return <GalleryPage onSelect={(next) => navigate(`/gallery/${next}`)} />;
}

export const routerWithHook = createBrowserRouter([
  { path: '/gallery/:number', Component: GalleryRoute },
]);
```

That is all a route needs. An application that wants the execution to start when the navigation starts, before React renders the route, adds a loader that calls `loadEntrypoint`. The route's component does not change. It passes an equal list to `useLazyReference` and gets the execution that the loader started.

```ts
// from src/environment.ts, a file of an application
import { createIsographEnvironment } from '@isograph/react';

export const environment = createIsographEnvironment();
```

```tsx
// from src/routes.tsx, a file of an application
// Executes the entrypoint when the navigation starts. `GalleryRoute` passes
// an equal list to `useLazyReference` and takes this execution over.
function galleryLoader({ params, request }: LoaderFunctionArgs): null {
  const release = loadEntrypoint(
    environment,
    iso(`entrypoint Root.GalleryPage`),
    null,
    Number(params.number),
  );
  request.signal.addEventListener('abort', release, { once: true });
  return null;
}

export const routerWithLoader = createBrowserRouter([
  {
    path: '/gallery/:number',
    loader: galleryLoader,
    // Without this, a revalidation more than 5 seconds after the navigation
    // runs the loader again for the page that is on screen, which executes
    // the entrypoint again and destroys that execution 5 seconds later.
    shouldRevalidate: ({ currentParams, nextParams }) =>
      currentParams.number !== nextParams.number,
    Component: GalleryRoute,
  },
]);
```

The application passes the object that `src/environment.ts` exports to `IsographEnvironmentProvider`. The loader returns `null` and does not wait for anything. Section 12 states what owns the execution between the loader's call and the component's render, and what happens to the execution of a navigation that the router cancels.

### Outside a component and outside a router

A test or a script calls the generated function itself, as the demo does today, and owns the cleanup. `@isograph/react` adds nothing for that case.

## The exported surface of `@isograph/react`

```ts
// from libs/isograph-react/src/index.ts
export {
  createIsographEnvironment,
  type IsographEnvironment,
} from './core/IsographEnvironment';
export { loadEntrypoint } from './core/loadEntrypoint';
export {
  IsographEnvironmentProvider,
  type IsographEnvironmentProviderProps,
} from './react/IsographEnvironmentProvider';
export {
  type ImperativeReferenceState,
  useImperativeReference,
  type UseImperativeReferenceResult,
} from './react/useImperativeReference';
export { useLazyReference } from './react/useLazyReference';
```

These are the signatures. The section "The packages" has every file in full.

```ts
// from libs/isograph-react/src/react/useLazyReference.ts
export function useLazyReference<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  ...parameters: NoInfer<TParameters>
): TValue;
```

```ts
// from libs/isograph-react/src/react/useImperativeReference.ts
export type ImperativeReferenceState<TValue> =
  | { readonly kind: 'Unassigned' }
  | Assigned<TValue>;

type Assigned<TValue> = {
  readonly kind: 'Assigned';
  readonly value: TValue;
};

export type UseImperativeReferenceResult<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
> = {
  readonly state: ImperativeReferenceState<TValue>;
  readonly load: (...parameters: TParameters) => void;
};

export function useImperativeReference<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
): UseImperativeReferenceResult<TParameters, TValue>;
```

```ts
// from libs/isograph-react/src/core/loadEntrypoint.ts
export function loadEntrypoint<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  environment: IsographEnvironment,
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  ...parameters: NoInfer<TParameters>
): CleanupFn;
```

```ts
// from libs/isograph-react/src/core/IsographEnvironment.ts
export type IsographEnvironment = {
  readonly entrypointCache: EntrypointCacheNode;
};

export function createIsographEnvironment(): IsographEnvironment;
```

```tsx
// from libs/isograph-react/src/react/IsographEnvironmentProvider.tsx
export type IsographEnvironmentProviderProps = {
  readonly environment: IsographEnvironment;
  readonly children: ReactNode;
};

export function IsographEnvironmentProvider({
  environment,
  children,
}: IsographEnvironmentProviderProps): React.ReactElement;
```

## 1. What the application calls

Upstream has two steps. `useLazyReference` takes the entrypoint and a variables object, sends the network request, and returns a fragment reference. `useResult`, `FragmentReader` or `FragmentRenderer` reads the fragment reference from the store, subscribes to the records it read, and returns the value.

```ts
// external isograph/libs/isograph-react/src/react/useLazyReference.ts
  variables: ExtractParameters<TReadFromStore>,
  ...[fetchOptions]: TNormalizationAst extends NormalizationAstLoader
    ? [fetchOptions: RequiredFetchOptions<TClientFieldValue>]
    : [fetchOptions?: FetchOptions<TClientFieldValue, TRawResponseType>]
): NormalizationAst | NormalizationAstLoader extends TNormalizationAst
  ? unknown
  : {
      fragmentReference: FragmentReference<TReadFromStore, TClientFieldValue>;
    } {
```

```tsx
// external isograph/docs-website/docs/quickstart.md
export default function HomePageRoute() {
  const { fragmentReference } = useLazyReference(
    iso(`entrypoint Root.HomePage`),
    {
      /* query variables */
    },
  );
  const HomePage = useResult(fragmentReference);
  return <HomePage />;
}
```

The citations are `../isograph/libs/isograph-react/src/react/useLazyReference.ts:19-39`, `../isograph/libs/isograph-react/src/react/useResult.ts:16-67`, `../isograph/libs/isograph-react/src/react/FragmentReader.tsx:10-29`, `../isograph/libs/isograph-react/src/react/FragmentRenderer.tsx:17-53` and `../isograph/docs-website/docs/quickstart.md:380-389`.

The two steps exist upstream because the request and the read are separate. The request starts in the first step. The second step reads a store, can suspend, and can run in another component and more than once. In i2 one synchronous call does both. `executeEntrypoint` runs the plan and returns the value (`libs/isograph-runtime/src/executionPlan.ts:204-211`). i2 has no store to read later and no fragment to read with.

- Option (a) keeps two steps: `useLazyReference` returns `{ fragmentReference }`, and `useResult(fragmentReference)` returns the value. The fragment reference would be an object that holds the value, and `useResult` would return that property. `FragmentReader` and `FragmentRenderer` would call that function. Each of the three would have no behavior of its own, and the name `FragmentReference` would name a GraphQL concept that i2 does not have.
- Option (b) has one step: `useLazyReference` returns the value.

This doc holds (b). The hook's first parameter is the entrypoint, as upstream. The variables object becomes the entrypoint's parameters, written in place, because arguments are positional and the record is a parameter. `fetchOptions` has no counterpart, because it tells upstream whether to send a network request when the store already has the data (`../isograph/libs/isograph-react/src/core/check.ts:13-27`), and i2 has neither a store nor a network request.

The name `useLazyReference` is upstream's. Under (b) the hook returns a value and no reference, so the word "Reference" describes nothing in i2. This doc keeps the upstream name as the baseline and raises it as open question 2.

The record is the first parameter of every call through the hooks and through `loadEntrypoint`, in the position in which the generated function takes it. That includes `null` for an entity whose backing type is `null`, such as `Root` in the demo (`demos/presidents/src/data-layer/entities.ts:3`). The owner decided it in these words: "i dont want to remove null that's fine". The API does not hide the record, does not give it a default, and does not treat `null` differently from another record. `useLazyReference(entrypoint, ...parameters)` passes `parameters` to the entrypoint unchanged.

## 2. The lifetime of an execution

Upstream creates the fragment reference during render and stores it in a `ParentCache` on the environment (`../isograph/libs/isograph-react/src/core/getOrCreateCacheForArtifact.ts:55-85`, `../isograph/libs/isograph-react/src/core/cache.ts:34-47`). `useLazyDisposableState` and `useCachedResponsivePrecommitValue` keep it alive (`../isograph/libs/isograph-react-disposable-state/src/useLazyDisposableState.ts:18-57`, `../isograph/libs/isograph-react-disposable-state/src/useCachedResponsivePrecommitValue.ts:40-116`). This doc holds the same mechanism, with the same two hooks. These are its steps for one `useLazyReference` call.

1. During a render whose entrypoint and parameters differ from the committed ones, and during the first render, the hook asks the `ParentCache` of that entrypoint and those parameters for its item (`getOrPopulateAndTemporaryRetain`, `libs/isograph-disposable-types/src/ParentCache.ts:51-55`). An empty cache calls the entrypoint. That call is the execution. The cache takes a temporary retain, which a timer releases after 5000 ms (`libs/isograph-disposable-types/src/CacheItem.ts:3`, `libs/isograph-disposable-types/src/CacheItem.ts:245-248`).
2. The hook returns the value in that same render.
3. When the render commits, an effect replaces the temporary retain with a permanent retain (`../isograph/libs/isograph-react-disposable-state/src/useCachedResponsivePrecommitValue.ts:78-86`). The component now holds the execution.
4. When the component unmounts, or when a render with a different entrypoint or different parameters commits, the effect's cleanup releases the permanent retain.
5. The cache calls the execution's cleanup when the last retain of the execution is released (`libs/isograph-disposable-types/src/CacheItem.ts:330-348`).

The tests showed these properties. The first three hold with and without `React.StrictMode`. The fourth was tested without it.

- A mount executes the entrypoint once and has the value in the first render (tested).
- Nothing calls the cleanup while the component stays mounted, including 60 seconds after the mount (tested).
- An unmount calls the cleanup once (tested).
- A render that never commits loses its execution when the 5000 ms end. The test used a component that suspends before it mounts and is then removed (tested).

A render that does not commit produces no event that a hook can observe. React keeps no state of a render that suspended before it mounted ("React does not preserve any state for renders that got suspended before they were able to mount for the first time", [React docs](https://react.dev/reference/react/Suspense#caveats)). The timer stands in for that missing event. These are its costs.

- A component that calls `useLazyReference` has to commit within 5 seconds of the render that executed. If it commits later, the commit finds the cache empty, executes the entrypoint again and renders again with the second value (`../isograph/libs/isograph-react-disposable-state/src/useCachedResponsivePrecommitValue.ts:89-103`). This path was read in the code and was not tested.
- A render that stays suspended for more than 5 seconds before it commits loses its execution. That render is a first render, or a render inside a transition, in which React keeps the committed content on screen ("It only waits long enough to avoid hiding already revealed content", [React docs](https://react.dev/reference/react/Suspense#preventing-already-revealed-content-from-hiding)). When React retries a first render, the hook executes again (tested). The case that fails is a cleanup that cancels the request that the render waits for. The demo's `fetchDisposable` cancels, and the promise of a cancelled request never settles (`demos/presidents/src/data-layer/fakeEndpoint.ts:347-377`). In a transition to a page that needed 6 seconds, the hook destroyed the new execution after 5 seconds, React did not retry, and the new page did not appear in the 60 seconds that the test observed. With a cancelled promise that rejects, React retried, the hook executed again, and the request started again every 5 seconds and never ended (tested). An application avoids these cases when the component that calls `useLazyReference` commits without waiting for data. Two shapes give that. In the first, the value is a component that renders its own `Suspense` boundaries around what it reads, as each page of the demo does (`demos/presidents/src/application/pages/GalleryPage.tsx:32-104`). Each execution returns a new component (section 10), so the boundaries inside it are new, and a transition does not wait for a new boundary ([React docs](https://react.dev/reference/react/Suspense#preventing-already-revealed-content-from-hiding)). A caller of such a page committed at once inside a transition, and a load of 6 seconds completed (tested). In the second, the caller renders a `Suspense` boundary around the value with a `key` that changes with the parameters ([React docs](https://react.dev/reference/react/Suspense#resetting-suspense-boundaries-on-navigation)). A caller with a keyed boundary committed at once, and a load of 6 seconds completed (tested). This is open question 13.
- A discarded render delays a cleanup by up to 5 seconds. Under Strict Mode, React calls a component function twice in development ([React docs](https://react.dev/reference/react/StrictMode)), and the second call takes a temporary retain that no commit replaces. When the component moves to another execution within 5 seconds of that render, the cleanup of the first execution runs when the timer fires (tested).
- The value 5000 is a constant. `ParentCache` accepts an option for it (`libs/isograph-disposable-types/src/ParentCache.ts:30`). Upstream passes none (`../isograph/libs/isograph-react/src/core/cache.ts:43`), and this doc passes none. This is open question 9.

## 3. Render or effect

Upstream executes during render (`../isograph/libs/isograph-react/src/react/useLazyReference.ts:50-59`). The upstream quickstart says that `useLazyReference` makes a network request when it is first rendered (`../isograph/docs-website/docs/quickstart.md:367`).

- Option (A) executes in an effect. It needs no cache, no timer and no provider. It has no value in the render that requests it, so the hook's return type gains a state without a value, and every caller handles that state. Under Strict Mode it executes, cleans up and executes again on mount, so each request of the entrypoint starts twice in development. The events are execute 1, cleanup 1, execute 2 (tested). A transition cannot keep the old page until the new one is ready, because the execution starts after the commit. On a server it never executes, because effects do not run during server rendering ([React docs](https://react.dev/reference/react/useEffect#caveats)). `useLayoutEffect` in place of `useEffect` removes the painted frame without a page, because React processes a state update from a layout effect before the browser repaints ([React docs](https://react.dev/reference/react/useLayoutEffect)). It does not change the other costs.
- Option (B) executes during render and keeps the execution in a cache outside the component until the commit. This is section 2. It has the value in the first render and executes once under Strict Mode. Its costs are the timer of section 2, the shared mutable cache of section 7, and the rule below.
- Option (C) executes in a `useState` initializer. React offers no cleanup for a state initializer. Under Strict Mode the initializer runs twice and nothing cleans up the first execution, and a render that suspends before it mounts leaves its execution without cleanup (tested).

This doc holds (B), which is upstream's behavior. (A) changes the hook's return type for every caller and doubles every request in development. (C) leaks.

(B) has one more consequence. The functions of the entrypoint's fields run during a React render. A field function must not synchronously cause a state update of a mounted component. When a field function notifies a `useSyncExternalStore` subscriber during the render of another component, React logs "Cannot update a component while rendering a different component" (tested). The demo's `log` calls its listeners synchronously (`demos/presidents/src/log.ts:39`), and `Log` subscribes to it with `useSyncExternalStore` (`demos/presidents/src/application/Log.tsx:5`). Section "The demo" changes `log` to notify its listeners in a microtask. Starting a request, creating a promise and creating a component inside a field function are not state updates and need no change.

Under (B), inside `startTransition`, the page of the old execution stays on screen until the page of the new execution can commit, the new execution starts during the transition's render, and the old execution's cleanup runs after the commit (tested with a page that needed 2 seconds). Section 2 states what happens when the new page needs more than 5 seconds.

## 4. The identity of an execution

Upstream identifies a fragment reference by a string: the query text or the persisted operation id, followed by `JSON.stringify(stableCopy(variables))` (`../isograph/libs/isograph-react/src/core/getOrCreateCacheForArtifact.ts:42-54`). The string is a property name in `environment.fragmentCache` (`../isograph/libs/isograph-react/src/core/IsographEnvironment.ts:83`).

i2 has no query text. Its parameters are a record and arguments, and each has the backing type of an entity, which is any TypeScript type. A record can be `null`, a class instance, a function or a `PromiseWrapper`. `JSON.stringify` does not distinguish two functions or two class instances, and calling it means that the framework inspects values that it must pass through untouched.

- Option (a) is upstream's string key over `JSON.stringify`. It treats `{ party: 'Whig' }` on two renders as one key. It requires every record and argument to have a JSON form that identifies it.
- Option (b) compares the environment, the entrypoint function and each parameter by position, the way a `Map` compares keys (SameValueZero). Two objects are equal when they are the same object.
- Option (c) takes an explicit key from the caller. Every call site then states an identity that the parameters already state.

This doc holds (b). The identity of an execution is the list of the entrypoint function followed by the parameters, looked up in the environment's map. The deviation from upstream exists because the framework does not inspect values.

These are the consequences.

- A changed primitive argument (`3` to `4`) is a different list. The hook executes the entrypoint with the new parameters during that render. The new execution starts before the old execution's cleanup runs, and the cleanup runs after the commit (tested). Two executions are alive between the render and the commit.
- A field whose cleanup writes a value that another execution also writes has to tolerate that order. The demo's `President.TabTitle` sets `document.title` when it is constructed, and its cleanup sets the title back (`demos/presidents/src/application/components/TabTitle.ts:12-21`). When the cleanup of the old execution runs after the `TabTitle` of the new execution was constructed, the tab shows the title without a name. In the demo the new `TabTitle` is constructed when a request has ended, and the old cleanup runs at the commit, so the name stays. Under Strict Mode the old cleanup can run 5 seconds late (section 2), and the name of the president on show then disappeared from the title (tested).
- An argument that is a new object or array on every render is a different list on every render. Three renders with an object literal as the argument are three executions (tested). The caller passes the same object on every render with `useMemo` or a module constant.

```tsx
// from src/SearchRoute.tsx, a file of an application
  const filter = useMemo(() => ({ party, century }), [party, century]);
  const SearchPage = useLazyReference(
    iso(`entrypoint Root.SearchPage`),
    null,
    filter,
  );
```

- The entrypoint function is the same function on every render. Each transform replaces `iso(...)` of an entrypoint with a reference to the default export of `entrypoint.ts`, as a hoisted import or as a `require` call (`libs/isograph-babel-plugin/compileTag.js:32-41`, `libs/isograph-babel-plugin/compileTag.js:162-184`, `crates/swc_isograph_plugin/src/lib.rs:347-378`). A module is evaluated once, so the export is one function. A function that the application wraps around an entrypoint has to be the same function on every render as well. The demo's function `load`, which calls the entrypoint of a route, is declared at module scope (`demos/presidents/src/application/App.tsx:40-49`). A wrapper that is created inside a component is a new function on every render, and so a new list.
- Two components share an execution only while the `ParentCache` holds it. The cache holds an execution from the render or the call of `loadEntrypoint` that executed until its last temporary retain is replaced at a commit, released or expires. Two components that render with equal lists in one pass get one execution, and a component that mounts after the first one committed gets a second execution (tested). Upstream has the same property. An application that needs one execution for two components calls the hook in their common parent and passes the value down. This is open question 12.
- Each distinct list of primitive values keeps one node in the environment's map for the environment's lifetime. The node holds an empty `ParentCache` after the cleanup. A node that is reached through an object or a function is held weakly and is collected with that object. Upstream also keeps one `ParentCache` per key and never removes it (`../isograph/libs/isograph-react/src/core/cache.ts:42-46`). `ParentCache` has no notification that it became empty (`libs/isograph-disposable-types/src/ParentCache.ts:28-29`).

[runtime/parameters.md](../past/runtime/parameters.md) P5 plans a `context` input of a field. [positional-arguments.md](../past/positional-arguments.md) section 6 neither adds it nor reserves a place for it. If `context` becomes a parameter of the generated function, `useLazyReference` passes it through and compares it like every other position, so the application passes the same context object on every render, and the signature of the hook does not change. `IsographEnvironment` is not that context.

## 5. The lazy form and the imperative form

Upstream has both. `useImperativeReference` returns the fragment reference, or `null` before the first load, and a function that loads.

```ts
// external isograph/libs/isograph-react/src/react/useImperativeReference.ts
export type UseImperativeReferenceResult<
  TReadFromStore extends UnknownTReadFromStore,
  TClientFieldValue,
  TNormalizationAst extends NormalizationAst | NormalizationAstLoader,
  TRawResponseType,
> = {
  fragmentReference: FragmentReference<
    TReadFromStore,
    TClientFieldValue
  > | null;
  loadFragmentReference: (
    variables: ExtractParameters<TReadFromStore>,
    ...[fetchOptions]: NormalizationAstLoader extends TNormalizationAst
      ? [fetchOptions: RequiredFetchOptions<TClientFieldValue>]
      : [fetchOptions?: FetchOptions<TClientFieldValue, TRawResponseType>]
  ) => void;
};
```

The citations are `../isograph/libs/isograph-react/src/react/useImperativeReference.ts:25-41` for the type and `../isograph/libs/isograph-react/src/react/useImperativeReference.ts:43-100` for the hook. The hook stores the fragment reference with `useUpdatableDisposableState` (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:61-123`).

This doc keeps both forms and the hook `useUpdatableDisposableState`. These are the semantics. The first four were tested with and without Strict Mode, and the fifth without it.

- Before the first `load`, `state` is `{ kind: 'Unassigned' }`.
- `load(record, ...arguments)` calls the entrypoint synchronously in the caller's stack, which is an event handler or an effect. It then sets React state, and the next render has `{ kind: 'Assigned', value }`.
- A second `load` executes again. The first execution's cleanup runs after the commit that shows the second value (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:93-107`). The events are execute 1, execute 2, cleanup 1.
- An unmount calls the cleanup of every execution that is still alive (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:109-117`).
- `load` called during render, before the component committed, throws "Calling setState before the component has committed is unsafe and disallowed." (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:75-79`). An execution that a discarded render created would have no cleanup.

`useImperativeReference` reads no environment. Every execution belongs to the component that called `load`, so no cache is involved and the hook works without a provider.

Two shapes differ from upstream.

- The state is a tagged union. Upstream's `fragmentReference: T | null` uses `null` for "not loaded" (`../isograph/libs/isograph-react/src/react/useImperativeReference.ts:67`). A fragment reference is never `null`, but the value of an entrypoint can be `null`, so `null` would mean two things. The alternative `TValue | UnassignedState` with upstream's `UNASSIGNED_STATE` symbol (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:5-6`) needs a cast inside the hook, because `setState` takes `ItemCleanupPair<Exclude<T, UnassignedState>>`. The variant names follow `UNASSIGNED_STATE`.
- The fields are `state` and `load`. Upstream's `fragmentReference` and `loadFragmentReference` name the fragment reference, which i2 does not have. `state` is the word that `useUpdatableDisposableState` returns (`../isograph/libs/isograph-react-disposable-state/src/useUpdatableDisposableState.ts:8-11`). `load` is `loadFragmentReference` without the name of the type. This is open question 3.

`load` takes the parameters without `NoInfer`, because `TParameters` is already fixed by the entrypoint when the application calls `load`.

## 6. Suspense and errors

Upstream's `useResult` decides whether to suspend and whether to throw. It takes `networkRequestOptions`, with `suspendIfInFlight` defaulting to `false` and `throwOnNetworkError` defaulting to `true` (`../isograph/libs/isograph-react/src/core/read.ts:972-981`), and applies them to the fragment reference's network request (`../isograph/libs/isograph-react/src/react/maybeUnwrapNetworkRequest.ts:4-17`).

`@isograph/react` in i2 offers nothing for suspending and nothing for errors. The hooks are generic over `TValue` without a constraint and never read the value. A fetching field's function returns whatever the application's helper returns. In the demo a reader of a field that fetches receives a `PromiseWrapper` (`demos/presidents/src/data-layer/promisedRecord.ts:44-48`), and the component `ReadPromiseWrapper` reads it with `readPromise` from `@isograph/runtime` (`demos/presidents/src/application/ReadPromiseWrapper.tsx:4-12`), which returns the value, throws the error or throws the promise (`libs/isograph-runtime/src/PromiseWrapper.ts:66-77`). The component that calls `readPromise` suspends, and the nearest `Suspense` boundary above it shows its fallback. The application places the boundaries. `useLazyReference` itself never suspends, because `executeEntrypoint` is synchronous.

An entrypoint whose execution throws during render throws out of `useLazyReference`. The nearest error boundary receives the error (tested). The cache stores nothing for a throwing execution, because `CacheItem`'s constructor calls the factory before it assigns its state (`libs/isograph-disposable-types/src/CacheItem.ts:80`). Two facts follow.

- React renders a throwing component more than once before it gives up. With React 18.3.1 in development the entrypoint ran 4 times before the boundary showed the error (tested).
- `runPlan` has no `try` (`libs/isograph-runtime/src/executionPlan.ts:218-291`). The steps that ran before the throwing step keep what they started, and nothing calls their cleanups. With the fact above, a request that starts before a throwing step starts 4 times and is never cancelled. This is a property of the executor. This doc does not change it. It is open question 14.

## 7. Where the code lives, and the provider

Upstream has `@isograph/react`, which depends on `react` as a peer and on `@isograph/react-disposable-state`, `@isograph/disposable-types` and `@isograph/reference-counted-pointer` (`../isograph/libs/isograph-react/package.json:20-27`). Its environment holds the store, the network function, the subscriptions and the caches (`../isograph/libs/isograph-react/src/core/IsographEnvironment.ts:73-93`). The application creates it with a store and a network function and passes it to `IsographEnvironmentProvider` (`../isograph/libs/isograph-react/src/react/createIsographEnvironment.ts:10-23`, `../isograph/demos/pet-demo/pages/_app.tsx:67-83`).

This doc adds two workspace packages with upstream's names.

- `libs/isograph-react-disposable-state` is the package `@isograph/react-disposable-state`. It holds the five hooks that sections 2 and 5 use. It depends on `@isograph/disposable-types` and has `react` as a peer.
- `libs/isograph-react` is the package `@isograph/react`. It depends on `@isograph/disposable-types` and `@isograph/react-disposable-state` and has `react` as a peer. It does not depend on `@isograph/runtime`, because its only type from the framework is `ItemCleanupPair`.

`@isograph/runtime` gets no React import. An application that executes entrypoints without React depends on it alone.

`useLazyReference` needs the cache of section 2 to live somewhere that outlasts a discarded render.

- Option (a) is a module-level `Map` in `@isograph/react`. It needs no provider. It is ambient state. Two React roots in one page, and two requests in one server process, would share an execution when their lists are equal, and the list of `Root.MountRushmorePage` with the record `null` is equal for every user.
- Option (b) is an object that the application creates and passes through a React context, as upstream.

This doc holds (b). `IsographEnvironment` has one field, the map of section 4. It is the counterpart of upstream's `fragmentCache` field. `createIsographEnvironment` takes no arguments, because every other field of upstream's environment belongs to the store or to the network function. `IsographEnvironmentProvider` and `useIsographEnvironment` are upstream's file, copied. `useIsographEnvironment` throws when no provider is above the caller (`../isograph/libs/isograph-react/src/react/IsographEnvironmentProvider.tsx:25-34`). The package does not export `useIsographEnvironment`, because nothing outside the package reads the environment.

The application creates the environment outside React or in state that React keeps, so that a discarded render does not create a second one. The demo creates it at module level in `main.tsx`. A loader of a router runs outside React and has no React context to read, so it imports the environment from a module (section 12).

The five hooks are ported into the workspace. The alternative is a dependency on the published `@isograph/react-disposable-state` 0.6.0. That package contains its own `ParentCache` and `CacheItem` classes (`../isograph/libs/isograph-react-disposable-state/src/index.ts:3-4`) and depends on the published `@isograph/disposable-types` 0.6.0. An application would then install two packages named `@isograph/disposable-types` and two copies of `ParentCache` and `CacheItem`, and i2's copies would stay without a reader. The published `useLazyDisposableState` also throws for a value that is `null` (section "The packages", delta 2).

## 8. Types

Upstream carries four type parameters through `IsographEntrypoint` (`../isograph/libs/isograph-react/src/react/useLazyReference.ts:19-30`) and extracts the variables type with `ExtractParameters<TReadFromStore>`.

In i2 the entrypoint is a function, and its type states everything. The generated function takes the record and then a rest parameter with the field's tuple type ([positional-arguments/06-plan-arguments.md](../past/positional-arguments/06-plan-arguments.md)).

```ts
// from demos/presidents/src/__isograph/Root/fields/GalleryPage/entrypoint.ts
export default (
  record: typeof Root__entity,
  ...parameters: Root__GalleryPage__parameters
) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

```ts
// from demos/presidents/src/__isograph/Root/fields/GalleryPage/parameters_type.ts
export type Root__GalleryPage__parameters = readonly [
  number: typeof Int__entity,
];
```

The function of a field without arguments takes the record alone.

```ts
// from demos/presidents/src/__isograph/Root/fields/MountRushmorePage/entrypoint.ts
export default (record: typeof Root__entity) =>
  executeEntrypoint(executionPlan(), [], record) as ItemCleanupPair<
    Root__MountRushmorePage__output_type
  >;
```

`iso.ts` has one overload per entrypoint literal that returns `typeof` the generated function (`demos/presidents/src/__isograph/iso.ts:57-67`). The hook's signature has two type parameters.

- `TParameters extends ReadonlyArray<unknown>` is the tuple of the function's parameters, the record included. TypeScript infers it from the entrypoint.
- `TValue` is the type inside `ItemCleanupPair`. It is the hook's return type.
- `...parameters: NoInfer<TParameters>` checks the remaining arguments against the tuple. `NoInfer` makes TypeScript infer the tuple from the entrypoint alone. Without it TypeScript also infers from the arguments, and it then accepts an object literal with a property that the parameter's type does not have. Both forms were compiled. With `NoInfer` the extra property is an error, and without it the call compiles. `NoInfer` requires TypeScript 5.4. The repository uses 5.6.3. This is open question 10.

The same signature types a function with one parameter and a function with a rest parameter. The calls and the errors of section "What the application writes" were compiled against the demo's generated functions, and the calls of `Root.presidentCount` and `Root.SearchPage`, which are not fields of the demo, against stand-ins of the shape above.

The generated files need no new type. `Parameters<typeof entrypoint>` and `ReturnType<typeof entrypoint>` give an application the two types when it wants to name them, so upstream's `ExtractParameters`, `ExtractClientFieldValue` and `FragmentReferenceOfEntrypoint` have no counterpart.

## 9. Generated files and transforms

Upstream's entrypoint artifact is an object with `kind: 'Entrypoint'`, the network request info, the normalization AST and the reader (`../isograph/libs/isograph-react/src/core/entrypoint.ts:77-93`). `useLazyReference` checks the `kind` at run time (`../isograph/libs/isograph-react/src/react/useLazyReference.ts:42-48`).

This design changes no generated file and neither transform. The hooks and `loadEntrypoint` take the function that `entrypoint.ts` already exports. The compiler writes `entrypoint.ts` for an entrypoint on any entity, with that entity's record type as the first parameter. The demo's three entrypoints are on `Root`. A run of the compiler on a copy of the demo with the edits of section "The demo", which add the literal `entrypoint President.Lineage`, wrote `President/fields/Lineage/entrypoint.ts` with the parameter `record: typeof President__entity` and added the overload to `iso.ts`.

The hooks and `loadEntrypoint` accept every function that returns an `ItemCleanupPair`. No type marks a generated entrypoint, and nothing checks at run time that the function is one. The demo's `App` passes its own function `load`, which calls a generated entrypoint (section "The demo").

## 10. Components as values, and remount

Upstream wraps a component field in a component that reads the store and subscribes (`../isograph/libs/isograph-react/src/react/useResult.ts:29-36`), and `FragmentRenderer` renders it with `additionalProps`.

In i2 a component is a value like any other. The field's function returns a function, and the application renders it: `const Page = useLazyReference(...); return <Page />;`. Render props are the component's own parameters, as `onSelect` is for the demo's pages (`demos/presidents/src/application/component.ts:9-11`). No `FragmentRenderer` is needed.

Each execution runs the field's function again and gets a new function. React treats a different function at the same position as a different component type, unmounts the old subtree and mounts a new one. After an argument change the page of the first execution unmounted and the page of the second mounted (tested). State inside the old page is lost. That behavior is decided. A different argument value is a different execution, and everything is constructed again.

## 11. Server rendering and server components

The upstream pet demo is a Next.js application that creates the environment in `pages/_app.tsx` and calls the hooks in its pages (`../isograph/demos/pet-demo/pages/_app.tsx:67-83`).

This doc designs a client hook. These statements describe what the design does on a server. None of them was tested.

- During server rendering `useLazyReference` executes the entrypoint, because it executes during render. Effects do not run on the server ([React docs](https://react.dev/reference/react/useEffect#caveats)), so no permanent retain replaces the temporary one. The execution's cleanup runs 5 seconds after the last render that read it. A streamed response that takes longer has its requests cancelled while it still renders.
- One environment per request keeps two requests from sharing an execution.
- Hydration executes the entrypoint again in the browser. Nothing transfers a value or a request from the server.
- A Server Component cannot call the hooks, because they use `useContext`, `useState`, `useRef` and `useEffect` ("Server Components are not sent to the browser, so they cannot use interactive APIs like `useState`", [React docs](https://react.dev/reference/rsc/server-components)). A Server Component can call the generated function directly. When it calls the cleanup is not decided.

This doc does not decide the retain time on a server, the transfer of values to the client, or an API for Server Components. This is open question 15.

## 12. Routes

Upstream has no API for a router. Its pet demo is a Next.js application. A page reads the route's parameter with `useRouter` and renders a component that calls `useLazyReference` with the parameter in the variables object (`../isograph/demos/pet-demo/pages/pet/[id].tsx:8-25`, `../isograph/demos/pet-demo/src/components/PetDetailRoute.tsx:78-93`). Upstream exports no function that starts a request before a component renders.

`@isograph/react` has no dependency on a router, and no export names one. A router integration uses these five properties of the API.

1. `useLazyReference` identifies an execution by its list (section 4). A route's component that stays mounted while its parameter changes passes a different list, and the hook executes for the new parameter and destroys the execution of the old one. The component needs no `key` for that.
2. A parameter of a URL is a string, and a number that the component computes from it is a primitive. Two equal primitives are equal positions of a list. A render that the router causes without a change of the parameters passes an equal list and executes nothing.
3. An unmount destroys the execution (section 2). A navigation to another route unmounts the route's component.
4. The application creates the environment outside React (section 7). Code that runs outside React, such as a loader, imports the object that the provider receives.
5. `loadEntrypoint(environment, entrypoint, ...parameters)` executes outside a component, and `useLazyReference` with an equal list takes the execution over. The rules of its lifetime are below.

The rest of this section works through React Router's data router. These are the facts about it that the section uses.

- A loader runs before the route's component renders. "Route loaders provide data to route components before they are rendered" ([React Router docs](https://reactrouter.com/start/data/route-object)). A loader receives `params` and `request`.
- A new navigation cancels the one in flight. "Like the browser, interrupted navigations with links and form submissions will cancel in flight data requests and immediately process the new event" ([React Router docs](https://reactrouter.com/explanation/race-conditions)). The documentation shows a loader that passes `request.signal` to `fetch` and does not state when the signal aborts. The `request.signal` of a loader was aborted when a second navigation superseded its navigation (tested). The signal of a navigation that completed was not aborted by a later navigation (tested).
- The router calls a loader again without a change of route. "A route loader is revalidated when: its own route params change, any change to URL search params, after an action is called and returns a non-error status code" ([React Router docs](https://reactrouter.com/start/data/route-object)). "A GET navigation to the exact same URL is treated like a page refresh and all loaders are revalidated" ([React Router docs](https://reactrouter.com/how-to/optimize-revalidation)). `useRevalidator` runs them on request ([React Router docs](https://reactrouter.com/api/hooks/useRevalidator)). `shouldRevalidate` on a route decides for that route's loader.
- The documentation of `loader` describes no call that tells a route that the router discarded the result of its loader. `request.signal` is all that a loader has.
- "In v7, that became the default behavior and all router state updates are currently wrapped in `React.startTransition`" ([React Router docs](https://reactrouter.com/explanation/react-transitions)). `useTransitions={false}` on `RouterProvider` turns that off.

### The execution starts in the route's component

The route's component calls `useLazyReference` with the parameter, as section "From a route" shows. These three were tested with `createMemoryRouter`, with and without Strict Mode.

- The first render of the route executes once.
- A navigation from `/gallery/3` to `/gallery/4` keeps the route's component mounted, executes with 4 during that render, and calls the cleanup of 3 after the commit.
- A navigation to another route unmounts the component and calls the cleanup.

The hook owns the cleanup in each of them, by the rules of section 2. Nothing in this form runs outside React.

The execution starts when React renders the route's component. The router renders it after it has awaited every loader of the navigation and every `lazy` route module ("load component and loader in parallel before rendering", [React Router docs](https://reactrouter.com/start/data/route-object)). A navigation with neither has nothing to wait for.

The router's transitions bring the 5 seconds of section 2 into every navigation between two URLs of one route. When the value is a component that suspends outside a boundary of its own, and the route's component wraps it in a `Suspense` boundary without a `key`, React keeps the old page until the new one is ready, and an execution that needs more than 5 seconds is destroyed first. With React Router and a page that needed 6 seconds, the new page did not appear in the 60 seconds that the test observed. The two shapes of section 2 avoid that. The demo's pages have the first shape.

### The execution starts in a loader

A loader is a function that the router calls. A loader is no component, so it cannot call a hook, and the router does not call it when it discards its result. Something other than the loader has to own the cleanup. These are the options.

- Option (a) is `useImperativeReference`. It does not cover a loader. The hook belongs to a component instance, and that instance owns each execution that its `load` starts. A layout component above the routes can call the hook and hand `load` to its links, so that a click executes before it navigates. A navigation that such a click does not start runs no `load`: the first URL of a page load, the browser's back and forward buttons, and a `navigate` call elsewhere. An effect that calls `load` when the parameter changes covers those cases, and that effect is option (A) of section 3.
- Option (b) has the loader call the generated function and return the pair as loader data. The route's component reads the pair with `useLoaderData` and returns the cleanup from an effect. Under Strict Mode the effect's cleanup runs on mount, and the page stayed on screen with its execution destroyed (tested). Nothing calls the cleanup of a pair that the router discards, unless the loader also listens to `request.signal`.
- Option (c) has the loader call a function that returns a reference object with a `dispose` method, and adds a second hook that takes the reference. Relay has this shape in `loadQuery` and `usePreloadedQuery`. Its documentation leaves the disposal to the caller: without it, "Query references returned from `loadQuery` will leak data into the Relay store" ([Relay docs](https://relay.dev/docs/api-reference/load-query/)). A router that discards loader data calls no `dispose`, so the reference needs the timer of section 2 as well. The option adds a type and a hook.
- Option (d) has the loader call `loadEntrypoint`, which executes into the environment's cache of section 2 and takes a temporary retain. The route's component calls `useLazyReference` and does not change.

This doc holds (d). It adds one function and no type, and the route's component is the same with and without a loader. Upstream has no counterpart. The function exists because a data router starts the work of a navigation in a loader, and a loader cannot call a hook.

```ts
// from libs/isograph-react/src/core/loadEntrypoint.ts
export function loadEntrypoint<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  environment: IsographEnvironment,
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  ...parameters: NoInfer<TParameters>
): CleanupFn;
```

Under (d) these own the cleanup.

1. From the call of `loadEntrypoint`, the environment's `ParentCache` of that list holds the execution through a temporary retain. `loadEntrypoint` returns the function that releases that retain.
2. A component that renders `useLazyReference` with an equal list while that retain is alive gets the same execution and takes a retain of its own, which becomes permanent at its commit (section 2). The commit converts only the component's own temporary retain. The loader's temporary retain stays, so the execution stays in the `ParentCache` until the loader's retain ends (`libs/isograph-disposable-types/src/CacheItem.ts:330-348`). The loader's retain ends after 5000 ms, and the execution stays while the component holds it (tested for 60 seconds).
3. The cache calls the cleanup when the last retain ends. When the component unmounts or commits another list while the loader's retain is alive, the hook releases its permanent retain and the cleanup does not run. It runs when the loader's retain ends, at the call of the release function or 5000 ms after the call of `loadEntrypoint`. Question 3 for the owner states the consequence. A call of the release function while no component holds the execution destroys it in that call (tested). Without that call the timer destroys it 5000 ms after the call of `loadEntrypoint` (tested).

These are the cases of a navigation.

- The navigation completes. The loader has returned, the router renders the route's component, and rule 2 applies. One execution exists (tested with and without Strict Mode).
- A second navigation supersedes the first before it completes. The router aborts the `request.signal` of the first loader, the listener calls the release function, and the execution is destroyed in that call (tested). In a loader without the listener, the execution and each request that it started stay alive until the 5000 ms end (tested).
- More than 5 seconds pass between the call of `loadEntrypoint` and the render of the route's component, because a loader of the navigation awaits something or a `lazy` module arrives late. The timer destroys the execution, and the hook executes again when the component renders (tested). The page is correct, and the first execution was wasted. A loader therefore returns without awaiting what the entrypoint fetches. The components of the page wait for it with `Suspense`.
- The router revalidates. The loader runs again with the list of the page on screen. Within 5000 ms of the first call of `loadEntrypoint`, the first loader's retain keeps the execution in the cache (rule 2), so the second call takes another temporary retain on it and executes nothing. After those 5000 ms the cache of that list is empty, because the commit of the component and the end of the loader's retain took the execution out of the cache (section 4), so `loadEntrypoint` executes a second time. The component's list did not change, so the component keeps the first execution, and the second is destroyed after 5000 ms (tested). The second execution starts every request of the entrypoint once more. A `shouldRevalidate` that returns `false` while the parameters are unchanged, as in section "From a route", keeps the router from calling the loader (tested). The alternative of open question 12 removes this case.
- The two lists differ, for example because the loader passes the parameter as a string and the component passes a number. The component executes its own, and the loader's execution is destroyed after 5000 ms (tested). Nothing fails, and the application has started each request twice. One function that turns `params` into the parameters, called by the loader and by the component, avoids it.
- The first URL. `createMemoryRouter` called the loader of the initial URL when the router was created, before any render (tested). That execution waits for the first render of the application, which has to follow within 5 seconds.

A second call of the release function throws "A temporary retain should only be cleared once." (`libs/isograph-disposable-types/src/CacheItem.ts:202-207`) (tested). The option `{ once: true }` on the listener gives one call. A call after the timer does nothing (tested).

What a loader gains over the hook is the time between the start of the navigation and the render of the route's component. The router spends that time awaiting other loaders and `lazy` modules. In a router whose routes have neither, the router awaits nothing between the two moments. The demo has no router library. `App.tsx` routes on the fragment of the URL, has no `lazy` module and nothing that a loader would await, and its `hashchange` listener sets the state that `App` renders (`demos/presidents/src/application/App.tsx:131-135`). If its routes keep that property, a loader in the demo starts its requests earlier only by the time that React takes to schedule the render. This doc did not measure that time. Whether the demo gets loaders is open question 17 and question 4 for the owner.

## The packages

### `libs/isograph-react-disposable-state`

The package is a port of five files of upstream's `libs/isograph-react-disposable-state/src` at `262ee53df`, with their four test files. Each file is copied verbatim except for the deltas below.

- `useCachedResponsivePrecommitValue.ts` and `useCachedResponsivePrecommitValue.test.tsx`
- `useEffectsRerunWithoutRender.ts` and `useEffectsRerunWithoutRender.test.tsx`
- `useHasCommittedRef.ts`
- `useLazyDisposableState.ts` and `useLazyDisposableState.test.tsx`
- `useUpdatableDisposableState.ts` and `useUpdatableDisposableState.test.tsx`

Delta 1 is the import of `ParentCache`, `CacheItem` and `CacheItemState`. Upstream imports them from `./ParentCache` and `./CacheItem`. The port imports them from `@isograph/disposable-types`, where i2 keeps them. It applies to `useCachedResponsivePrecommitValue.ts`, `useLazyDisposableState.ts` and the two test files of those hooks.

Delta 2 is in `useLazyDisposableState.ts`. Upstream's version is this.

```ts
// external isograph/libs/isograph-react-disposable-state/src/useLazyDisposableState.ts
export function useLazyDisposableState<T>(
  parentCache: ParentCache<Exclude<T, UnassignedState>>,
): {
  state: T;
} {
  ...
  const returnedItem = preCommitItem?.state ?? itemCleanupPairRef.current?.[0];

  if (returnedItem != null) {
    return { state: returnedItem };
  }
```

The port is this. It also removes the import of `UnassignedState`, which has no other use in the file.

```ts
// from libs/isograph-react-disposable-state/src/useLazyDisposableState.ts
export function useLazyDisposableState<T>(parentCache: ParentCache<T>): {
  state: T;
} {
  ...
  if (preCommitItem != null) {
    return preCommitItem;
  }
  const itemCleanupPair = itemCleanupPairRef.current;
  if (itemCleanupPair != null) {
    return { state: itemCleanupPair[0] };
  }
```

Delta 2 has two reasons. Upstream's body throws "returnedItem was unexpectedly null" when the item is `null`, and an entrypoint's value can be `null`. Upstream's file throws for a `null` item, and the port returns it (tested). Upstream's parameter type excludes `UnassignedState`, and a caller that is generic over `TValue` cannot pass `ParentCache<TValue>` to it without a cast. Whether upstream takes the same change is open question 11.

```ts
// from libs/isograph-react-disposable-state/src/index.ts
export * from './useCachedResponsivePrecommitValue';
export * from './useEffectsRerunWithoutRender';
export * from './useHasCommittedRef';
export * from './useLazyDisposableState';
export * from './useUpdatableDisposableState';
```

Upstream's `index.ts` also re-exports `@isograph/disposable-types`, `./CacheItem` and `./ParentCache` (`../isograph/libs/isograph-react-disposable-state/src/index.ts:1-4`). The port does not, because i2 keeps those in `@isograph/disposable-types`.

The port leaves out `useDisposableState.ts`, `useUpdatableDisposableClearableState.ts` and `useDisposableArray.ts`, because nothing in this design reads them. It leaves out the package `@isograph/reference-counted-pointer`, whose only readers upstream are the two pagination hooks and the test of `useDisposableArray` (`../isograph/libs/isograph-react/src/loadable-hooks/useSkipLimitPagination.ts:6-7`, `../isograph/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts:6-7`).

The manifest follows `libs/isograph-runtime/package.json`. These are the fields that differ.

```jsonc
// from libs/isograph-react-disposable-state/package.json
  "name": "@isograph/react-disposable-state",
  "description": "Primitives for managing disposable state in React",
  "dependencies": {
    "@isograph/disposable-types": "workspace:*"
  },
  "peerDependencies": {
    "react": "^18.0.0 || ^19.0.0"
  },
  "devDependencies": {
    "@testing-library/react": "16.3.2",
    "@types/react": "18.3.12",
    "@types/react-test-renderer": "^18.3.0",
    "happy-dom": "20.4.0",
    "react": "18.3.1",
    "react-dom": "18.3.1",
    "react-test-renderer": "^18.2.0",
    "typescript": "5.6.3",
    "vitest": "^2.1.2"
  },
```

`tsconfig.json`, `tsdown.config.ts` and `vitest.config.ts` are upstream's files of the same package. The vitest config sets `globals: true` and `environment: 'happy-dom'`.

### `libs/isograph-react`

```ts
// from libs/isograph-react/src/core/IsographEnvironment.ts
import type { ParentCache } from '@isograph/disposable-types';

/**
 * A node of a map from a list of values to a `ParentCache`. The node of the
 * list `[a, b]` is `root.child(a).child(b)`. Two values lead to the same
 * child when a `Map` treats them as the same key. A child whose value is an
 * object or a function is held weakly.
 */
export class EntrypointCacheNode {
  readonly #childrenByObject = new WeakMap<object, EntrypointCacheNode>();
  readonly #childrenByPrimitive = new Map<unknown, EntrypointCacheNode>();
  #parentCache: ParentCache<unknown> | null = null;

  child(value: unknown): EntrypointCacheNode {
    switch (typeof value) {
      case 'object':
        return value == null
          ? getOrCreateChild(this.#childrenByPrimitive, value)
          : getOrCreateChild(this.#childrenByObject, value);
      case 'function':
        return getOrCreateChild(this.#childrenByObject, value);
      default:
        return getOrCreateChild(this.#childrenByPrimitive, value);
    }
  }

  getOrCreateParentCache(
    create: () => ParentCache<unknown>,
  ): ParentCache<unknown> {
    return (this.#parentCache ??= create());
  }
}

function getOrCreateChild<TKey>(
  mutableChildren: {
    get(key: TKey): EntrypointCacheNode | undefined;
    set(key: TKey, node: EntrypointCacheNode): unknown;
  },
  key: TKey,
): EntrypointCacheNode {
  const existing = mutableChildren.get(key);
  if (existing !== undefined) {
    return existing;
  }
  const created = new EntrypointCacheNode();
  mutableChildren.set(key, created);
  return created;
}

export type IsographEnvironment = {
  readonly entrypointCache: EntrypointCacheNode;
};

export function createIsographEnvironment(): IsographEnvironment {
  return { entrypointCache: new EntrypointCacheNode() };
}
```

`createIsographEnvironment` is called by the application once. `EntrypointCacheNode.child` and `getOrCreateParentCache` are called by `getOrCreateCacheForEntrypoint`. A `WeakMap` accepts only objects and functions as keys, so the node keeps primitives and `null` in a `Map`. The hand-written tree exists because std has no map whose key is a list compared by position. Upstream needs none, because its key is a string.

```ts
// from libs/isograph-react/src/core/getOrCreateCacheForEntrypoint.ts
import { type ItemCleanupPair, ParentCache } from '@isograph/disposable-types';
import type {
  EntrypointCacheNode,
  IsographEnvironment,
} from './IsographEnvironment';

export function getOrCreateCacheForEntrypoint<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  environment: IsographEnvironment,
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  parameters: TParameters,
): ParentCache<TValue> {
  const node = parameters.reduce<EntrypointCacheNode>(
    (parent, parameter) => parent.child(parameter),
    environment.entrypointCache.child(entrypoint),
  );
  return node.getOrCreateParentCache(
    () => new ParentCache(() => entrypoint(...parameters)),
  ) as ParentCache<TValue>;
}
```

`getOrCreateCacheForEntrypoint` is the counterpart of upstream's `getOrCreateCacheForArtifact` (`../isograph/libs/isograph-react/src/core/getOrCreateCacheForArtifact.ts:26-86`). `useLazyReference` calls it on every render. It returns the same `ParentCache` object for equal lists, which the two disposable-state hooks require, because the `ParentCache` is their effect dependency (`../isograph/libs/isograph-react-disposable-state/src/useCachedResponsivePrecommitValue.ts:104`). The cast exists because one map holds caches of every value type. The node of a list only ever holds the cache that was created for that entrypoint and those parameters. Upstream has the same erasure in `CacheMap<FragmentReference<any, any>>` (`../isograph/libs/isograph-react/src/core/IsographEnvironment.ts:83`).

```ts
// from libs/isograph-react/src/core/loadEntrypoint.ts
import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import { getOrCreateCacheForEntrypoint } from './getOrCreateCacheForEntrypoint';
import type { IsographEnvironment } from './IsographEnvironment';

export function loadEntrypoint<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  environment: IsographEnvironment,
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  ...parameters: NoInfer<TParameters>
): CleanupFn {
  const [, , release] = getOrCreateCacheForEntrypoint(
    environment,
    entrypoint,
    parameters,
  ).getOrPopulateAndTemporaryRetain();
  return release;
}
```

`loadEntrypoint` is called by the application outside a component. `getOrPopulateAndTemporaryRetain` returns the item, the value and the function that releases the temporary retain (`libs/isograph-disposable-types/src/ParentCache.ts:51-55`). `loadEntrypoint` returns the third. It is the call that `useCachedResponsivePrecommitValue` makes for `useLazyReference` during render (`../isograph/libs/isograph-react-disposable-state/src/useCachedResponsivePrecommitValue.ts:112-113`), so a hook and a loader with equal lists reach one item.

```ts
// from libs/isograph-react/src/react/useLazyReference.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useLazyDisposableState } from '@isograph/react-disposable-state';
import { getOrCreateCacheForEntrypoint } from '../core/getOrCreateCacheForEntrypoint';
import { useIsographEnvironment } from './IsographEnvironmentProvider';

export function useLazyReference<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
  ...parameters: NoInfer<TParameters>
): TValue {
  const environment = useIsographEnvironment();
  const cache = getOrCreateCacheForEntrypoint(
    environment,
    entrypoint,
    parameters,
  );
  return useLazyDisposableState(cache).state;
}
```

```ts
// from libs/isograph-react/src/react/useImperativeReference.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';

export type ImperativeReferenceState<TValue> =
  | { readonly kind: 'Unassigned' }
  | Assigned<TValue>;

type Assigned<TValue> = {
  readonly kind: 'Assigned';
  readonly value: TValue;
};

export type UseImperativeReferenceResult<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
> = {
  readonly state: ImperativeReferenceState<TValue>;
  readonly load: (...parameters: TParameters) => void;
};

const unassigned = { kind: 'Unassigned' } as const;

export function useImperativeReference<
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>,
): UseImperativeReferenceResult<TParameters, TValue> {
  const { state, setState } = useUpdatableDisposableState<Assigned<TValue>>();
  return {
    state: state === UNASSIGNED_STATE ? unassigned : state,
    load: (...parameters) => {
      const [value, cleanup] = entrypoint(...parameters);
      setState([{ kind: 'Assigned', value }, cleanup]);
    },
  };
}
```

`libs/isograph-react/src/react/IsographEnvironmentProvider.tsx` is upstream's `libs/isograph-react/src/react/IsographEnvironmentProvider.tsx`, copied verbatim. Its import `'../core/IsographEnvironment'` resolves to the file above. It defines `IsographEnvironmentContext`, `IsographEnvironmentProviderProps`, `IsographEnvironmentProvider` and `useIsographEnvironment` (`../isograph/libs/isograph-react/src/react/IsographEnvironmentProvider.tsx:6-34`).

The manifest follows `libs/isograph-runtime/package.json`. These are the fields that differ.

```jsonc
// from libs/isograph-react/package.json
  "name": "@isograph/react",
  "description": "Use Isograph with React",
  "dependencies": {
    "@isograph/disposable-types": "workspace:*",
    "@isograph/react-disposable-state": "workspace:*"
  },
  "peerDependencies": {
    "react": "^18.0.0 || ^19.0.0"
  },
  "devDependencies": {
    "@testing-library/react": "16.3.2",
    "@types/react": "18.3.12",
    "happy-dom": "20.4.0",
    "react": "18.3.1",
    "react-dom": "18.3.1",
    "typescript": "5.6.3",
    "vitest": "^2.1.2"
  },
```

`tsconfig.json` extends `../../tsconfig.build.json` and includes `./**/*.ts` and `./**/*.tsx`. `tsdown.config.ts` is `libs/isograph-runtime/tsdown.config.ts`. `vitest.config.ts` is the one of `libs/isograph-react-disposable-state`.

The package has three test files. Each test asserts one behavior of sections 2 to 6 and 12. No test uses a router.

- `src/react/useLazyReference.test.tsx`: one execution on mount with the value in the first render and one cleanup on unmount; a changed argument executes before the old cleanup and remounts the page; an object-literal argument executes on every render; a value that is `null` is returned; a render that never commits is cleaned up after 5000 ms; two components with equal lists in one pass share one execution; an entrypoint that throws reaches the error boundary. Each runs with and without `StrictMode`.
- `src/react/useImperativeReference.test.tsx`: `state` is `Unassigned` before `load`; two loads give execute 1, execute 2, cleanup 1; an unmount gives cleanup 2; `load` during render throws. Each runs with and without `StrictMode`.
- `src/core/loadEntrypoint.test.tsx`: a component that renders an equal list takes the execution over, and an unmount after the call of the release function calls the cleanup once; the release function after the takeover does not destroy the execution; a component that renders another list executes its own, and the loaded execution is destroyed after 5000 ms. These three run with and without `StrictMode`. The release function destroys an execution that no component took, in that call; without the release function the execution is destroyed after 5000 ms; the release function after the 5000 ms does nothing; two loads of an equal list are one execution.

## Upstream's exported surface, item by item

The list covers every export of `../isograph/libs/isograph-react/src/index.ts:1-181`. Each item has one of four classes.

- (a) carries over unchanged.
- (b) carries over with a changed signature.
- (c) has no counterpart. The entry names the concept that i2 does not have.
- (d) belongs to a layer that is written on the framework, for example a GraphQL plugin whose fields fetch. The framework does not contain it.

### The React API (`index.ts:135-181`)

- `useLazyReference` (`:156`): (b). It takes the parameters in place of a variables object and returns the value in place of `{ fragmentReference }`. It has no `fetchOptions`.
- `useImperativeReference`, `UseImperativeReferenceResult` (`:140-143`): (b). Section 5.
- `IsographEnvironmentProvider`, `IsographEnvironmentProviderProps` (`:135-139`): (a). The file is copied.
- `useIsographEnvironment` (`:137`): (a) inside the package. It is not exported.
- `createIsographEnvironment` (`:159`): (b). It takes no arguments.
- `useResult` (`:151`): (c). It reads a fragment from the store and subscribes. The concepts are fragment and store.
- `FragmentReader` (`:148`), `FragmentRenderer`, `IsExactlyIntrinsicAttributes` (`:144-147`): (c). They take a fragment reference. The application renders the value itself.
- `useReadAndSubscribe`, `useSubscribeToMultiple` (`:152-155`), `useRerenderOnChange` (`:157`): (c). They subscribe to records of the store.
- `LoadableFieldReader`, `LoadableFieldRenderer` (`:149-150`), `useClientSideDefer` (`:161`), `useImperativeLoadableField`, `UseImperativeLoadableFieldReturn` (`:178-181`): (c). The concept is the [`loadable` keyword](language/loadable.md).
- `useImperativeExposedMutationField`, `UseImperativeExposedMutationFieldReturn` (`:162-165`): (c). The concepts are the `loadable` keyword and the refetch query.
- `useSkipLimitPagination`, `UseSkipLimitPaginationArgs`, `UseSkipLimitReturnValue` (`:166-170`), `useConnectionSpecPagination`, `Connection`, `PageInfo`, `UseConnectionSpecPaginationArgs`, `UsePaginationReturnValue` (`:171-177`): (c). The concept is pagination over a connection, built on the `loadable` keyword.
- `RenderAfterCommit__DO_NOT_USE` (`:158`): (c). It is a debugging aid for a Next.js server that hangs on an indefinite suspense. It involves no i2 concept, and nothing in i2 reads it.

`loadEntrypoint` is the one export of i2's `@isograph/react` that has no upstream item (section 12).

### The core (`index.ts:1-133`)

- `PromiseWrapper`, `readPromise`, `getPromiseState`, `wrapResolvedValue`, `wrapPromise`, `PromiseState`, `Result` (`:8-17`): (a). `@isograph/runtime` exports them (`libs/isograph-runtime/src/index.ts:9-19`). `@isograph/react` does not re-export them. `AnyError` (`:16`) is not exported by i2's runtime, and this doc does not add it.
- `IsographEnvironment` (`:33`): (b). It holds the map of executions and nothing else.
- `CacheMap` (`:40`): (b). Its counterpart is `EntrypointCacheNode`, which is not exported.
- `IsographEntrypoint` (`:77`): (b). The entrypoint is the generated function `(record, ...arguments) => ItemCleanupPair<TValue>`. It has no named type.
- `assertIsEntrypoint` (`:81`): (c). It checks the `kind` property of an entrypoint object. The `iso.ts` overloads type the function.
- `ExtractProps`, `ExtractReadFromStore`, `ExtractClientFieldValue`, `ExtractResolverResult`, `FragmentReferenceOfEntrypoint` (`:84-88`), `ExtractParameters`, `ExtractData`, `ExtractStartUpdate`, `UnknownTReadFromStore` (`:111-115`): (c). They take apart `IsographEntrypoint` and `FragmentReference`. `Parameters` and `ReturnType` of TypeScript apply to the generated function.
- `FragmentReference`, `stableIdForFragmentReference`, `StableIdForFragmentReference` (`:109-117`), `StableId` (`:63`): (c). The concept is the fragment.
- `Variables`, `VariableValue` (`:110`, `:116`): (c). The concept is the query variables object.
- `Argument`, `ArgumentName`, `ArgumentValue`, `Arguments` (`:103-106`): (c). They encode named arguments in a reader AST. i2's plan types are in `@isograph/runtime` and are no React API.
- `ExtractSecondParam`, `CombineWithIntrinsicAttributes` (`:101-102`): (c). They type the props of a component that the framework wraps. i2 does not wrap components.
- `retainQuery`, `unretainQuery`, `RetainedQuery`, `garbageCollectEnvironment`, `DidUnretainSomeQuery` (`:1-7`): (c). The concept is garbage collection of a store.
- `normalizeData`, `EncounteredIds` (`:19`, `:23`): (c). The concept is the normalized record.
- `callSubscriptions`, `subscribe` (`:25`), `writeData` (`:26`): (c). The concept is the store.
- `ROOT_ID`, `DataId`, `DataTypeValueLinked`, `DataTypeValueScalar`, `IsographStore`, `MissingFieldHandler`, `StoreLink`, `Link`, `StoreRecord`, `createIsographStore`, `TypeName` (`:29-45`): (c). The concepts are the store and the normalized record.
- `FieldCache`, `ComponentOrFieldName`, `StringifiedArgs` (`:42`, `:49-50`): (c). They cache what a fragment read. The concept is the fragment.
- `Subscriptions`, `Subscription`, `FragmentSubscription`, `AnyChangesToRecordSubscription`, `AnyRecordSubscription` (`:43-48`): (c). The concept is the store.
- `EagerReaderArtifact`, `ComponentReaderArtifact`, `ReaderAst`, `ReaderAstNode`, `ReaderLinkedField`, `ReaderNonLoadableResolverField`, `ReaderScalarField`, `TopLevelReaderArtifact`, `ResolverFirstParameter`, `ReaderLinkField` (`:53-67`): (c). They describe how a fragment is read from the store. i2's counterpart of a reader is the execution plan, which `@isograph/runtime` owns.
- `RefetchReaderArtifact` (`:55`), `RefetchQueryNormalizationArtifact`, `RefetchQueryNormalizationArtifactWrapper` (`:82-83`), `ReaderWithRefetchQueries` (`:91`): (c). The concept is the refetch query.
- `LoadableField`, `ReaderImperativelyLoadedField`, `ReaderLoadableField` (`:62`, `:65-66`), `IsographEntrypointLoader` (`:92`), `NormalizationAstLoader` (`:74`): (c). The concept is the [`loadable` keyword](language/loadable.md).
- `StartUpdate` (`:68`): (c). The concept is an update of the store, which includes the optimistic update.
- `NormalizationAst`, `NormalizationAstNode`, `NormalizationAstNodes`, `NormalizationLinkedField`, `NormalizationScalarField`, `NormalizationInlineFragment` (`:71-76`, `:90`): (c). The concept is the normalized record.
- `readButDoNotEvaluate`, `WithEncounteredRecords`, `ReadDataResult` (`:95-98`): (c). The concept is the store.
- `check`, `CheckResult`, `FetchOptions`, `RequiredFetchOptions`, `ShouldFetch`, `RequiredShouldFetch` (`:126-133`): (c). `check` asks whether the store already has the data of a query. The concepts are the store and the network request.
- `NetworkRequestReaderOptions` (`:97`): (c). It tells a read of a fragment how to treat the network request. In i2 a component decides by calling `readPromise` or `getPromiseState`.
- `makeNetworkRequest` (`:27`), `IsographNetworkFunction` (`:34`), `NetworkResponseObject`, `NetworkResponseValue`, `NetworkResponseScalarValue` (`:20-22`), `IsographOperation`, `IsographPersistedOperation`, `IsographPersistedOperationExtraInfo`, `NetworkRequestInfo` (`:78-80`, `:89`): (d). A request, its query text and its response belong to the layer whose fields fetch. Such a field sends the request inside its own function.
- `LogMessage`, `LogFunction`, `WrappedLogFunction`, `logMessage`, `registerLogger` (`:119-125`): (c). Every message reports an event of the store or of a network request. This doc adds no log API.

## The demo

The before snippets are the demo at `0c8ccf3f1`.

This is `demos/presidents/src/main.tsx` before the change.

```tsx
// from demos/presidents/src/main.tsx
import { createRoot } from 'react-dom/client';
import { App } from './application/App';
import './styles.css';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}
// No React.StrictMode: in development it runs every effect's cleanup once
// after mounting, which would destroy the entrypoint of the route on show.
createRoot(container).render(<App />);
```

This is the file after the change.

```tsx
// from demos/presidents/src/main.tsx
import {
  createIsographEnvironment,
  IsographEnvironmentProvider,
} from '@isograph/react';
import { createRoot } from 'react-dom/client';
import { App } from './application/App';
import './styles.css';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}
// One environment for the page. It is created outside React, so a render
// that React discards cannot lose it.
const environment = createIsographEnvironment();
// No React.StrictMode: in development it calls every component function
// twice, and the second call of a first render retains what the entrypoint
// constructed for 5 seconds. A route that is left within those 5 seconds
// would be destroyed when they end, and this demo's log shows a route being
// destroyed when the next one is shown.
createRoot(container).render(
  <IsographEnvironmentProvider environment={environment}>
    <App />
  </IsographEnvironmentProvider>,
);
```

Strict Mode stays off, for a different reason than today. The hook executes once under Strict Mode. The delayed cleanup of section 2 would put a route's `destroying` entries up to 5 seconds after the click that left the route, and it would let the cleanup of the old route's `TabTitle` run after the new route's `TabTitle` was constructed (section 4). This is open question 8.

This is `demos/presidents/src/application/App.tsx` before the change. The snippet leaves out `Route`, `tabs`, `describe`, `initialNumber`, `initialRoute`, `pathOf`, `kindOfSegment`, `routeOf`, `tabRoute`, `navigate` and the JSX of the header, which do not change.

```tsx
// from demos/presidents/src/application/App.tsx
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import { Log } from './Log';

const loadGalleryPage = iso(`entrypoint Root.GalleryPage`);
const loadLineagePage = iso(`entrypoint Root.LineagePage`);
const loadMountRushmorePage = iso(`entrypoint Root.MountRushmorePage`);
...
type LoadedRoute =
  | {
      readonly kind: 'Gallery';
      readonly number: number;
      readonly entrypoint: ReturnType<typeof loadGalleryPage>;
    }
  | {
      readonly kind: 'Lineage';
      readonly number: number;
      readonly entrypoint: ReturnType<typeof loadLineagePage>;
    }
  | {
      readonly kind: 'MountRushmore';
      readonly entrypoint: ReturnType<typeof loadMountRushmorePage>;
    };

function load(route: Route): LoadedRoute {
  switch (route.kind) {
    case 'Gallery':
      return { ...route, entrypoint: loadGalleryPage(null, route.number) };
    case 'Lineage':
      return { ...route, entrypoint: loadLineagePage(null, route.number) };
    case 'MountRushmore':
      return { ...route, entrypoint: loadMountRushmorePage(null) };
  }
}
...
function loadAddress(): LoadedRoute {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  return load(route);
}

const initiallyLoaded = loadAddress();

export function App() {
  const [loaded, setLoaded] = useState(initiallyLoaded);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's entrypoint constructed and cancels each request still
  // in flight.
  useEffect(() => loaded.entrypoint[1], [loaded]);

  useEffect(() => {
    const onHashChange = (): void => setLoaded(loadAddress());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  const navigate = (next: Route): void => {
    window.location.hash = pathOf(next);
  };

  const [Page] = loaded.entrypoint;
  ...
          <nav className="tabs">
            {tabs.map(({ kind, label }) => (
              <button
                key={kind}
                type="button"
                className="tab"
                disabled={kind === loaded.kind}
                onClick={() => navigate(tabRoute(kind, loaded))}
              >
                {label}
              </button>
            ))}
          </nav>
          <div className="view">
            {/* A page never suspends: what it reads suspends inside
                boundaries of the page's own. */}
            <Suspense fallback={null}>
              <Page
                onSelect={(number) => navigate({ kind: 'Gallery', number })}
              />
            </Suspense>
```

This is the file after the change, with the same parts left out.

```tsx
// from demos/presidents/src/application/App.tsx
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useLazyReference } from '@isograph/react';
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import type { Component, SelectProps } from './component';
import { Log } from './Log';

const loadGalleryPage = iso(`entrypoint Root.GalleryPage`);
const loadLineagePage = iso(`entrypoint Root.LineagePage`);
const loadMountRushmorePage = iso(`entrypoint Root.MountRushmorePage`);
...
function load(route: Route): ItemCleanupPair<Component<SelectProps>> {
  switch (route.kind) {
    case 'Gallery':
      return loadGalleryPage(null, route.number);
    case 'Lineage':
      return loadLineagePage(null, route.number);
    case 'MountRushmore':
      return loadMountRushmorePage(null);
  }
}
...
function routeAtAddress(): Route {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  return route;
}

const initialAddress = routeAtAddress();

export function App() {
  const [route, setRoute] = useState(initialAddress);

  // Constructs the entrypoint of the route during the render in which the
  // route changes. After that render commits, the hook calls the cleanup of
  // the route before, which destroys every field that its entrypoint
  // constructed and cancels each request still in flight.
  const Page = useLazyReference(load, route);

  useEffect(() => {
    const onHashChange = (): void => setRoute(routeAtAddress());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  const navigate = (next: Route): void => {
    window.location.hash = pathOf(next);
  };

  ...
          <nav className="tabs">
            {tabs.map(({ kind, label }) => (
              <button
                key={kind}
                type="button"
                className="tab"
                disabled={kind === route.kind}
                onClick={() => navigate(tabRoute(kind, route))}
              >
                {label}
              </button>
            ))}
          </nav>
          <div className="view">
            {/* A page never suspends: what it reads suspends inside
                boundaries of the page's own. */}
            <Suspense fallback={null}>
              <Page
                onSelect={(number) => navigate({ kind: 'Gallery', number })}
              />
            </Suspense>
```

`App` holds the route in state and passes `load` and the route to the hook. `load` is declared once at module scope, so it is the same function on every render (section 4). The hook's type parameters are `[route: Route]` and `Component<SelectProps>`. The record of each generated entrypoint is written inside `load`, where it is written today. `load` returns the pair, typed `ItemCleanupPair<Component<SelectProps>>`, so `LoadedRoute` has no reader and is deleted. `loadAddress` no longer loads and becomes `routeAtAddress`, and `initiallyLoaded` becomes `initialAddress` (question 2 for the owner).

The route is a position of the list, so the hook compares it by identity (section 4). `useState` returns the same `Route` object on every render until the `hashchange` listener sets another one. `routeOf` returns a new object for each address that names a route, so each change of the address executes the entrypoint of the route at the new address, as today. An address that names no route resolves to the module constant `initialRoute` (`demos/presidents/src/application/App.tsx:84-99`), so a change from one such address to another passes an equal list and executes nothing. Today it executes the entrypoint again.

This is the end of `log` in `demos/presidents/src/log.ts` before the change.

```ts
// from demos/presidents/src/log.ts
  entries = [...entries, { ms, kind, subject }];
  callListeners();
}
```

This is it after the change.

```ts
// from demos/presidents/src/log.ts
  entries = [...entries, { ms, kind, subject }];
  // An entry can be written during a React render, and React does not allow
  // a listener to update one component during the render of another. The
  // listeners are called when the current call stack has returned.
  queueMicrotask(callListeners);
}
```

`clearLog` keeps its synchronous call of `callListeners`, because it runs in a click handler.

Under the hook, the fields of the entrypoint call `log` during the render of `App`, and the synchronous call of the listener that `Log` subscribed with `useSyncExternalStore` updates `Log` during that render. React then logs "Cannot update a component (`%s`) while rendering a different component (`%s`)" (section 3). Today no field runs during a render, because the entrypoint executes in the `hashchange` listener or at module evaluation.

`demos/presidents/package.json` gains the dependency `"@isograph/react": "workspace:*"` (question 5 for the owner).

This is the sentence of `docs-website/docs/presidents-demo.md:23` about the state and the effect before the change.

```md
<!-- from docs-website/docs/presidents-demo.md -->
The app's state is a `Route`, a discriminated union of the three views, together with that route's entrypoint. The route is the fragment of the page's URL: `#/gallery/3`, `#/lineage/3` or `#/mount-rushmore`, and an address that names no route opens No. 3 in the Gallery. `pathOf` and `routeOf` convert between the two. `navigate` sets the fragment, and the `hashchange` listener constructs the entrypoint of the route at the new address, so a step, the back and forward buttons and a pasted link all load a route the same way. An effect runs the cleanup of the previous route's entrypoint once the next one replaces it.
```

This is it after the change.

```md
<!-- from docs-website/docs/presidents-demo.md -->
The app's state is a `Route`, a discriminated union of the three views. The route is the fragment of the page's URL: `#/gallery/3`, `#/lineage/3` or `#/mount-rushmore`, and an address that names no route opens No. 3 in the Gallery. `pathOf` and `routeOf` convert between the two. `navigate` sets the fragment, and the `hashchange` listener sets the route at the new address, so a step, the back and forward buttons and a pasted link all change the route the same way. `useLazyReference` from `@isograph/react` constructs the route's entrypoint during the render in which the route changes, and it runs the cleanup of the previous route's entrypoint after React has committed the next one.
```

The user sees no difference in the page or in the order of the log's entries. The entries of the first address's requests and fields are written during the first render of `App`. Today they are written when `App.tsx` is evaluated, before `createRoot`. By the order of the steps in `demos/presidents/src/__isograph/Root/fields/GalleryPage/execution_plan.ts` and the reverse order of `disposeInReverse` (`libs/isograph-runtime/src/executionPlan.ts:354-358`), a step from president 3 to president 4 whose requests had ended writes these entries, today and after the change: `navigating to Gallery, No. 4`, `request start /presidents/4/successor`, `request start /presidents/4/predecessor`, `constructing Root.Stepper`, `request start /presidents/4`, `constructing Root.GalleryPage`, `destroying President.TabTitle`, `destroying Root.president`, `destroying Root.predecessor`, `destroying Root.successor`. This order was read from the code and not observed in a browser.

### `useImperativeReference` in the demo

The Gallery gains a button under the Previous and Next buttons. A click executes the entrypoint `President.Lineage` on the record of the president on show, and the line of the presidents before him takes the button's place. `President.Lineage` is the field that the Lineage page already renders (`demos/presidents/src/application/components/Lineage.tsx:11-18`). This is the new file.

```tsx
// from demos/presidents/src/application/components/LineageButton.tsx
import { useImperativeReference } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

// A button under the Previous and Next buttons. A click constructs the
// entrypoint `President.Lineage` on this president's record, and the line of
// the presidents before him appears in the button's place.
//
// The function does not read `self`, the president's record. It passes the
// record to the entrypoint, whose field is on President too. The line is an
// entrypoint of its own, so it sends its own requests, and it is destroyed
// when this component unmounts.
export const LineageButton = iso(`
  field President.LineageButton
`)(({ self }) => {
  log('constructing', 'President.LineageButton');
  return function LineageButtonComponent({ onSelect }: SelectProps) {
    const { state, load } = useImperativeReference(
      iso(`entrypoint President.Lineage`),
    );
    switch (state.kind) {
      case 'Unassigned':
        return (
          <button type="button" className="step" onClick={() => load(self)}>
            Show who came before
          </button>
        );
      case 'Assigned':
        return (
          <ol className="lineage">
            <state.value onSelect={onSelect} />
          </ol>
        );
    }
  };
});
```

`demos/presidents/src/application/pages/GalleryPage.tsx` selects the field under `president(number)` and renders it under the Stepper. `Stepper` is a field on `Root`, and `LineageButton` is a field on `President`, so the button is read from `data.president` in a `Suspense` boundary of its own (question 7 for the owner). This is the file before the change.

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx
    president(number) {
      TabTitle
      Portrait
      Nameplate
    }
  ...
        <data.Stepper onSelect={onSelect} />
      </main>
```

This is it after the change.

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx
    president(number) {
      TabTitle
      Portrait
      Nameplate
      LineageButton
    }
  ...
        <data.Stepper onSelect={onSelect} />
        <Suspense fallback={null}>
          <ReadPromiseWrapper wrapper={data.president}>
            {(president) =>
              president == null ? null : (
                <president.LineageButton onSelect={onSelect} />
              )
            }
          </ReadPromiseWrapper>
        </Suspense>
      </main>
```

The file is the application layer's first use of `self`. The record goes from the field's function to `load` and is not read. Whether the demo gets this field is open question 16.

The test `the_presidents_demo_has_no_errors_and_generates_its_artifacts` passes every source file of the demo to the compiler and asserts that it writes some of the generated files (`crates/isograph_cli/src/compile.rs:784-861`). Its list of source files gains `application/components/LineageButton.tsx`, after the entry of `Lineage.tsx`, in the form of the entries beside it. Its list of written files does not change (question 6 for the owner).

The compiler then writes `__isograph/President/fields/Lineage/entrypoint.ts` and `execution_plan.ts`, the directory `__isograph/President/fields/LineageButton` with `output_type.ts` and `param_type.ts`, the record plan file `__isograph/President/record_plans/2a799f6e51b9e1e4.ts` in place of `b208e66aff3fa33c.ts`, and new versions of `__isograph/Root/fields/GalleryPage/execution_plan.ts`, `__isograph/Root/fields/GalleryPage/param_type.ts` and `__isograph/iso.ts`. A run of the compiler on a copy of the demo with the edits of this section reported `compiled errors=0` and wrote those files. The copy typechecks with a stand-in for `@isograph/react` that declares the signatures of section "The exported surface of `@isograph/react`".

By the code of `President.Lineage` and `President.predecessor` (`demos/presidents/src/data-layer/fields.ts:103-118`), a click on "Show who came before" for president 4 starts `/presidents/4/predecessor`, then `/presidents/3/predecessor`, `/presidents/2/predecessor` and `/presidents/1/predecessor`, each when the record before it has arrived, and the list appears. A change of route afterwards writes `destroying President.predecessor` four times for the line. This was read from the code and not observed in a browser.

## Properties this changes

- `App.tsx` constructs the entrypoint of the route on show during render through `useLazyReference`. Today it constructs it in the `hashchange` listener and, for the first address, when the module is evaluated, and it holds the pair in component state.
- The functions of the fields of an entrypoint that `useLazyReference` executes run during a React render. Today they run in the `hashchange` listener or at module evaluation.
- `LoadedRoute` and the effect that calls the cleanup are deleted. `load` returns the pair, `loadAddress` becomes `routeAtAddress` and returns the route, and `initiallyLoaded` becomes `initialAddress`.
- A change from one address that names no route to another executes nothing. Today it executes the entrypoint of the Gallery of No. 3 again.
- `log` notifies its listeners in a microtask. Today it notifies them synchronously.
- `main.tsx` creates an environment at module level and renders a provider. Its comment about Strict Mode states a different reason.
- The sentence at `docs-website/docs/presidents-demo.md:23` about the state and the effect describes the hook.
- The demo depends on `@isograph/react`. The Gallery gains a button, the application layer gains the field `President.LineageButton`, which is its first use of `self`, and `President.Lineage` becomes an entrypoint as well as a selected field.
- `ParentCache` and `CacheItem` get their first reader. Their code does not change.
- `@isograph/react` exports a function that runs outside a component, `loadEntrypoint`. With change 4, `const environment` moves from the demo's `main.tsx` to a module of its own, and the code of the demo that starts a navigation calls `loadEntrypoint` (question 4 for the owner).
- The workspace gains the packages `@isograph/react` and `@isograph/react-disposable-state`. `react`, `react-dom`, `@types/react`, `@testing-library/react`, `happy-dom`, `react-test-renderer` and `@types/react-test-renderer` become dev dependencies of library packages. Today no package in `libs` depends on React. The demo and the docs website do.
- `.github/workflows/js.yml` and `.pre-commit-config.yaml` gain a test step and a typecheck step for each new package.
- An application that imports `@isograph/react` needs TypeScript 5.4 or later, because of `NoInfer`.

The page after a navigation, the render in which it first appears, and the order of the log's entries do not change. Today the demo already executes the new entrypoint before the render and runs the old cleanup after the commit.

The compiler, every generated file's format, both transforms, `@isograph/runtime` and the code of `@isograph/disposable-types` keep every property they have.

## Shared state, booleans, casts and throws

### Shared mutable state

- `IsographEnvironment.entrypointCache` is a tree of `Map` and `WeakMap` objects with a mutable `#parentCache` on each node. It shares an execution between a render and the commit of that render, between two renders with equal lists, and between a call of `loadEntrypoint` and the render that follows it. The version without it does not work, because React keeps no state of a render that does not commit, so the hook has no place inside the component to keep an execution that it created during render. The alternative is option (A) of section 3.
- `ParentCache.__cacheItem` and the retain counts in `CacheItem.__state` are existing code in `libs/isograph-disposable-types`. They count the renders and commits that use an execution.
- `CacheItem.temporaryRetain` calls `setTimeout` with 5000 ms (`libs/isograph-disposable-types/src/CacheItem.ts:245-248`). It is existing code. AGENTS.md "Wake on events" asks for an event in place of a timer. React emits no event for a render that it discards, so no event exists to wait for. A cancelled navigation of a router has an event, the abort of `request.signal`, and the release function that `loadEntrypoint` returns is what a loader calls on it. The timer runs once per temporary retain and does not repeat.
- `IsographEnvironmentContext` is a React context. It passes the environment from the provider to the hook. A parameter on every component between them is the version without it.
- `WeakMap` in `EntrypointCacheNode` holds object keys weakly, so that a record or an argument that the application dropped is collected with its node.
- The ported hooks hold refs: `itemCleanupPairRef` in `useLazyDisposableState`, `lastCommittedParentCache` in `useCachedResponsivePrecommitValue`, the ref of `useEffectsRerunWithoutRenderRef`, the ref of `useHasCommittedRef`, and `undisposedICIs` and `setStateCountRef` in `useUpdatableDisposableState`. Each is state of one component instance that a commit writes and a later render or effect reads. They are upstream's code, ported verbatim.
- `const environment` at module level of the demo's `main.tsx` is created by the application and passed to the provider. With loaders it is the export of a module of the application, which the loaders import. No library code reads a module-level variable.

### Booleans

- The new code in `libs/isograph-react` has no `bool` field, parameter or return type. The `shouldRevalidate` of the route example returns a `boolean` because React Router defines that return type.
- `useHasCommittedRef` and `useEffectsRerunWithoutRenderRef` return `MutableRefObject<boolean>` (`../isograph/libs/isograph-react-disposable-state/src/useHasCommittedRef.ts:10-16`, `../isograph/libs/isograph-react-disposable-state/src/useEffectsRerunWithoutRender.ts:15-23`). The two cases of the first are "this component has committed" and "it has not". The two cases of the second are "React ran this component's effects again without a render" and "it did not". They are ported verbatim. An enum in their place is a further delta from upstream.

### Casts

- `as ParentCache<TValue>` in `getOrCreateCacheForEntrypoint`. The invariant is that the node of a list holds the cache that was created for that entrypoint and those parameters. The type system cannot express a map whose value type depends on the key's value.

### Throws

- `useIsographEnvironment` throws when no `IsographEnvironmentProvider` is above the caller. The type system cannot express that a context has a provider. Upstream's code.
- `load` throws when it is called before the component committed. The throw is in `useUpdatableDisposableState`. The alternative is an execution without a cleanup.
- The release function that `loadEntrypoint` returns throws when it is called a second time. The throw is in `CacheItem.temporaryRetain` (`libs/isograph-disposable-types/src/CacheItem.ts:202-207`), which is existing code. The invariant is one release per retain. A function type cannot express that a function is called once.
- `useLazyDisposableState` has two throws for states that its own effects rule out ("cleanupFn unexpectedly null", "returnedItem was unexpectedly null"). `CacheItem` throws from methods that are called in a state its own transitions rule out. Both are ported or existing code.

## Open questions

Each question states the option that this doc holds and what the alternative changes. One point is decided and is no question: every call passes the record first, `null` included (section 1).

1. Render or effect (section 3). This doc holds execution during render, as upstream. Execution in an effect removes `IsographEnvironment`, the provider, the cache, the timer, `loadEntrypoint`, `useCachedResponsivePrecommitValue`, `useLazyDisposableState` and `useEffectsRerunWithoutRenderRef`. It changes the hook's return type to a union that includes a state without a value, doubles every request in development under Strict Mode, and removes the use with transitions and on a server.
2. The name `useLazyReference`. This doc holds upstream's name. The hook returns the value of an entrypoint and no reference. These candidates describe that: `useEntrypoint`, `useLazyEntrypoint`, `useEntrypointValue`. A rename changes the export, the file name, the demo and this doc, and makes the i2 name differ from upstream's name for the hook with the same role.
3. The name `useImperativeReference` and its fields `state` and `load` (section 5). This doc holds upstream's hook name and the field names `state` and `load`. The hook name has the problem of question 2, and its candidates are `useImperativeEntrypoint` and `useLoadEntrypoint`. Upstream's field names `fragmentReference` and `loadFragmentReference` put the word "fragment" into application code for a field that holds no fragment reference.
4. One step or two (section 1). This doc holds that `useLazyReference` returns the value. Returning `{ fragmentReference }` and adding `useResult` keeps the text of upstream's call sites and adds an object type and a hook without behavior.
5. Identity (section 4). This doc holds `Map` equality by position. Upstream's JSON string key makes an inline object argument the same key on every render, requires every record and argument to have a JSON form, and makes the framework inspect them.
6. Provider or module-level map (section 7). This doc holds an environment in a provider, as upstream. A module-level map removes `IsographEnvironment`, `createIsographEnvironment` and the provider from the API, removes the environment parameter of `loadEntrypoint`, and shares executions between React roots and between server requests.
7. The state of `useImperativeReference` (section 5). This doc holds a tagged union. Upstream's `TValue | null` makes a `null` value indistinguishable from "not loaded". `TValue | UnassignedState` exports the `UNASSIGNED_STATE` symbol to applications and adds a cast in the hook.
8. Strict Mode in the demo. This doc holds that it stays off, with the comment in `main.tsx` rewritten. Today it is off because the effect that calls the cleanup would destroy the route on show (`demos/presidents/src/main.tsx:9-10`). With Strict Mode on, the demo shows that the hook executes once under it. The `destroying` entries of a view that was left within 5 seconds appear when those 5 seconds end, and the late cleanup of `President.TabTitle` then removes the name of the president on show from the tab's title (section 4).
9. The 5000 ms (section 2). This doc holds the constant, as upstream. An option on `createIsographEnvironment` gives `CacheItemOptions.temporaryRetainTime` its first reader and adds a value that every application can set differently. A larger value moves the limit of question 13 and lengthens the life of every execution that no component takes.
10. `NoInfer` (section 8). This doc holds the signature with `NoInfer`. Without it the package works with TypeScript before 5.4, the error for a wrong argument names the single argument, and an object-literal argument with an extra property compiles.
11. The two changes to `useLazyDisposableState` (section "The packages"). This doc holds that i2's port makes them. A proposal of the same changes to upstream is separate work for `../pico/plan-iso/`. Without the changes `useLazyReference` needs a cast and throws for an entrypoint whose value is `null`.
12. Sharing between components (section 4). This doc holds upstream's behavior, in which two components share an execution only when the second renders before the first commits. A `ParentCache` that keeps its execution while any retain is alive makes sharing independent of timing, and makes a loader that runs again for the page on screen more than 5 seconds after the first loader find that page's execution (section 12). That changes the states of `CacheItem` (`libs/isograph-disposable-types/src/CacheItem.ts:330-348`), which this doc does not touch.
13. A render that stays suspended for more than 5 seconds before it commits (section 2). The render is a first render, or a render inside a transition, which React Router starts for every navigation. This doc holds that the application lets the component that calls `useLazyReference` commit without waiting for data, through a value that renders its own `Suspense` boundaries, as the demo's pages do, or through a boundary with a `key`. Upstream does not have this limit, because the cleanup of a fragment reference unretains the query and cancels no request (`../isograph/libs/isograph-react/src/core/makeNetworkRequest.ts:326-337`). Three alternatives exist. A cancelled request that rejects makes React retry and the hook execute again, and a request that needs more than 5 seconds then starts again every 5 seconds. A longer retain time is question 9. A retain that lasts while a render is suspended needs an event that React does not emit.
14. A throwing execution (section 6). This doc holds that `runPlan` does not change here. A `runPlan` that calls the cleanups of the steps that already ran and then rethrows is a change to `libs/isograph-runtime` with its own doc. Without it a request that starts before a throwing step is never cancelled, and React runs the execution several times.
15. Servers (section 11). This doc holds a client hook and decides nothing for server rendering or Server Components. A design for servers has to decide the retain time there and how a value reaches the browser.
16. The demo's use of `useImperativeReference` (section "The demo"). This doc holds the field `President.LineageButton`, which executes `President.Lineage` on `self`. It adds a button to the Gallery and the application layer's first use of `self`. Without a use in the demo the hook has no reader in the repository, and change 3 does not ship until the demo has a use that the owner wants.
17. `loadEntrypoint` and loaders in the demo (section 12). This doc holds that `@isograph/react` exports `loadEntrypoint`, which returns the release function, and that the demo's routes get loaders that call it once the demo has a router. The demo routes on the fragment of the URL without a router library, and question 4 for the owner asks what change 4 does in it. Upstream has no counterpart. Without the function the package has two hooks and no code that runs outside a component, the demo's routes call the hook only, and an execution starts when the route's component renders. In the demo as it is, that is later than a loader only by the time that the router and React take to schedule the render. A `loadEntrypoint` that returns nothing leaves the execution of a superseded navigation alive for 5 seconds. The name follows the `load` of `useImperativeReference`.

## Changes in order

Each change ships on its own. A change does not start before the open questions it depends on are settled.

### 1. Prefactor: `libs/isograph-react-disposable-state`

This change adds the package of section "The packages": the five hooks, their four test files, `index.ts`, `package.json`, `tsconfig.json`, `tsdown.config.ts` and `vitest.config.ts`. It adds a test step and a typecheck step for the package to `.github/workflows/js.yml` and `.pre-commit-config.yaml`, following the entries for `@isograph/disposable-types` (`.github/workflows/js.yml:48-50`).

The demo does not change. The package's first reader is change 2.

These commands verify it.

- `pnpm install`
- `pnpm compile-libs`
- `pnpm --filter @isograph/react-disposable-state test`
- `pnpm --filter @isograph/react-disposable-state tsc`
- `pnpm run lint --deny-warnings`
- `pnpm run format-prettier` followed by `./scripts/check-git-status.sh`

### 2. `libs/isograph-react` with `useLazyReference`, and the demo's `App.tsx`

This change adds `libs/isograph-react` with `core/IsographEnvironment.ts`, `core/getOrCreateCacheForEntrypoint.ts`, `react/IsographEnvironmentProvider.tsx`, `react/useLazyReference.ts`, `react/useLazyReference.test.tsx` and an `index.ts` without the exports of `useImperativeReference` and of `loadEntrypoint`. It adds the CI and pre-commit steps for the package.

The demo changes as section "The demo" shows for `main.tsx`, `application/App.tsx`, `log.ts` and `package.json`. `docs-website/docs/presidents-demo.md:23` changes its sentences about the state and the effect.

These commands verify it.

- `pnpm install`
- `pnpm compile-libs`
- `pnpm --filter @isograph/react test`
- `pnpm --filter @isograph/react tsc`
- `pnpm --filter presidents-demo typecheck`
- `pnpm --filter presidents-demo build`
- `pnpm run lint --deny-warnings`
- `pnpm --filter presidents-demo dev`, then in the browser: the Gallery shows its page, the log starts with `navigating to Gallery, No. 3`, a click on Next lists the `request start` and `constructing` entries of president 4 before the `destroying` entries of president 3, the browser's back button returns to president 3, and the browser console has no React warning.

### 3. `useImperativeReference`, and the demo's `LineageButton`

This change adds `react/useImperativeReference.ts`, `react/useImperativeReference.test.tsx` and the three exports in `index.ts`.

The demo changes as section "The demo" shows: the new file `application/components/LineageButton.tsx`, the selection and the element in `application/pages/GalleryPage.tsx`, and the entry in the test of `crates/isograph_cli/src/compile.rs`. The compiler regenerates `demos/presidents/src/__isograph`.

These commands verify it.

- `cargo build -p ts_graphql_react_isograph_cli`, then `target/debug/isograph start --config demos/presidents/isograph.config.json`, then `target/debug/isograph logs --config demos/presidents/isograph.config.json` until it prints a line with `compiled errors=0`, then `target/debug/isograph stop --config demos/presidents/isograph.config.json`. `git status` then lists the generated files that section "The demo" names.
- `cargo test -p isograph_cli the_presidents_demo_has_no_errors_and_generates_its_artifacts`
- `pnpm compile-libs`
- `pnpm --filter @isograph/react test`
- `pnpm --filter @isograph/react tsc`
- `pnpm --filter presidents-demo typecheck`
- `pnpm --filter presidents-demo build`
- `pnpm run lint --deny-warnings`
- `pnpm --filter presidents-demo dev`, then in the browser: the Gallery shows the button "Show who came before", a click lists `request start /presidents/3/predecessor` and the requests of the presidents before in the log and shows the line of cards, and a click on Mount Rushmore lists `destroying President.predecessor` once for each president of the line.

### 4. `loadEntrypoint`, and loaders on the demo's routes

This change starts after the demo has its router, which is separate work, and after open question 17 and question 4 for the owner are settled. It adds `core/loadEntrypoint.ts`, `core/loadEntrypoint.test.tsx` and the export in `index.ts`. The package gains no dependency, because the tests of `loadEntrypoint` use no router.

In the demo, `const environment` moves from `main.tsx` to a module of its own, which `main.tsx` and the module of the routes import. Each route with a parameter gains a loader and a `shouldRevalidate` of the form that section "From a route" shows. The route's components do not change. This doc does not write the before and after of the routes, because the demo routes on the fragment of the URL in `App.tsx` and has no router library and no loader. The doc of this change is updated with them when the router has landed, before the change starts.

These commands verify it.

- `pnpm compile-libs`
- `pnpm --filter @isograph/react test`
- `pnpm --filter @isograph/react tsc`
- `pnpm --filter presidents-demo typecheck`
- `pnpm --filter presidents-demo build`
- `pnpm run lint --deny-warnings`
- `pnpm --filter presidents-demo dev`, then in the browser: the log of a navigation is the same as after change 2, the address bar shows the route, the browser's back button returns to the route before, and two clicks on Next in quick succession leave one page on screen and write `request cancelled` for each request of the page that was skipped.
