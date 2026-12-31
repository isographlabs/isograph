// The query type has no field `node`, so no query asks for the `age`.
export const Page = iso(`
  field Root.Page {
    pet {
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
