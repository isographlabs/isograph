// `root` is a linked client field that leads back to `Root`. The query of the
// page has the fields of `Root` that the page selects there.
import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));

export const Page = iso(`
  field Root.Page {
    pets {
      name
      root {
        count
        pet("2") {
          when Some {
            age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
