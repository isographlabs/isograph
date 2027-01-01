// A field on one instance of a type with a type parameter.
export const Page = iso(`
  field Root.Page => {
    pet { onOption }
    pets { onArray }
    edge { onEdge }
  }
`)(read);
iso(`fn() => Page`);
