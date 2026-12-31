export const rootValue = {
  __typename: 'Query',
  id: 'query',
  node: () => rootValue,
  query: () => rootValue,
  count: 2,
};

export const args = { 'fn() => Page': [] };
