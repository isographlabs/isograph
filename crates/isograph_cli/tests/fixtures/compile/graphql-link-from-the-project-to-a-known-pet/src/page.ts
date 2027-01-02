// `favoritePet` is a linked client field. Its pet is also in `pets`, whose
// query has the `name`, so the page has the `name` of the favorite pet too.
import { applyDirectly } from '@isograph/runtime';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: '1' }));

export const Page = iso(`
  field Root.Page => {
    favoritePet {
      name
    }
    Cell* Result* Async* pets {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
