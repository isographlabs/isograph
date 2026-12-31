// The pet and the clinic have the same ID. The store keeps their names apart.
export const Page = iso(`
  field Root.Page {
    pet {
      id
      name
    }
    clinic {
      id
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
