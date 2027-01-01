// Each selection has a mistake, and each has the error that it would have with
// a literal.
export const Page = iso(`
  field Root.Page(text: String) => {
    pet { missing, nam }
    a: pet("p1") { name }
    b: find { name }
    c: find("p1") { name }
    d: find(PetId(3)) { name }
    e: find(text) { name }
    f: find(PetId("p1"), 3) { name }
    text { name }
    g: feel(Mood.Sad)
    h: feel(Mood.Hungry)
    i: feel(Mood.Happy(3))
    j: filter(Filter { name: "a" })
    k: filter(Filter { name: "a", age: 3, size: 3 })
    match mood { Happy => {} }
    mood2: match mood { Happy => {}, Hungry => {}, Sad => {} }
    pet
    pet { name }
    l: get<Missing>(3)
    m: cached(3)
    edge { onEdge }
  }
`)(read);
export const onMissing = iso(`field Pet.onMissing(id: Petid, edge: Edge, two: Edge<Pet, Pet>)`)(read);
iso(`fn() => Page`);
iso(`fn() => missing`);
