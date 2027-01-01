export type ConvertInput = (value: unknown) => unknown;

export type Variant<T> = { readonly kind: string; readonly value: T };

type Entries = ReadonlyArray<readonly [key: string, value: unknown]>;

export const value: ConvertInput = (value) => value;

export const enumValue =
  (names: { readonly [kind: string]: string }): ConvertInput =>
  (value) =>
    names[(value as Variant<unknown>).kind];

export const list =
  (convert: ConvertInput): ConvertInput =>
  (value) =>
    (value as ReadonlyArray<unknown>).map((item) => convert(item) ?? null);

export const option =
  (convert: ConvertInput): ConvertInput =>
  (value) => {
    const { kind, value: some } = value as Variant<unknown>;
    return kind === 'Option.None' ? undefined : convert(some);
  };

export const objectOf = (
  entries: Entries,
): { readonly [key: string]: unknown } =>
  Object.fromEntries(entries.filter(([, value]) => value !== undefined));

export const inputObject =
  (
    members: () => ReadonlyArray<
      readonly [name: string, convert: ConvertInput]
    >,
  ): ConvertInput =>
  (value) =>
    objectOf(
      members().map(([name, convert]) => [
        name,
        convert((value as { readonly [member: string]: unknown })[name]),
      ]),
    );
