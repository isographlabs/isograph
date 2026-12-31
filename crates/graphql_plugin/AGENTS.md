# The GraphQL plugin

The canonical rule of the GraphQL plugin: never inspect the network response, or any other object, to find out what it contains or what type it has. The compiler knows this from the schema and the selections, so it generates a data structure that says it, such as the normalization AST, the way to read a field, or the conversion of an argument. The TypeScript code follows this structure and reads only the keys that it gives.

- Code such as `typeof value === 'object'`, `'value' in value`, `Array.isArray(value)`, `Object.keys(value)` or splitting a `kind` shows that something is missing in the generated data. Generate it.

Create as few network requests as possible. A field that can be in a query that is sent anyway does not get a request of its own. For example, `field Pet.root to Root` needs no ID, so the fields that a page selects below `root` are in the query of the page.
