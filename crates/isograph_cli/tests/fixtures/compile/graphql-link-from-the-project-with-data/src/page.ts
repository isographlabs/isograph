// `again` is a linked client field that leads back to the pet that it is on.
// The query has the `name`, which `again` selects for its function. The page
// has the `age` under `again`, because it also selects the `age` on the pet
// itself.
import { applyDirectly } from '@isograph/runtime';

export const again = iso(`
  field Pet.again to Pet => {
    name
  }
`)(({ self }) => applyDirectly({ id: self }));

export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
      age
      again {
        id
        age
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
