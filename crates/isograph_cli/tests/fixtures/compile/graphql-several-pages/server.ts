const mimi = { __typename: 'Pet', id: '2', name: 'Mimi', age: 7, friend: null };
const makayla = {
  __typename: 'Pet',
  id: '1',
  name: 'Makayla',
  age: 11,
  friend: mimi,
};

const byId = ({ id }: { id: string }) =>
  [makayla, mimi].find((pet) => pet.id === id);

export const rootValue = { node: byId, pet: byId, pets: [makayla, mimi] };

export const args = {
  'fn() => HomePage': [],
  'fn() => AgePage': [],
  'fn(id: String) => PetPage(id)': ['1'],
};
