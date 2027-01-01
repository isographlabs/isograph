// The names of these fields and arguments have a meaning in iso, in TypeScript
// or in the code of the plugin.
export const Page = iso(`
  field Root.Page => Cell* {
    fn
    match
    when
    field
    default
    class
    constructor
    kind
    value
    result
    self
    variables(1, 2)
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          constructor
          value
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
