# TypeScript coding standards

These rules are for the runtime, the plugins, the extension and the demos, and not for generated files.

- No `any`. Use `unknown` and narrow it.
- Properties are `readonly`. An array is a `ReadonlyArray<T>`.
- No tuples. Values that belong together are an object with named keys, such as `{ readonly name: ArgumentName; readonly value: unknown }`, and not `readonly [name: ArgumentName, value: unknown]`. This also holds for the code that the compiler and the plugins generate. The only exception is `ItemCleanupPair<T>`. `pico-js` is designed the way it is, and this rule is no reason to change it.
- A list of objects in a signature has a named type, such as `args: ArgumentValues`, and not `args: ReadonlyArray<{ readonly name: ArgumentName; readonly value: unknown }>`.
- A string or a number with a meaning of its own, such as the name of a type, an ID or a key, has a branded type: `type TypeName = string & { readonly [typeNameBrand]: true }`. A plain `string` is only for text. A value gets its brand once, where it comes into being.
- A file has one subject. For example, the store, reading from it, normalizing a response and sending a request are four files.
- A cleanup has the type `CleanupFn`, and a value with its cleanup is an `ItemCleanupPair<T>`, both from `@isograph/disposable-types`. Do not write out `() => void` or `readonly [T, () => void]` for them.
- A union of objects has a `kind` in upper camel case, such as `'Loadable'`, and code switches on it.
- A closure is defined in the branch that needs it, and not above an early return. Code does not define a closure to call it right away.
- A parameter that is mutated has a name that starts with `mutable`.
- Code never iterates over the keys of an object. The compiler generates what the code has to visit as a list in advance, such as a normalization AST or the names of the arguments of a field.
- No `useEffect` with Isograph. A side effect is a field with `@disposable`: its function starts it, and its cleanup ends it.
