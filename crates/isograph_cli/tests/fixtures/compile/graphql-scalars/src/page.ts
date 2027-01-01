// The page shows a field of each built-in scalar: one that cannot be `null`,
// one that can and has a value, and one that is `null`.
export const Page = iso(`
  field Root.Page => {
    string
    anId
    int
    float
    boolean
    someString
    someId
    someInt
    someFloat
    someBoolean
    noString
    noId
    noInt
    noFloat
    noBoolean
  }
`)(({ data }) => data);

iso(`fn() => Page`);
