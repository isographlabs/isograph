// A mistake in a literal is shown at the literal, and one in a definition of a
// plugin at the plugin in the config. The page has the same errors.
export const Page = iso(`
  field Root.Page => {
    pet { name, missing }
    list { node }
    find("p1") { name }
  }
`)(read);
