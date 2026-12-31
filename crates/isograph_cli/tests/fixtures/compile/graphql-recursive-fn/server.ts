const kiki = { __typename: 'Pet', id: '3', name: 'Kiki', friend: null };
const mimi = { __typename: 'Pet', id: '2', name: 'Mimi', friend: kiki };
const makayla = { __typename: 'Pet', id: '1', name: 'Makayla', friend: mimi };

export const rootValue = {
  node: ({ id }: { id: string }) =>
    [makayla, mimi, kiki].find((pet) => pet.id === id),
  pet: makayla,
};

export const args = { 'fn() => Page': [] };
