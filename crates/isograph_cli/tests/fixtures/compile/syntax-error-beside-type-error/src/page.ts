export const card = iso(`field Root.card to Card`)(() => null);
export const page = iso(`field Root.page => { card { size, missing } }`)(() => null);
