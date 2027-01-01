// `root` is a linked client field that leads back to `Root`. A call of `load`
// sends a query for the `age` of the pet, and one for the `count`.
import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));

export const Page = iso(`
  field Root.Page => {
    pets {
      load: fn() => {
        age
        root {
          count
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
