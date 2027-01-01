// `favoritePet` is a linked client field. A call of `load` sends a query for
// the fields of its pet with `node(id)`.
import { applyDirectly } from '@isograph/runtime';

export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: '1' }));

export const Page = iso(`
  field Root.Page => {
    favoritePet {
      id
      load: fn() => {
        name
        age
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
