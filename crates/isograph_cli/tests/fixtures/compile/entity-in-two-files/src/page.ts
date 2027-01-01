export const user = iso(`field Root.user to User`)(() => null);
export const page = iso(`field Root.page => { user { name } }`)(() => null);
