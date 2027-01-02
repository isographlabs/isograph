// `loadMore` exists after a call of `load`. Its query has only the `age`,
// because `load` has the `name` already.
export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
      load: fn() => {
        name
        loadMore: fn() => {
          name
          age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
