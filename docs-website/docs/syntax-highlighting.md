# Syntax highlighting on a website

`@isograph/prism` colors `iso` literals and `.iso` files on a website that uses [Prism](https://prismjs.com/). The tokens come from the compiler, so a change of the `iso` syntax needs no change on the website. Only a new kind of token needs a new line in `prismTypes` of the package.

The package is not on npm. It is in [`libs/isograph-prism`](https://github.com/isographlabs/isograph/tree/i2/libs/isograph-prism).

## Get the tokens in the build

`isoTokens` runs [`isograph tokens`](./workflow.md#commands) for the text of a code block. It needs Node and the program `isograph`, so call it when you build the website, and put the result into the page.

```ts
import { isoTokens } from '@isograph/prism/build';

const code = 'export const load = iso(`fn() => HomePage`);';
const tokens = isoTokens('target/debug/isograph', code, 'tsx');
```

The last argument is the extension of a file with this text: `iso`, `ts`, `tsx`, `js` or `jsx`. The function throws an error if the compiler returns a kind of token that the package does not know.

## Show the tokens in the page

`withIsoTokens` puts these tokens in the place of the tokens that Prism has there. Call it in a hook of Prism. `isoTokensOfCode` is a `Map` from the text of a code block to the result of `isoTokens`:

```ts
import { withIsoTokens } from '@isograph/prism';

Prism.languages.iso = {};
Prism.hooks.add('after-tokenize', (env) => {
  const isoTokens = isoTokensOfCode.get(env.code);
  if (isoTokens !== undefined) {
    env.tokens = withIsoTokens(env.tokens, isoTokens, Prism.Token);
  }
});
```

The language `iso` has an empty grammar, because all of its tokens come from the compiler. Prism does not run this hook for a language without a grammar.

`Prism` is the default export of `prismjs` or the export `Prism` of `prism-react-renderer`. The tokens have standard names of Prism, such as `keyword` and `class-name`. A theme colors a token only if it has a color for its name. The themes `github` and `dracula` of `prism-react-renderer` have none for `class-name`.
