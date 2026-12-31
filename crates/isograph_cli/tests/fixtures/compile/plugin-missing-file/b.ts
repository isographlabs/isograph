iso(`struct Toy { name: String }`);
export const toy = iso(`field Root.toy to Toy`)(read);
