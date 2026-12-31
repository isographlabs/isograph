import { execFileSync } from 'node:child_process';
import type { IsoToken } from './index';
import { prismTypes } from './prismTypes';

/**
 * For a build step: runs `isograph tokens` for a text. `command` is the path of
 * the program `isograph`. `extension` is the extension of a file with this
 * text, such as `iso` or `tsx`. Throws if the compiler returns a kind of token
 * that this package does not know.
 */
export function isoTokens(
  command: string,
  code: string,
  extension: string,
): ReadonlyArray<IsoToken> {
  const tokens: ReadonlyArray<IsoToken> = JSON.parse(
    execFileSync(command, ['tokens', '--extension', extension], {
      input: code,
      encoding: 'utf8',
      maxBuffer: Infinity,
    }),
  );
  const unknown = tokens.find(({ kind }) => !Object.hasOwn(prismTypes, kind));
  if (unknown !== undefined) {
    throw new Error(
      `@isograph/prism has no Prism name for the kind \`${unknown.kind}\` of the compiler. Add it to \`prismTypes\`.`,
    );
  }
  return tokens;
}
