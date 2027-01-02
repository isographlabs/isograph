const echo = ({ value }: { readonly value?: unknown }) =>
  JSON.stringify(value) ?? 'omitted';

export const rootValue = {
  filter: echo,
  filterOrNull: echo,
  filterOrDefault: echo,
  filters: echo,
};

const some = (value: unknown) => ({ kind: 'Option.Some', value });
const none = { kind: 'Option.None', value: null };
const everyPet = {
  clinic: none,
  minimumAge: 0,
  name: none,
  or: none,
  species: none,
};
// Its members have another order than those of the literal on the page.
const filter = {
  species: some([some({ kind: 'Species.DOG', value: null }), none]),
  or: some([none, some(everyPet)]),
  name: none,
  minimumAge: 8,
  clinic: some({ patient: some(everyPet), city: some('Dreamland') }),
};

export const args = {
  'fn(filter: PetFilter, age: Number, noName: Option<String>, noFilter: Option<PetFilter>) => Page(filter, age, noName, noFilter)':
    [filter, 4, none, none],
};
