const user = { __typename: 'User', id: '1', login: 'a', name: null };

export const rootValue = { viewer: user, node: user };

export const args = { 'fn() => Page': [], 'fn() => NodePage': [] };
