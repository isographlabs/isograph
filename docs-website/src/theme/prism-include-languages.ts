import { type IsoToken, withIsoTokens } from '@isograph/prism';
import includeLanguages from '@theme-original/prism-include-languages';
import type { Prism as PrismInstance } from 'prism-react-renderer';

/**
 * The iso tokens of each code block that was rendered. The key is the class
 * name of its language and the text that Prism receives.
 */
export const isoTokensOfCode = new Map<string, ReadonlyArray<IsoToken>>();

export default function prismIncludeLanguages(
  mutablePrism: typeof PrismInstance,
): void {
  includeLanguages(mutablePrism);
  // Prism does not run this hook for a language without a grammar.
  mutablePrism.languages.iso = {};
  mutablePrism.hooks.add('after-tokenize', (mutableEnv) => {
    const { code, language, tokens } = mutableEnv;
    const isoTokens = isoTokensOfCode.get(`language-${language} ${code}`);
    if (isoTokens !== undefined) {
      mutableEnv.tokens = withIsoTokens(tokens, isoTokens, mutablePrism.Token);
    }
  });
}
