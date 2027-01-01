export const Page = iso(`
  field Root.Page => {
    match mood {
      Happy => {}
      Hungry => { name }
      With => match {
        Some => { name }
        None => {}
      }
      Among => { count }
      Sleepy => match {
        Little => {}
        Very => {}
      }
      Called => {}
    }
    one: mood {
      text
      when Hungry { name }
      when Happy {}
    }
    a: show(Mood.Happy)
    b: show(Mood.Hungry(Food { name: "hay" }))
    c: show(Mood.With(Option.Some(Food { name: "hay" })))
    d: show(Mood.With(Option.None))
    e: show(Mood.Among([]))
    f: show(Mood.Sleepy(Degree.Very))
    g: show(Mood.Called(Name("Henry")))
  }
`)(read);
iso(`fn() => Page`);
