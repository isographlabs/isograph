const makayla = {
  __typename: 'Pet',
  id: '1',
  name: 'Makayla',
  age: 11,
  owner: { id: '1', phone: '555 0100' },
};

export const rootValue = { version: 2, node: makayla, pet: makayla };

export const args = { 'fn() => Page': [] };
