iso(`
  struct Pet @source("schema.graphql", Option.Some(SourcePosition { line: 1, column: 6 })) {
    name: String
    age: Number
  }
`);
iso(`enum Mood @source("schema.graphql", Option.None) { Happy }`);
export const pet = iso(`
  field Root.pet to Pet @source("schema.graphql", Option.Some(SourcePosition { line: 5, column: 3 }))
`)(read);
export const show = iso(`field Root.show(mood: Mood)`)(read);
