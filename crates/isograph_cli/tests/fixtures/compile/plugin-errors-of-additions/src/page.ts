// The plugin does not see the entrypoint with an error in a literal, so only
// that error appears.
export const Page = iso(`field Root.Page { clock }`)(read);
export const Wrong = iso(`field Root.Wrong { clock, missing }`)(read);
iso(`fn() => Page`);
iso(`fn() => clock`);
iso(`fn() => { clock }`);
iso(`fn() => Wrong`);
