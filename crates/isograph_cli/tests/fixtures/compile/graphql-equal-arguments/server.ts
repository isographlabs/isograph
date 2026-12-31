const pets = [
  { id: '1', name: 'Makayla', age: 11 },
  { id: '2', name: 'Mimi', age: 7 },
  { id: '3', name: 'Henry', age: 4 },
];

export const rootValue = {
  pet: ({ id }: { id: string }) => pets.find((pet) => pet.id === id),
};

export const args = { 'fn(a: String, b: String) => Page(a, b)': ['3', '3'] };
