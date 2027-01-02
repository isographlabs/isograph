const makayla = {
  __typename: 'Pet',
  id: '1',
  name: 'Makayla',
  age: 11,
  query: { version: 3 },
};

export const rootValue = {
  node: makayla,
  pet: makayla,
  version: 3,
  count: 6,
};

export const args = { 'fn() => Page': [] };
