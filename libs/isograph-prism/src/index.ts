import { prismTypes } from './prismTypes';

/** A token of `isograph tokens`. `start` and `end` are indices in the text. */
export type IsoToken = {
  readonly start: number;
  readonly end: number;
  readonly kind: keyof typeof prismTypes;
};

/** The type `TokenStream` of `prismjs`. */
export type PrismTokens = string | PrismToken | (string | PrismToken)[];

/** The type `Token` of `prismjs`. */
type PrismToken = {
  readonly type: string;
  readonly content: PrismTokens;
  readonly alias: string | string[];
  readonly length: number;
  readonly greedy: boolean;
};

/** The class `Prism.Token`. */
type PrismTokenClass = new (
  type: string,
  content: PrismTokens,
  alias?: string | string[],
  text?: string,
) => PrismToken;

/**
 * For the page: puts the iso tokens into the ones that Prism has. Both are the
 * tokens of the same text. `Token` is `Prism.Token`.
 */
export function withIsoTokens(
  tokens: PrismTokens,
  isoTokens: ReadonlyArray<IsoToken>,
  Token: PrismTokenClass,
): PrismTokens {
  const between = (start: number, end: number) => {
    const part = slice(tokens, start, end, Token);
    const text = textOf(part);
    // The compiler returns no token for a comma, and in Prism the comma is a
    // part of a string.
    return /^[\s,]+$/.test(text) ? [text] : part;
  };
  return [
    ...isoTokens.flatMap(({ start, end, kind }, index) => {
      const text = textOf(slice(tokens, start, end, Token));
      return [
        ...between(isoTokens[index - 1]?.end ?? 0, start),
        new Token(prismTypes[kind], text, undefined, text),
      ];
    }),
    ...between(isoTokens.at(-1)?.end ?? 0, Infinity),
  ];
}

function slice(
  tokens: PrismTokens,
  start: number,
  end: number,
  Token: PrismTokenClass,
): (string | PrismToken)[] {
  let offset = 0;
  return [tokens].flat().flatMap((token): PrismTokens => {
    const from = Math.max(start - offset, 0);
    const to = Math.min(end - offset, token.length);
    offset += token.length;
    if (from >= to) {
      return [];
    }
    const part = textOf(token).slice(from, to);
    return typeof token === 'string'
      ? part
      : new Token(
          token.type,
          slice(token.content, from, to, Token),
          token.alias,
          part,
        );
  });
}

function textOf(tokens: PrismTokens): string {
  return [tokens]
    .flat()
    .map((token) => (typeof token === 'string' ? token : textOf(token.content)))
    .join('');
}
