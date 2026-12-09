// The file the compiler generates: one overload of `iso` per literal, which gives the function the author passes to it
// its types. Written by hand here, and only for `field Query.user`. This demo has no Babel plugin, so the call runs,
// and `iso` returns the function it is given.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { FieldMap, Query, User } from '../HomePage';

type WhitespaceCharacter = ' ' | '\t' | '\n';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}` ? Whitespace<In> : In;
type MatchesWhitespaceAndString<TString extends string, T> = Whitespace<T> extends `${TString}${string}` ? T : never;

type Field<TInput, TRecord> = (input: TInput) => ItemCleanupPair<FieldMap<TRecord>>;

type Query__user__input = {
  readonly data: null;
  readonly parameters: {};
  readonly self: typeof Query;
};

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.user to User', T>,
): (field: Field<Query__user__input, typeof User>) => Field<Query__user__input, typeof User>;

export function iso(_literal: string): <TField>(field: TField) => TField {
  return (field) => field;
}
