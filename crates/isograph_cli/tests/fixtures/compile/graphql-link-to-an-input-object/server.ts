const pets = [
  { __typename: 'Pet', id: '1', name: 'Makayla', age: 11 },
  { __typename: 'Pet', id: '2', name: 'Mimi', age: 7 },
];

export const rootValue = {
  node: ({ id }: { id: string }) => pets.find((pet) => pet.id === id),
};

export const args = { 'fn() => Page': [] };
