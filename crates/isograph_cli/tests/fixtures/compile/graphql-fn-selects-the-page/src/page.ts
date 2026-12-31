// The top-level `fn` selects fields itself, and not one component.
export const PetCard = iso(`
  field Pet.PetCard {
    name
  }
`)(({ data }) => data);

iso(`fn(id: String) => { pet(id) { when Some { age, PetCard } }, count }`);

iso(`fn() => count`);
