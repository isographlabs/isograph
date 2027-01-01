# TypeScript coding standards

These rules apply to the runtime, the plugins, the extension and the demos. The rules for type aliases, brands, tuples and `kind` also apply to generated TypeScript and fixtures.

- No `any`. Use `unknown` and narrow it.
- Properties are `readonly`. An array is a `ReadonlyArray<T>`.
- No tuples. Values that belong together are an object with named keys, such as `{ readonly name: ArgumentName; readonly value: unknown }`, and not `readonly [name: ArgumentName, value: unknown]`. This also holds for the code that the compiler and the plugins generate. The only exception is `ItemCleanupPair<T>`. `pico-js` is designed the way it is, and this rule is no reason to change it.
- Code reuses the type alias for each concept. For example, a function that takes a list of arguments declares `args: Args`, where `type Args = ReadonlyArray<Argument>`.
- Each string or number with a distinct meaning has a branded type. For example, `type TypeName = string & { readonly [typeNameBrand]: true }` distinguishes a type name from a record ID. A plain `string` is only for text. A value gets its brand once, where it comes into being.
- Special values and free-form values have separate namespaces. For example, `/login` starts sign-in and `/users/login` opens the profile of the user called `login`.
- A file has one subject. For example, the store, reading from it, normalizing a response and sending a request are four files.
- A cleanup has the type `CleanupFn`, and a value with its cleanup is an `ItemCleanupPair<T>`, both from `@isograph/disposable-types`. Do not write out `() => void` or `readonly [T, () => void]` for them.
- A union of objects uses `'Type.Variant'` for its `kind`, with both parts in upper camel case. Code switches on the qualified value, such as `'Result.Ok'` or `'Result.Err'`.
- A closure is defined in the branch that needs it, and not above an early return. Code does not define a closure to call it right away.
- A parameter that is mutated has a name that starts with `mutable`.
- Code never iterates over the keys of an object. The compiler generates what the code has to visit as a list in advance, such as a normalization AST or the names of the arguments of a field.
- No `useEffect` with Isograph. A side effect is a field with `@disposable`: its function starts it, and its cleanup ends it.

## Asynchronous code

- Asynchronous state is one object that code reads synchronously. It is pending or it has its result, and a pending one has a promise to wait for. A `PromiseWrapper` is such an object. When something changes, the whole object in the cell is replaced, so no code checks whether an object is still up to date.
- One small piece of code owns the state and its promise, such as `PromiseWrapper.ts`. No other code resolves a promise by hand next to a change of state.
- `wrapPromise` records the result in its first callback so that later callbacks can read the new state.
- A value derived from a `PromiseWrapper` comes from `mapPromiseWrapper`, and a value that is already there from `wrapResolvedValue`. `wrapPromise(wrapper.promise.then(f))` is pending although the value is there.
- The value of a promise has no function `then`, because the promise would take over its result.
- Success and failure are the two callbacks of one `then`, as in `wrapper.promise.then(update, update)`. With `.then(write).catch(writeError)`, an exception during `write` would count as a failed request.
- If the cleanup runs before the answer arrives, the callback does not write the answer. `sendRequest` of the GraphQL plugin is an example.
- `getUnsafe` of a cell returns the same object until the cell changes. A derived cell comes from `mapCell`, which keeps its last result.
- A render takes a temporary retain, which ends by itself if the component never commits. The effect converts it to a permanent one with `retainPermanently`.
- A test that decides when a promise settles uses `Promise.withResolvers`, and then waits for the promise or for `act`.
