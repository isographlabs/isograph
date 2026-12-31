// `one` and `two` share a field of the query. So do `other` and nothing else.
// `first` and `second` are two fields of the query, because the compiler does
// not know that their arguments are equal, but one value in the store.
export const Page = iso(`
  field Root.Page(a: String, b: String) {
    one: pet("1") {
      when Some {
        name
      }
    }
    two: pet("1") {
      when Some {
        age
      }
    }
    other: pet("2") {
      when Some {
        name
      }
    }
    first: pet(a) {
      when Some {
        name
      }
    }
    second: pet(b) {
      when Some {
        age
      }
    }
  }
`)(({ data }) => data);

iso(`fn(a: String, b: String) => Page(a, b)`);
