import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ConstructedField } from './executionPlan';

// The types the generated `iso.ts` and output types are written with.

type WhitespaceCharacter = ' ' | '\t' | '\n';
type Whitespace<In> = In extends `${WhitespaceCharacter}${infer In}`
  ? Whitespace<In>
  : In;
export type MatchesWhitespaceAndString<TString extends string, T> =
  Whitespace<T> extends `${TString}${string}` ? T : never;

/**
 * The type of `iso` for a field declared with `to`. `TRecord` is the backing type of the entity it leads to. The
 * field's function decides what its three functions return.
 */
export type IdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => TConstructedField,
) => (input: TInput) => TConstructedField;

/** The type of `iso` for a field declared with `to` and `@disposable`. */
export type DisposableIdentityWithInputTo<TInput, TRecord> = <
  TConstructedField extends ConstructedField<TRecord>,
>(
  field: (input: TInput) => ItemCleanupPair<TConstructedField>,
) => (input: TInput) => ItemCleanupPair<TConstructedField>;

/** The type of `iso` for a field declared without `to`. The field's function decides the type of its value. */
export type IdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => TValue,
) => (input: TInput) => TValue;

/** The type of `iso` for a field declared without `to` and with `@disposable`. */
export type DisposableIdentityWithInput<TInput> = <TValue>(
  field: (input: TInput) => ItemCleanupPair<TValue>,
) => (input: TInput) => ItemCleanupPair<TValue>;

/** The type of `iso` for an entity. The const it is assigned to has the entity's backing type. */
export type Entity = <TBacking>() => TBacking;

declare const constructedOnRecordBrand: unique symbol;

/** Stands in for the type of the fields constructed on one record. No other type is assignable to it. */
export type ConstructedOnRecord = { readonly [constructedOnRecordBrand]: true };

/**
 * `TConstructedField`, what a field declared with `to` constructs. Compiles only when `TReaderSelectionSet` receives,
 * as `constructed`, what `TMergedSelectionSet` returns.
 */
export type CheckedConstructedField<
  TConstructedField,
  TMergedSelectionSet extends (
    constructRecord: never,
  ) => ItemCleanupPair<Parameters<TReaderSelectionSet>[0]>,
  TReaderSelectionSet extends (constructed: never, read: never) => unknown,
> = TMergedSelectionSet extends unknown ? TConstructedField : never;
