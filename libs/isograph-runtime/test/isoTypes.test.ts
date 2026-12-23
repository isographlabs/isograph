import { expectTypeOf, test } from 'vitest';
import type {
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '../src/isoTypes';

test('generated overloads accept the leading whitespace the parser skips', () => {
  type Literal = '\uFEFF\f\r\n\t field Root.Page';
  expectTypeOf<
    MatchesWhitespaceAndString<'field Root.Page', Literal>
  >().toEqualTypeOf<Literal>();
});

test('the overload of a loadable accepts only its whole text', () => {
  type Matches<T> = MatchesExactString<'loadable Root.pair', T>;
  type Text = 'loadable Root.pair';
  expectTypeOf<Matches<Text>>().toEqualTypeOf<Text>();
  expectTypeOf<Matches<`${Text}<Number>`>>().toBeNever();
  expectTypeOf<Matches<` ${Text}`>>().toBeNever();
});
