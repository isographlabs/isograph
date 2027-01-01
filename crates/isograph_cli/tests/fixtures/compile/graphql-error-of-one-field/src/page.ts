// The server has an error for the `quote`, and the values of the other fields.
// The request fails as a whole, so each field of the page is an error.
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
