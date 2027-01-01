// `generated-files.expected` has the files of each type in `entity_names`, and
// of each field that a literal selects. `sound` is in no plan.
export const Page = iso(`field Root.Page => { pet { name } }`)(read);
export const Card = iso(`field Pet.Card => { sound }`)(read);
iso(`fn() => Page`);
