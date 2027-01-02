const echo = ({ value }: { readonly value?: unknown }) =>
  JSON.stringify(value) ?? 'omitted';

export const rootValue = {
  species: echo,
  speciesOrNull: echo,
  speciesOrCat: echo,
  speciesList: echo,
};

const dog = { kind: 'Species.DOG', value: null };
const none = { kind: 'Option.None', value: null };

export const args = {
  'fn(dog: Species, none: Option<Species>, list: Array<Option<Species>>) => Page(dog, none, list)':
    [dog, none, [{ kind: 'Option.Some', value: dog }, none]],
};
