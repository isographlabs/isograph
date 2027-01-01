// The page selects no field of the schema, so the `fn` sends no request.
export const title = iso(`
  field Root.title
`)(() => 'Pets');

export const Page = iso(`
  field Root.Page => {
    title
  }
`)(({ data }) => data);

iso(`fn() => Page`);
