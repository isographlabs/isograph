const echo = ({ value }: { readonly value?: unknown }) =>
  JSON.stringify(value) ?? 'omitted';

export const rootValue = {
  string: echo,
  anId: echo,
  int: echo,
  float: echo,
  boolean: echo,
  stringOrNull: echo,
  idOrNull: echo,
  intOrNull: echo,
  floatOrNull: echo,
  booleanOrNull: echo,
  strings: echo,
  ids: echo,
  floats: echo,
  booleans: echo,
  intsOrNull: echo,
  listOrNull: echo,
  listOfIntsOrNull: echo,
  lists: echo,
  nested: echo,
  pair: ({ first, second }: { readonly first: string; readonly second: string }) =>
    JSON.stringify([first, second]),
};

export const args = {
  'fn(string: String, number: Number, boolean: Boolean, someNumber: Option<Number>, noNumber: Option<Number>, strings: Array<String>, someList: Option<Array<Option<Number>>>) => Page(string, number, boolean, someNumber, noNumber, strings, someList)':
    [
      'Makayla',
      2,
      true,
      { kind: 'Option.Some', value: 3 },
      { kind: 'Option.None', value: null },
      ['Henry'],
      {
        kind: 'Option.Some',
        value: [
          { kind: 'Option.None', value: null },
          { kind: 'Option.Some', value: 4 },
        ],
      },
    ],
};
