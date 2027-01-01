// No record has both of the fields with one name, so there is no error.
iso(`struct Edge<T> { node: T }`);
export const label = iso(`field Edge<String>.label`)(read);
export const Page = iso(`
  field Root.Page => {
    pets { label }
    names { label }
  }
`)(read);
iso(`fn() => Page`);
