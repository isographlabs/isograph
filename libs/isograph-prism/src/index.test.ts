import { expect, test } from 'vitest';
import { type PrismTokens, withIsoTokens } from './index';

class Token {
  greedy = false;
  length: number;
  constructor(
    public type: string,
    public content: PrismTokens,
    public alias: string | string[] = '',
    text = '',
  ) {
    this.length = text.length;
  }
}

test('the tokens of an iso literal replace a part of a string of Prism', () => {
  // iso(`fn() => A`)
  const literal = new Token('string', '`fn() => A`', '', '`fn() => A`');
  const tokens = withIsoTokens(
    ['iso(', literal, ')'],
    [
      { start: 5, end: 7, kind: 'keyword' },
      { start: 13, end: 14, kind: 'property' },
    ],
    Token,
  );
  expect(tokens).toEqual([
    'iso(',
    new Token('string', ['`'], '', '`'),
    new Token('keyword', 'fn', '', 'fn'),
    new Token('string', ['() => '], '', '() => '),
    new Token('property', 'A', '', 'A'),
    new Token('string', ['`'], '', '`'),
    ')',
  ]);
});
