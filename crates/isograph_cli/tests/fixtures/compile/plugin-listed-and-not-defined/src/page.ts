// `entity_names` has a type that `entity` does not define.
export const Page = iso(`field Root.Page => { pet { name } }`)(read);
iso(`fn() => Page`);
