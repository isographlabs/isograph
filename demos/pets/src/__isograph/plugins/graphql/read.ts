import {
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import type { Option } from '../../types';
import type { ConvertInput, Variant } from './input';
import {
  type ArgumentName,
  type DataId,
  type FieldName,
  getParentRecordKey,
  type GraphQLStore,
  ROOT_ID,
  type StoreLink,
  subscribeToAnyChangesToRecord,
  type TypeName,
} from './store';

export type ToLink<Self> = (self: Self) => StoreLink;

export const root =
  (type: TypeName): ToLink<null> =>
  () => ({ __link: ROOT_ID, __typename: type });

export const object =
  (type: TypeName): ToLink<string> =>
  (id) => ({ __link: id as DataId, __typename: type });

export const idOf =
  <Id>(toLink: ToLink<Id>): ToLink<{ readonly id: Id }> =>
  ({ id }) =>
    toLink(id);

export const some =
  <Some>(toLink: (value: Some) => StoreLink | null) =>
  (self: Option<Some>): StoreLink | null =>
    self.kind === 'Option.None' ? null : toLink(self.value);

export const oneOf =
  <Link extends StoreLink | null>(
    variants: ReadonlyArray<
      readonly [kind: string, toLink: (self: never) => Link]
    >,
  ) =>
  ({ kind, value }: Variant<unknown>): Link => {
    const [, toLink] = variants.find(([variant]) => variant === kind)!;
    return toLink(value as never);
  };

type Arguments = ReadonlyArray<
  readonly [name: ArgumentName, convert: ConvertInput]
>;

type Input<Self> = {
  readonly self: Self;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: ArgumentName]: unknown;
  };
};

function read<Self, V>(
  toLink: ToLink<Self>,
  field: FieldName,
  args: Arguments,
  { self, parameters }: Input<Self>,
): PromiseWrapper<V> {
  const { graphqlStore } = parameters;
  const link = toLink(self);
  const { __link, __typename } = link;
  const key = getParentRecordKey(
    field,
    args.map(([name, convert]) => [name, convert(parameters[name])]),
  );
  const value = graphqlStore.data[__typename]?.[__link]?.[key] as V | undefined;
  if (value !== undefined) {
    return wrapResolvedValue(value);
  }
  return wrapPromise(
    new Promise<V>((resolve) => {
      const unsubscribe = subscribeToAnyChangesToRecord(
        graphqlStore,
        link,
        () => {
          const value = graphqlStore.data[__typename]?.[__link]?.[key] as
            | V
            | undefined;
          if (value !== undefined) {
            unsubscribe();
            resolve(value);
          }
        },
      );
    }),
  );
}

export const value = <T>(value: T) => value;

export const enumValue =
  <T extends { readonly kind: string }>(type: TypeName) =>
  (value: string) =>
    ({ kind: `${type}.${value}`, value: null }) as unknown as T;

export const dataId = (link: StoreLink) => link.__link;

export const record = <R extends { readonly id: string }>(link: StoreLink) =>
  ({ id: link.__link as string }) as R;

export const variant =
  <T extends { readonly kind: string; readonly value: unknown }>(
    variants: ReadonlyArray<
      readonly [
        type: TypeName,
        kind: T['kind'],
        convert: (link: StoreLink) => T['value'],
      ]
    >,
  ) =>
  (link: StoreLink) => {
    const [, kind, convert] = variants.find(
      ([type]) => type === link.__typename,
    )!;
    return { kind, value: convert(link) } as T;
  };

export const list =
  <V, T>(convert: (value: V) => T) =>
  (values: ReadonlyArray<V>): ReadonlyArray<T> =>
    values.map(convert);

export const option =
  <V, T>(convert: (value: V) => T) =>
  (value: V | null): Option<T> =>
    (value == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: convert(value) }) as Option<T>;

export const readScalar =
  <Self, V, T>(
    toLink: ToLink<Self>,
    field: FieldName,
    args: Arguments,
    convert: (value: V) => T,
  ) =>
  (input: Input<Self>) =>
    mapPromiseWrapper(read<Self, V>(toLink, field, args, input), convert);

type Item = { readonly item: never };

type Nested<S, T> = [S] extends [Item]
  ? T
  : [S] extends [ReadonlyArray<infer I>]
    ? ReadonlyArray<Nested<I, T>>
    : [S] extends [Option<infer I>]
      ? Nested<I, T> | null
      : never;

type Output<S, T> = [S] extends [Item]
  ? T
  : [S] extends [ReadonlyArray<infer I>]
    ? ReadonlyArray<Output<I, T>>
    : [S] extends [Option<infer I>]
      ? Option<Output<I, T>>
      : never;

type Structure<S> = {
  readonly construct: <L, C>(
    links: Nested<S, L>,
    construct: (link: L) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<Nested<S, C>>;
  readonly read: <C, T>(
    constructed: Nested<S, C>,
    readRecord: (record: C) => T,
  ) => Output<S, T>;
};

export const item: Structure<Item> = {
  construct: (link, construct) => construct(link),
  read: (constructed, readRecord) => readRecord(constructed),
};

export const listOf = <S>(
  inner: Structure<S>,
): Structure<ReadonlyArray<S>> => ({
  construct: (links, construct) =>
    joinCleanupsOfArray(links.map((link) => inner.construct(link, construct))),
  read: (constructed, readRecord) =>
    constructed.map((value) => inner.read(value, readRecord)),
});

export const optionOf = <S>(inner: Structure<S>): Structure<Option<S>> => ({
  construct: (links, construct) =>
    links == null ? [null, () => {}] : inner.construct(links, construct),
  read: <C, T>(
    constructed: Nested<S, C> | null,
    readRecord: (record: C) => T,
  ) =>
    option((some: Nested<S, C>) => inner.read(some, readRecord))(constructed),
});

export const readLinks =
  <Self, L extends StoreLink | null, R, S>(
    toLink: ToLink<Self>,
    field: FieldName,
    args: Arguments,
    convert: (link: L) => R,
    structure: Structure<S>,
  ) =>
  (input: Input<Self>) => ({
    mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
      transpose(
        mapPromiseWrapper(
          read<Self, Nested<S, L>>(toLink, field, args, input),
          (links) =>
            structure.construct(links, (link: L) => construct(convert(link))),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<Nested<S, C>>,
      readRecord: (record: C) => T,
    ) =>
      mapPromiseWrapper(constructed, (constructed) =>
        structure.read(constructed, readRecord),
      ),
  });
