const makayla = { __typename: 'Pet', id: '1', name: 'Makayla', age: 11 };

export const rootValue = { pet: () => makayla };

export const args = { 'fn(id: String) => Page(id)': ['1'] };
