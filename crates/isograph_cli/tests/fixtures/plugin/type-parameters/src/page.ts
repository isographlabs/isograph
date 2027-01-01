export const Page = iso(`
  field Root.Page => {
    edges {
      node { name }
      match next {
        Some => { node { name }, label }
        None => {}
      }
      all { name }
      label
    }
    numbers { node }
    match reply {
      Yes => { name }
      No => {}
      Both => { left { name }, right }
    }
    a: send(Reply<String, Number>.Yes("yes"))
    b: send(Reply.No(3))
    c: send(Reply.Both(Pair { left: "yes", right: 3 }))
    d: wrap(Box("yes"))
  }
`)(read);
iso(`fn() => Page`);
