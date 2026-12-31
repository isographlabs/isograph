// A call of `load` sends a query for the `age` of the pet, and another one for
// the `version`. `age` fails with the first one, and `version` with the second.
import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));

export const Page = iso(`
  field Root.Page(id: String) {
    pet(id) {
      load: fn() => {
        root {
          version
        }
        age
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
