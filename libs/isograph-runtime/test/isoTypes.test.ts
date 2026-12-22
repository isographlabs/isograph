import { expectTypeOf, test } from 'vitest';
import type { MatchesWhitespaceAndString } from '../src/isoTypes';

test('generated overloads accept the leading whitespace the parser skips', () => {
  type Literal = '\uFEFF\f\r\n\t field Root.Page';
  expectTypeOf<
    MatchesWhitespaceAndString<'field Root.Page', Literal>
  >().toEqualTypeOf<Literal>();
});
