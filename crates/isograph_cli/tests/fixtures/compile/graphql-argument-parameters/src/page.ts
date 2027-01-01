// The server returns the JSON of each argument. The arguments are parameters of
// the `fn`, also inside of a list and of an `Option`.
export const Page = iso(`
  field Root.Page(
    string: String
    number: Number
    boolean: Boolean
    someNumber: Option<Number>
    noNumber: Option<Number>
    strings: Array<String>
    someList: Option<Array<Option<Number>>>
  ) => {
    string(string)
    anId(string)
    int(number)
    float(number)
    boolean(boolean)
    intOrNull(someNumber)
    noInt: intOrNull(noNumber)
    floatOrNull(someNumber)
    strings(strings)
    listOfIntsOrNull(someList)
    nested(Option.Some([Option.None, Option.Some([noNumber])]))
    inAList: strings([string, "Mimi"])
    inAnOption: stringOrNull(Option.Some(string))
    inBoth: listOfIntsOrNull(Option.Some([someNumber, Option.Some(number)]))
    pair(string, "Mimi")
  }
`)(({ data }) => data);

iso(`fn(string: String, number: Number, boolean: Boolean, someNumber: Option<Number>, noNumber: Option<Number>, strings: Array<String>, someList: Option<Array<Option<Number>>>) => Page(string, number, boolean, someNumber, noNumber, strings, someList)`);
