// `favoritePet` is a field of the project and not of the schema. The page shows
// the `name` of its pet, and a query asks for it.
import { applyDirectly } from '@isograph/runtime';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: '1' }));

export const Page = iso(`
  field Root.Page => {
    favoritePet {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
