// The page shows a list in each form: the list or its items can be `null`, or
// the items are lists.
export const Page = iso(`
  field Root.Page => {
    names
    ids
    floats
    booleans
    noNames
    itemsOrNull
    someList
    noList
    someListOfItemsOrNull
    noListOfItemsOrNull
    lists
    listsOrNull
  }
`)(({ data }) => data);

iso(`fn() => Page`);
