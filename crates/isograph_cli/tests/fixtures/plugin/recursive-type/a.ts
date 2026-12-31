iso(`struct Pet { name: String, friend: Option<Pet>, litter: Litter, tree: Tree }`);
iso(`struct Litter { friends: Array<Pet> }`);
iso(`enum Tree { Leaf, Branch(Fork) }`);
iso(`struct Fork { left: Tree, right: Tree }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const depth = iso(`field Tree.depth`)(read);
