// Each declaration has a name that the schema or the plugin has already.
export const viewer = iso(`
  field Root.viewer
`)(() => null);

export const Viewer = iso(`
  field Root.Viewer
`)(() => null);

export const id = iso(`
  field Pet.id
`)(() => null);

export const name = iso(`
  field Pet.name
`)(() => null);

iso(`
  struct Pet {
    age: Number
  }
`);

iso(`
  struct PET {
    age: Number
  }
`);

export const GraphQLStore = iso(`
  entity GraphQLStore
`)<string>();
