// `field_names` has a field that `field` does not define.
export const Page = iso(`field Root.Page => { pet { name } }`)(read);
iso(`fn() => Page`);
