const user = { __typename: 'User', id: '1', name: 'A. B.' };
const node = ({ id }: { id: string }) => {
  if (id === '1') return user;
  if (id === '2') return rootValue;
  throw new Error(`No object has the ID ${id}.`);
};

export const rootValue: unknown = {
  __typename: 'Query',
  id: '2',
  version: '1.0',
  node,
};

export const args = { 'fn() => Page': [] };
