# Isograph one-pager

This page describes how the parts of Isograph work together, from the source files to the rendered page. [The introduction](../index.md) shows the code.

## From the source to the page

1. You declare [types and fields](../fields.md) in `iso` literals. A component is a field, and so is a function that sends a request.
2. [The compiler](./compiler.md) runs in the background and reads the source files after each change. It checks every literal and writes [generated files](./generated-artifacts.md) into the folder `__isograph`. They contain the TypeScript types of the data and a list of the fields to construct for each `fn` literal.
3. `tsc` checks your functions and components against the generated types.
4. When you build the app, [the Babel plugin](./babel-plugin.md) replaces each `fn` literal with an import of its generated file.
5. When a page opens, the app calls the function of a `fn` literal. [The runtime](./runtime.md) constructs the fields in the list. The fields that need a server send their requests.
6. The call returns the component of the page. React renders it. A component that needs a response shows a fallback until the response arrives.
7. When the page closes, the app calls the cleanup that the call returned. It cancels the requests that are still running.

The compiler is also the language server. In an editor, `iso` literals have colors, errors, hover, completion, go to definition, references, rename and formatting.
