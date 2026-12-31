// `favoritePet` is a field of the project and not of the schema. `Pet` does not
// implement `Node`, so no query can ask for the `name` of its pet.
import { applyDirectly } from '@isograph/runtime';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: '1' }));

export const Page = iso(`
  field Root.Page {
    favoritePet {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
