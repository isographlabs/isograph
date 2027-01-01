// Each kind of a parameter gets a written value, and a parameter of the page
// where that is possible.
export const Page = iso(`
  field Root.Page(id: PetId, filter: Filter, names: Array<String>, size: Size, unit: Unit) => {
    a: text("Mimi")
    b: number(3)
    c: number(-1.5)
    d: boolean(true)
    e: wrapper(id)
    f: wrapper(PetId("p1"))
    g: record(filter)
    h: record(Filter { name: Option.Some("Mimi"), size: Size.Small, tags: ["a", "b"] })
    i: list(names)
    j: list(["Mimi", "Kiki"])
    k: maybe(Option.None)
    l: maybe(Option.Some(id))
    m: variant(size)
    n: variant(Size.Large(3))
    o: unit(unit)
    p: several("Mimi", 3, id)
    q: several("Mimi", 3, id)
    none
  }
`)(read);
iso(`
  fn(id: PetId, filter: Filter, names: Array<String>, size: Size, unit: Unit) => Page(
    id, filter, names, size, unit
  )
`);
