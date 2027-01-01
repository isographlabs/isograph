// The plugin has fields on types of the project and on built-in types, and the
// project has fields on the types of the plugin.
iso(`struct Owner { id: String @id, name: String }`);
iso(`enum Plan { Free, Paid(Number) }`);
iso(`struct Edge<T> { node: T }`);
iso(`struct OwnerId(String)`);
export const owner = iso(`field Root.owner to Owner`)(read);
export const plan = iso(`field Root.plan(id: OwnerId) to Plan`)(read);
export const edge = iso(`field Root.edge to Edge<Pet>`)(read);
export const petOf = iso(`field Owner.petOf(kind: Kind) to Pet`)(read);
export const card = iso(`field Pet.card => { name, phone }`)(read);
export const kindText = iso(`field Kind.kindText`)(read);
export const maybePet = iso(`field Option<Pet>.maybePet`)(read);
export const Page = iso(`
  field Root.Page => {
    owner {
      initials
      pets { size }
      petOf(Kind.Cat) { card }
    }
    plan(OwnerId("o1")) { price }
    edge { node { card }, first { name } }
    count { double, digits }
    maybe { maybePet, orDefault { name } }
    many { size, longest { card } }
  }
`)(read);
iso(`fn() => Page`);
