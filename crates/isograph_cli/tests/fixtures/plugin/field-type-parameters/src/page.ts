export const Page = iso(`
  field Root.Page => {
    pet {
      name
      a: get<String>("Mimi")
      b: get<Number>(3)
      c: get<Option<String>>(Option.Some("Mimi"))
      pair<Number>(3) { left { name }, right }
      both<Number, String>(3, "Mimi")
    }
    edge {
      with<String>("Mimi") { left { name }, right }
    }
  }
`)(read);
iso(`fn() => Page`);
