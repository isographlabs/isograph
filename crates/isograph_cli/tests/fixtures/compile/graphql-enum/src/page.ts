// The page asks for all dogs. The variant `Species.DOG` is `DOG` in the
// variables of the query, and `DOG` in the response is `Species.DOG` again.
export const Page = iso(`
  field Root.Page {
    pets(Option.Some([Species.DOG])) {
      species
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
