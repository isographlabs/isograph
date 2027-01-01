iso(`struct Pet { name: String }`);
iso(`enum Stay { AtHome }`);
export const pet = iso(`field Root.pet to Pet`)(() => null);

export const builtInTypes = iso(`field Root.builtInTypes => Cell* Async(*await) Result* Option(*nonNull) { pet { name } }`)(() => null);
export const undefinedType = iso(`field Root.undefinedType => Foo* { pet { name } }`)(() => null);
export const undefinedTypeWithName = iso(`field Root.undefinedTypeWithName => Foo(*foo) { pet { name } }`)(() => null);
export const enumOfTheProject = iso(`field Root.enumOfTheProject => Stay* { pet { name } }`)(() => null);
export const structOfTheProject = iso(`field Root.structOfTheProject => Pet* { pet { name } }`)(() => null);
export const otherBuiltInType = iso(`field Root.otherBuiltInType => Array* { pet { name } }`)(() => null);
export const afterAnAlias = iso(`field Root.afterAnAlias => { details: Foo* { pet { name } } }`)(() => null);
export const afterANestedFn = iso(`field Root.afterANestedFn => { load: fn() => Stay* { pet { name } } }`)(() => null);
export const twoNames = iso(`field Root.twoNames => Async(*await, *now) { pet { name } }`)(() => null);
export const sameNameTwice = iso(`field Root.sameNameTwice => Async(*x) Result(*x) { pet { name } }`)(() => null);
export const underscoreAsName = iso(`field Root.underscoreAsName => Async(*_) Result(*_) { pet { name } }`)(() => null);
