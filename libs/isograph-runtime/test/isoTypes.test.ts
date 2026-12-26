import { expectTypeOf, test } from 'vitest';
import type {
  Entity,
  Equal,
  GenericEntity,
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
  type Matches<T> = MatchesExactString<'fn() => pair', T>;
  type Text = 'fn() => pair';
  expectTypeOf<Matches<Text>>().toEqualTypeOf<Text>();
  expectTypeOf<Matches<`${Text}<Number>`>>().toBeNever();
  expectTypeOf<Matches<` ${Text}`>>().toBeNever();
});

// The plugins replace the call of an entity literal by the comparison.
const comparison = (equal?: unknown) => equal as never;

test('the comparison of an entity receives two values of the backing type', () => {
  type Draft = { readonly id: string };
  const entity: Entity = comparison;

  const draft = entity<Draft>((a, b) => a.id === b.id);

  expectTypeOf(draft).toEqualTypeOf<Draft>();
  expectTypeOf(entity<Draft>()).toEqualTypeOf<Draft>();
  // @ts-expect-error `undefined` cannot be called.
  entity<Draft>(undefined);
});

test('the comparison of a generic entity receives the comparison of each type argument', () => {
  type Box<T> = { readonly label: string; readonly item: T };
  type Backing = <T>() => Box<T>;
  const entity: GenericEntity<readonly [equalT: Equal<unknown>]> = comparison;

  const box = entity<Backing>((equalT) => (a, b) => {
    expectTypeOf(a).toEqualTypeOf<Box<unknown>>();
    return a.label === b.label && equalT(a.item, b.item);
  });

  expectTypeOf(box).toEqualTypeOf<Backing>();
  expectTypeOf(entity<Backing>()).toEqualTypeOf<Backing>();
  // @ts-expect-error `undefined` cannot be called.
  entity<Backing>(undefined);
});
