import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field Pet.root to Root
`)(() => applyDirectly(null));

export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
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
