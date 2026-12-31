// The query type has an `id`, and each link to it still leads to `__ROOT`, so
// `query` has the fields of `Root`.
export const Page = iso(`
  field Root.Page {
    id
    version
    query {
      id
      version
      query {
        version
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
