export const title = iso(`field Root.title to String`)(() => 'Home');
export const page = iso(`field Root.page => { title }`)(({ data }) => data);
