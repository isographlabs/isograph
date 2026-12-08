import { transform } from 'esbuild';
import ts from 'typescript';
import { internalFieldNames, internalFieldPattern } from './field-names.ts';

function isInternalFieldName(
  text: string,
): text is keyof typeof internalFieldNames {
  return Object.hasOwn(internalFieldNames, text);
}

/**
 * Replaces each string literal whose whole value is an internal field name
 * with the field's short name. Inside Pico, such a string can only name the
 * field, as in `Object.defineProperty(node, 'status', …)`. The replacement is
 * padded with spaces to the length of the original literal, so every later
 * token keeps its position and the source map that esbuild produces from the
 * result still points into the original code.
 */
function renameFieldStrings(code: string, fileName: string): string {
  const sourceFile = ts.createSourceFile(
    fileName,
    code,
    ts.ScriptTarget.Latest,
    true,
    fileName.endsWith('.ts') ? ts.ScriptKind.TS : ts.ScriptKind.JS,
  );
  const literals: Array<ts.StringLiteral | ts.NoSubstitutionTemplateLiteral> =
    [];
  const visit = (node: ts.Node): void => {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
      literals.push(node);
    }
    node.forEachChild(visit);
  };
  visit(sourceFile);
  return literals.reduceRight((renamed, literal) => {
    if (!isInternalFieldName(literal.text)) {
      return renamed;
    }
    const start = literal.getStart();
    const end = literal.getEnd();
    const quote = code[start];
    const replacement = `${quote}${internalFieldNames[literal.text]}${quote}`;
    return (
      renamed.slice(0, start) +
      replacement.padEnd(end - start, ' ') +
      renamed.slice(end)
    );
  }, code);
}

/**
 * Renames Pico's internal fields in `code`: string literals that name a
 * field, which include quoted keys, then every other property access and key
 * through esbuild's `mangleProps`, with the fixed names of `field-names.ts`.
 */
export async function renameInternalFields(
  code: string,
  fileName: string,
): Promise<{ readonly code: string; readonly map: string }> {
  const result = await transform(renameFieldStrings(code, fileName), {
    loader: fileName.endsWith('.ts') ? 'ts' : 'js',
    mangleProps: internalFieldPattern,
    mangleCache: { ...internalFieldNames },
    sourcemap: true,
    sourcefile: fileName,
  });
  return { code: result.code, map: result.map };
}
