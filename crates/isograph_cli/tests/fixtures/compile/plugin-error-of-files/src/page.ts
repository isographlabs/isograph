// If a plugin does not accept its value in the config, the compiler reads no
// source file, so the error in this literal does not appear.
export const Page = iso(`field Root.Page => { toy { name, wrong }, pet { name } }`)(read);
iso(`fn() => Page`);
