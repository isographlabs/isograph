// The server has an error for the `quote`, and the values of the other fields.
// The request fails as a whole, so each field of the page throws.
export const Page = iso(`
  field Root.Page {
    count
    pet {
      name
      quote
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
