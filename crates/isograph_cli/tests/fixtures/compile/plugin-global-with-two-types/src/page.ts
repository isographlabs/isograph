// The plugin needs `store: String`.
export const Page = iso(`field Root.Page(store: Number @global)`)(read);
iso(`fn() => Page`);
