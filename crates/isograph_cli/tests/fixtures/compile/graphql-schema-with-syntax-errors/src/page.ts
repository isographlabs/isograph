// Each definition with a mistake has an error. The page can select what the
// other definitions have, and a selection of a type with a mistake is an error
// too.
export const Page = iso(`
  field Root.Page => {
    count
    pet
  }
`)(({ data }) => data);

iso(`fn() => Page`);
