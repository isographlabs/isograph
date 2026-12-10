# Step 1: the Babel plugin accepts a called entity literal

Overview: [overview.md](overview.md), decision 12.

An entity is declared as a call of the literal, with the backing type as the type argument:

```ts
// from demos/construction/src/HomePage.tsx
export const User = iso(`entity User`)<{
  readonly name: string;
  readonly email: string;
  readonly bestFriendId: string;
  readonly friendIds: ReadonlyArray<string>;
}>();
```

Today the plugin throws `Invalid iso tag usage. An entity literal cannot be called.` on this form and replaces the bare form `` iso(`entity User`) `` with `void 0`. After this step the plugin replaces the whole outer call with `void 0`, and throws on an entity literal that is not called or whose call has an argument. The exported const then holds `undefined` at runtime, and only its type is used.

Upstream's Babel plugin has no entity support (`../isograph/libs/isograph-babel-plugin/compileTag.ts`), so there is no upstream behaviour to keep.

This step changes two files, `libs/isograph-babel-plugin/compileTag.js` and `libs/isograph-babel-plugin/BabelPluginIsograph.test.js`. It changes nothing else. The SWC plugin keeps its current behaviour.

## What the user sees

| Source | After the plugin |
| --- | --- |
| `` export const User = iso(`entity User`)<{ readonly id: string }>(); `` | `export const User = void 0;` |
| `` export const User = iso(`entity User`)(); `` | `export const User = void 0;` |
| `` export const User = iso(`entity User`); `` | The plugin throws ``Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().`` |
| `` export const User = iso(`entity User`)(f); `` | The plugin throws the same message. |

The type argument is TypeScript's concern. The plugin does not look at it.

## The change to `compileTag.js`

Babel parses `` iso(`entity User`)<T>() `` as a `CallExpression` whose `callee` is the inner `CallExpression` `` iso(`entity User`) ``, whose `typeParameters` hold `<T>`, and whose `arguments` are empty. The visitor reaches the inner call with `path`, so the outer call is `path.parentPath`. The `field` branch of the same function already replaces `path.parentPath` from the inner call's visit.

```js
// from libs/isograph-babel-plugin/compileTag.js, before
    const literal = parseIsoLiteral(path);
    if (literal.kind === 'entity') {
      if (path.parentPath.isCallExpression({ callee: path.node })) {
        throw new Error(
          'Invalid iso tag usage. An entity literal cannot be called.',
        );
      }
      path.replaceWith(path.scope.buildUndefinedNode());
      return false;
    }
```

```js
// from libs/isograph-babel-plugin/compileTag.js, after
    const literal = parseIsoLiteral(path);
    if (literal.kind === 'entity') {
      const call = path.parentPath;
      if (
        !call.isCallExpression({ callee: path.node }) ||
        call.node.arguments.length !== 0
      ) {
        throw new Error(
          'Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().',
        );
      }
      call.replaceWith(call.scope.buildUndefinedNode());
      return false;
    }
```

Nothing else in the file changes. `entityRegex`, `parseIsoLiteral` and `compileImportStatement` are unchanged.

## The change to `BabelPluginIsograph.test.js`

The plugin's tests assert the behaviour this step removes, so three existing tests change. This step adds no test.

`transformIn` parses TypeScript, so that a test can write the type argument. Plain JavaScript in the other tests parses the same way.

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js, before
    transform(code, {
      babelrc: false,
      configFile: false,
      sourceType,
      filename: path.join(projectDirectory, relativeFilename),
      plugins: [[plugin, { searchFrom: projectDirectory }]],
    })?.code ?? ''
```

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js, after
    transform(code, {
      babelrc: false,
      configFile: false,
      sourceType,
      filename: path.join(projectDirectory, relativeFilename),
      parserOpts: { plugins: ['typescript'] },
      plugins: [[plugin, { searchFrom: projectDirectory }]],
    })?.code ?? ''
```

The three tests, after:

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js, after
  test('should replace a called entity literal with undefined', () => {
    const code =
      'const A = iso(`entity Owner`)<{ readonly id: string }>(); const B = iso(`\n  entity Owner\n`)();';

    expect(transformIn(code, project)).toBe(
      ['const A = void 0;', 'const B = void 0;'].join('\n'),
    );
  });

  test('should replace a called entity literal in a script with undefined', () => {
    const code = 'const A = iso(`entity Owner`)<{ readonly id: string }>();';

    expect(
      transformIn(
        code,
        project,
        'src/components/Home/Header/File.ts',
        'script',
      ),
    ).toBe('const A = void 0;');
  });

  test('should reject an entity literal that is not called with no arguments', () => {
    const message =
      'Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().';

    expect(() => transformIn('const a = iso(`entity Owner`);', project)).toThrow(
      message,
    );
    expect(() =>
      transformIn('const a = iso(`entity Owner`)(f);', project),
    ).toThrow(message);
  });
```

They replace, in order, `should replace an entity literal with undefined`, `should replace an entity literal in a script with undefined` and `should reject a called entity literal`.

## Checks

```sh
pnpm --filter @isograph/babel-plugin test
pnpm --filter @isograph/babel-plugin typecheck
pnpm lint
```

`pnpm --filter @isograph/babel-plugin test` reports 16 tests, all passing. If the generator prints something other than `const A = void 0;` for the replaced call, the step stops and reports what it printed.

One commit: `Accept a called entity literal in the Babel plugin`.
