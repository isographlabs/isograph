import ts from 'typescript';
import { expect, test, vi } from 'vitest';
import plugin from './index';

test('only calls to the generated iso import suppress TypeScript references', () => {
  const file = 'page.ts';
  const text = [
    "import { iso } from './__isograph/iso';",
    'iso(`field Root.Page`);',
    'function other(iso) { iso(`unrelated`); }',
  ].join('\n');
  const options = { noLib: true, noResolve: true, types: [] };
  const host = ts.createCompilerHost(options);
  host.getSourceFile = (name) =>
    name === file
      ? ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true)
      : undefined;
  const program = ts.createProgram([file], options, host);
  const references = [{ references: [] }];
  const findReferences = vi.fn(() => references);
  const service = plugin({ typescript: ts }).create({
    languageService: { getProgram: () => program, findReferences },
  });

  expect(service.findReferences(file, text.indexOf('Page'))).toEqual([]);
  expect(findReferences).not.toHaveBeenCalled();

  const position = text.indexOf('unrelated');
  expect(service.findReferences(file, position)).toBe(references);
  expect(findReferences).toHaveBeenCalledWith(file, position);
});

const imports = ['./__isograph/iso', '@iso', './barrel'];
test.each(imports)('rename leaves the %s literal intact', (source) => {
  const file = '/page.ts';
  const text = [
    `import { iso } from '${source}';`,
    'iso(`field Root.Page => { president }`);',
    'const term = { president: 1 }; term.president;',
  ].join('\n');
  const files = new Map([
    [file, text],
    ['/barrel.ts', "export { iso } from './__isograph/iso';"],
    [
      '/__isograph/iso.ts',
      'export declare function iso<T extends string>(literal: T): void;',
    ],
  ]);
  const languageService = ts.createLanguageService({
    getCurrentDirectory: () => '/',
    getCompilationSettings: () => ({
      noLib: true,
      types: [],
      paths: { '@iso': ['/__isograph/iso.ts'] },
    }),
    getScriptFileNames: () => [...files.keys()],
    getScriptVersion: () => '1',
    getScriptSnapshot: (name) =>
      files.has(name)
        ? ts.ScriptSnapshot.fromString(files.get(name))
        : undefined,
    getDefaultLibFileName: ts.getDefaultLibFilePath,
    fileExists: (name) => files.has(name),
    readFile: (name) => files.get(name),
  });
  const service = plugin({ typescript: ts }).create({ languageService });

  const selection = text.indexOf('president');
  expect(service.getRenameInfo(file, selection).canRename).toBe(false);
  expect(
    service.findRenameLocations(file, selection, false, false),
  ).toBeUndefined();

  const property = text.lastIndexOf('president');
  expect(service.getRenameInfo(file, property).canRename).toBe(true);
  expect(service.findRenameLocations(file, property, false, false)).toEqual(
    languageService.findRenameLocations(file, property, false, false),
  );
});
