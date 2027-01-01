// The plugin `a` is still asked for everything, without a text of its file.
export const Page = iso(`field Root.Page => { toy { name, wrong } }`)(read);
iso(`fn() => Page`);
