// Each selection on its own line has a mistake.
export const Page = iso(`
  field Root.Page => Cell* {
    pett
    __typename
    adopt
    count {
      id
    }
    one: pet
    two: pet("1", "2")
    three: pet(1)
    four: pet("1") {
      name
    }
    five: pets(2)
    six: pets(Option.Some("2"))
    seven: tags(["Makayla", 1])
    eight: match viewer {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          nam
        }
      }
    }
    nine: viewer {
      when Some {
        name
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
