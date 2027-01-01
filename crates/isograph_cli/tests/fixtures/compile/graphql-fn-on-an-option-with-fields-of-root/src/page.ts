// Each nested `fn` is on an `Option`. A call sends one query. For `None`, the
// query has only the fields of `Root`.
import { applyDirectly } from '@isograph/runtime';

export const root = iso(`
  field<T> T.root to Root
`)(() => applyDirectly(null));

export const Loaders = iso(`
  field Option<Pet>.Loaders {
    loadRootBesideSome: fn() => {
      root {
        count
      }
      when Some {
        age
      }
    }
    loadRootInSome: fn() => when Some {
      age
      root {
        count
      }
    }
    loadWithArguments: fn() => {
      root {
        pet("2") {
          when Some {
            age
          }
        }
      }
      when Some {
        friends(1, 0) {
          age
        }
      }
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    some: pet("1") {
      Loaders
    }
    none: pet("9") {
      Loaders
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
