// `load` selects nothing on `Advertisement`, but the object can be one.
export const Page = iso(`
  field Root.Page {
    search {
      load: fn() => {
        when Pet {
          name
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
