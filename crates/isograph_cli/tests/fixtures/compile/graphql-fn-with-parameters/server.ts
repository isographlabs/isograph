const pets = [
  { __typename: 'Pet', id: '1', name: 'Makayla', age: 11 },
  { __typename: 'Pet', id: '2', name: 'Mimi', age: 7 },
].map((pet) => ({
  ...pet,
  friends: ({ first, skip }: { first: number; skip: number }) =>
    pets.filter(({ id }) => id !== pet.id).slice(skip, skip + first),
}));

const byId = ({ id }: { id: string }) => pets.find((pet) => pet.id === id);

export const rootValue = { node: byId, pet: byId, pets, count: 2 };

export const args = {
  'fn(id: String, skip: Number) => Page(id, skip)': ['1', 0],
  loadFriends: [1],
};
