export const Page = iso(`
  field Root.Page => {
    nothing
    text
    pet { name }
    maybe
    several { name }
    list { copy { copies } }
    lists
    maybeList
    maybeOf: match maybe {
      Some => { name }
      None => {}
    }
    match result {
      Ok => { name }
      Err => {}
    }
    match mood {
      Happy => {}
      Hungry => {}
    }
    edge { node { name } }
    pair { copy { name } }
    whole: list
  }
`)(read);
export const Twice = iso(`field Pet.Twice => { copy { copy { name } }, copies { copy } }`)(read);
iso(`fn() => Page`);
