const echo = ({ value }: { readonly value?: unknown }) =>
  JSON.stringify(value) ?? 'omitted';

export const rootValue = {
  string: echo,
  string____value___s_pet_2d1: 'schema field',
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
};

export const args = { 'fn() => Page': [] };
