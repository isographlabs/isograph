// The server returns the JSON of each argument. The arguments are values in the
// literal, with each type that the plugin supports.
export const Page = iso(`
  field Root.Page => {
    string("Makayla")
    empty: string("")
    escaped: string("\"Kiki\"")
    dash: string("pet-1")
    escapeSequence: string("pet_2d1")
    delimiter: string("pet____value___s_1")
    aliasCollision: string____value___s_pet_2d1
    anId("1")
    int(-2)
    float(4.5)
    boolean(false)
    stringOrNull(Option.Some("Makayla"))
    noString: stringOrNull(Option.None)
    idOrNull(Option.Some("1"))
    noId: idOrNull(Option.None)
    intOrNull(Option.Some(0))
    noInt: intOrNull(Option.None)
    floatOrNull(Option.Some(4.5))
    noFloat: floatOrNull(Option.None)
    booleanOrNull(Option.Some(false))
    noBoolean: booleanOrNull(Option.None)
    strings(["Makayla", "Mimi"])
    commaInString: strings(["Makayla,Mimi"])
    noStrings: strings([])
    ids(["1", "2"])
    floats([0.5, 1])
    booleans([true, false])
    intsOrNull([Option.Some(1), Option.None])
    listOrNull(Option.Some(["Makayla"]))
    noList: listOrNull(Option.None)
    listOfIntsOrNull(Option.Some([Option.Some(1), Option.None]))
    lists([[1, 2], []])
    nested(Option.Some([Option.None, Option.Some([Option.None])]))
  }
`)(({ data }) => data);

iso(`fn() => Page`);
