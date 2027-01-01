const makayla = { __typename: 'Pet', id: '1', name: 'Makayla', age: 11 };

export const rootValue = {
  node: makayla,
  pet: makayla,
  root: () => rootValue,
  queries: [{ text: 'Makayla' }, { text: 'Mimi' }],
};

export const args = { 'fn() => Page': [] };
