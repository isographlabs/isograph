// A literal can use names that the lists do not have.
export const Page = iso(`field Root.Page => { pet { name, mood }, pet2: pet { sound } }`)(read);
iso(`fn() => Page`);
