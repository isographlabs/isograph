const pets = [
  { id: '1', species: 'CAT' },
  { id: '2', species: 'DOG' },
];

export const rootValue = {
  pets: ({ species }: { species?: ReadonlyArray<string> }) =>
    pets.filter((pet) => species == null || species.includes(pet.species)),
};

export const args = { 'fn() => Page': [] };
