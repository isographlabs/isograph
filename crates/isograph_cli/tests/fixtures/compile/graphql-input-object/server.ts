const pets = [
  { id: '1', name: 'Makayla', species: 'DOG', age: 11 },
  { id: '2', name: 'Mimi', species: 'CAT', age: 7 },
];

type PetFilter = {
  species?: ReadonlyArray<string>;
  minimumAge: number;
  or?: ReadonlyArray<PetFilter>;
};

const matches = (
  pet: (typeof pets)[number],
  { species, minimumAge, or }: PetFilter,
): boolean =>
  ((species == null || species.includes(pet.species)) &&
    pet.age >= minimumAge) ||
  (or ?? []).some((filter) => matches(pet, filter));

export const rootValue = {
  pets: ({ filter }: { filter: PetFilter }) =>
    pets.filter((pet) => matches(pet, filter)),
};

export const args = { 'fn() => Page': [] };
