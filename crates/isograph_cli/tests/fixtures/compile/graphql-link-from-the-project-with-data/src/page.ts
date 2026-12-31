// `again` is a linked client field that leads back to the pet that it is on.
// The query of the page has the `name`, which `again` selects for its function.
// `again` sends a query of its own for the `age` of the pet that it leads to.
import { applyDirectly } from '@isograph/runtime';

export const again = iso(`
  field Pet.again to Pet {
    name
  }
`)(({ self }) => applyDirectly({ id: self }));

export const Page = iso(`
  field Root.Page {
    pets {
      age
      again {
        id
        age
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
