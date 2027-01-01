// `petsById` is `null` or has a `null` for each ID without a pet, so the page
// has `when Some` for each item. A list of friends is `null` or has only pets.
export const Page = iso(`
  field Root.Page(ids: Array<String>) {
    petsById(ids) {
      when Some {
        name
        friends {
          name
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(ids: Array<String>) => Page(ids)`);
