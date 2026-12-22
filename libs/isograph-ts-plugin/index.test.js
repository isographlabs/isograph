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
