// The braces after `pet(id)` of `Page` are on `Pet`, because the types in front
// remove every layer of its type. In `PageWithWhen`, the `Async` stays. The
// value of `pet` still has each layer that is removed.
export const Page = iso(`
  field Root.Page(id: String) => Cell* Async* Result* Option* {
    pet(id) {
      name
    }
  }
`)(({ data }) => data);

export const PageWithWhen = iso(`
  field Root.PageWithWhen(id: String) => Cell* Result* Option* {
    pet(id) {
      when Ready {
        name
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
iso(`fn(id: String) => PageWithWhen(id)`);
