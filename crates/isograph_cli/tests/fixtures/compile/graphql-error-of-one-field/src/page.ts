export const Page = iso(`
  field Root.Page => Cell* {
    count
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          name
          quote
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
