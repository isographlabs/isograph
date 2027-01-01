// `favoritePet` is a linked client field. It sends a query for its pet, also if
// the query of `pets` has the same pet.
import { applyDirectly } from '@isograph/runtime';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: '1' }));

export const Page = iso(`
  field Root.Page {
    favoritePet {
      name
    }
    pets {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
