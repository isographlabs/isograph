export const Page = iso(`
  field Root.Page => {
    pet {
      match friend {
        Some => { name }
        None => {}
      }
      litter { friends { name, litter { friends { name } } } }
      match tree {
        Leaf => {}
        Branch => { left { depth }, right { depth } }
      }
    }
  }
`)(read);
export const Card = iso(`field Pet.Card => { name, friend { when Some { Card } } }`)(read);
iso(`fn() => Page`);
