import { transform, types } from '@babel/core';
import { describe, expect, test, vi } from 'vitest';
import plugin from './BabelPluginIsograph';

// @ts-ignore
async function mock(mockedUri, stub) {
  const { Module } = await import('module');
  const path = await import('path');
  // @ts-ignore
  Module._load_original = Module._load;
  // @ts-ignore
  Module._load = (uri, parent) => {
    if (uri === mockedUri) return stub(path);
    // @ts-ignore
    return Module._load_original(uri, parent);
  };
}

// In order to test `require`
vi.hoisted(
  () =>
    // @ts-ignore
    void mock('cosmiconfig', (path) => () => ({
      searchSync: (searchFrom = '.') => ({
        config: {
          project_root: './src/components',
          schema: './backend/schema.graphql',
          schema_extensions: ['./backend/schema-extension.graphql'],
        },
        filepath: `${path.resolve(searchFrom)}/isograph.config.json`,
      }),
    })),
);

describe('Babel plugin Isograph', () => {
  const transformerOpts = {
    babelrc: false,
    filename: './src/components/Home/Header/File.ts',
    plugins: [[plugin, {}]],
  };

  test('each plugin instance keeps its own project directory', () => {
    const first = plugin({ types }, { searchFrom: 'first' });
    plugin({ types }, { searchFrom: 'second' });

    const result = transform('iso(`entrypoint Query.HomeRoute`);', {
      babelrc: false,
      filename: 'Home.ts',
      plugins: [first],
    });
    expect(result?.code).toContain('first/src/components/__isograph/');
  });

  test('entrypoint imports do not use another plugin’s scope data', () => {
    /** @type {import('@babel/core').PluginObj} */
    const other = {
      visitor: {
        Program(path) {
          path.scope.setData('imports', 'occupied');
        },
      },
    };
    const result = transform('iso(`entrypoint Query.HomeRoute`);', {
      babelrc: false,
      filename: 'Home.ts',
      plugins: [other, [plugin, {}]],
    });
    expect(result?.code).toContain('HomeRoute/entrypoint.ts');
  });

  test('an entrypoint import needs a source filename', () => {
    expect(() =>
      transform('iso(`entrypoint Query.HomeRoute`);', {
        babelrc: false,
        plugins: [[plugin, {}]],
      }),
    ).toThrow('needs a filename to import an entrypoint');
  });

  test('should return an identity for non called iso function', () => {
    const code = `
      export const HomeRoute = iso(\`
          field Query.HomeRoute @component {
            pets {
              id
            }
          }
        \`);
      `;

    const result = transform(code, transformerOpts) ?? { code: '' };

    expect(result.code).toMatchInlineSnapshot(
      `"export const HomeRoute = x => x;"`,
    );
  });

  test('should preserve function call when iso applied', () => {
    const code = `
      import { iso } from '@iso';
      export const HomeRoute = iso(\`
          field Query.HomeRoute @component {
            pets {
              id
            }
          }
        \`)(function HomeRouteComponent(iso) {
        return iso('Render');
      });
      `;

    const result = transform(code, transformerOpts) ?? { code: '' };

    expect(result.code).toMatchInlineSnapshot(`
        "import { iso } from '@iso';
        export const HomeRoute = function HomeRouteComponent(iso) {
          return iso('Render');
        };"
      `);
  });

  test('a field call preserves the spread operator', () => {
    const code = 'const a = iso(`field Query.HomeRoute`)(...fields);';
    expect(transform(code, transformerOpts)?.code).toBe(
      'const a = (x => x)(...fields);',
    );
  });

  test('an import below the source directory has a relative path', () => {
    const result = transform('iso(`entrypoint Query.HomeRoute`);', {
      ...transformerOpts,
      filename: './File.ts',
    });

    expect(result?.code).toContain(
      '"./src/components/__isograph/Query/HomeRoute/entrypoint.ts"',
    );
  });

  test('should transform the iso function to a require call', () => {
    const code = `function test() { const a=iso(\`entrypoint Query.HomeRoute\`); }`;

    const result = transform(code, transformerOpts) ?? { code: '' };

    expect(result.code).toMatchInlineSnapshot(`
      "import _HomeRoute from "../../__isograph/Query/HomeRoute/entrypoint.ts";
      function test() {
        const a = _HomeRoute;
      }"
    `);
  });
});

for (const sourceType of /** @type {const} */ (['script', 'module'])) {
  test(`entrypoint references follow ${sourceType} source type`, () => {
    const result = transform('iso(`entrypoint Query.HomeRoute`);', {
      babelrc: false,
      filename: './src/components/Home/Header/File.ts',
      plugins: [[plugin, {}]],
      sourceType,
    });
    expect(result?.code).toContain(
      sourceType === 'module' ? 'import ' : 'require(',
    );
    expect(result?.code).not.toContain(
      sourceType === 'module' ? 'require(' : 'import ',
    );
  });
}
