# TypeScript coding standards

These rules are for the runtime, the plugins, the extension and the demos, and not for generated files.

- No `any`. Use `unknown` and narrow it.
- Properties are `readonly`. An array is a `ReadonlyArray<T>`. A pair is `readonly [A, B]`.
- A union of objects has a `kind` in upper camel case, such as `'Loadable'`, and code switches on it.
- A parameter that is mutated has a name that starts with `mutable`.
- Private state is `#field`, and an object with private fields is never put in a `Proxy`.
- The target is ES2022 or later.
- No `useEffect` with Isograph. A side effect is a field with `@disposable`: its function starts it, and its cleanup ends it.
