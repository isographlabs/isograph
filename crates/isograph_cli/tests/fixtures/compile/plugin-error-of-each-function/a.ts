// error Toy: The type Toy is not supported.
// error without location Food: The type Food is not supported.
// error Root.pet: The field Root.pet is not supported.
// error without location Root.toy: The field Root.toy is not supported.
// error field_names Mood: The fields of Mood are not known.
// error errors: The first line is wrong.
// error errors: The second line is wrong.
iso(`struct Pet { name: String }`);
iso(`enum Mood { Happy }`);
export const fine = iso(`field Root.fine`)(read);
