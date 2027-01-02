// The nested `fn` is on `Root`, which the page reaches from a pet. Its query
// has the fields of the query type, and does not need `node(id)`.
import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));

export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
      root {
        load: fn() => count
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
