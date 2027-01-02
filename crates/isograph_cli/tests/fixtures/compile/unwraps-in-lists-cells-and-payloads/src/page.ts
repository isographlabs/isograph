// Each page has one mistake in an item of a list, in a payload, in an arm `_`
// or in a nested `fn`.
iso(`struct Pet { id: String, name: Async<String>, mood: Cell<Async<String>> }`);
iso(`struct Kennel { pets: Array<Pet>, cells: Array<Cell<Pet>>, results: Array<Result<Pet>> }`);
iso(`enum Home { Outside, Inside(Cell<Async<Pet>>) }`);
iso(`enum Visit { Nobody, Guest(Result<Pet>) }`);
export const pets = iso(`field Root.pets to Array<Pet>`)(() => null);
export const kennel = iso(`field Root.kennel to Kennel`)(() => null);
export const home = iso(`field Root.home to Home`)(() => null);
export const visit = iso(`field Root.visit to Visit`)(() => null);
export const maybe = iso(`field Root.maybe to Option<Cell<Pet>>`)(() => null);
export const twice = iso(`field Root.twice to Option<Result<Pet>>`)(() => null);
export const slow = iso(`field<T> T.slow to Async<T>`)(() => null);
export const size = iso(`field<T> Array<T>.size to Number`)(() => null);

export const fieldOfTheList = iso(`field Root.fieldOfTheList => { pets { size } }`)(() => null);
export const fieldOfTheListOfAMember = iso(`field Root.fieldOfTheListOfAMember => { kennel { pets { size } } }`)(() => null);
export const cellInAnItem = iso(`field Root.cellInAnItem => { kennel { cells { id } } }`)(() => null);
export const nameBeforeAnUndefinedField = iso(`field Root.nameBeforeAnUndefinedField => { pets { *x age } }`)(() => null);

export const whenOnARemovedLayerOfAnItem = iso(`field Root.whenOnARemovedLayerOfAnItem => Result* { kennel { results { when Ok { id } } } }`)(() => null);
export const whenOnARemovedLayerOfAPayload = iso(`field Root.whenOnARemovedLayerOfAPayload => Result* { visit { when Guest { when Ok { id } } } }`)(() => null);

export const entryInAnItem = iso(`field Root.entryInAnItem => Result(*catch) { pets { *catch name } }`)(() => null);
export const entryInAPayload = iso(`field Root.entryInAPayload => Cell* Async* { home { when Inside { *_ id } } }`)(() => null);
export const entryInTheOtherArms = iso(`field Root.entryInTheOtherArms => Result(*catch) { match home { Outside => {}, _ => { *catch slow } } }`)(() => null);
export const entryForTheCellOfAnItem = iso(`field Root.entryForTheCellOfAnItem => { kennel { Cell* cells { Cell(*live) *live *_ slow } } }`)(() => null);

export const cellAfterTheTypeInAnItem = iso(`field Root.cellAfterTheTypeInAnItem => Async* Cell* { pets { mood } }`)(() => null);
export const cellOfAnItemAfterTheType = iso(`field Root.cellOfAnItemAfterTheType => Async* Cell* { kennel { cells { name } } }`)(() => null);
export const cellAfterTheTypeInAPayload = iso(`field Root.cellAfterTheTypeInAPayload => Async* Cell* { home { when Inside { id } } }`)(() => null);
export const cellOfAPayloadAfterTheType = iso(`field Root.cellOfAPayloadAfterTheType => Async* Cell* { match maybe { None => {}, Some => { slow } } }`)(() => null);
export const cellOfTheOtherArmsAfterTheType = iso(`field Root.cellOfTheOtherArmsAfterTheType => Async* Cell* { match maybe { None => {}, _ => { slow } } }`)(() => null);
export const starInsideTheCellOfAPayload = iso(`field Root.starInsideTheCellOfAPayload => { match home { Outside => {}, Inside => { Async* slow } } }`)(() => null);
export const starInsideTheCellOfTheOtherArms = iso(`field Root.starInsideTheCellOfTheOtherArms => { match home { Outside => {}, _ => { Async* slow } } }`)(() => null);

export const starOutsideOfTheNestedFn = iso(`field Root.starOutsideOfTheNestedFn => Result* { twice { load: fn() => { when Some { id } } } }`)(() => null);
export const cellOutsideOfTheNestedFn = iso(`field Root.cellOutsideOfTheNestedFn => Cell* { maybe { load: fn() => { when Some { id } } } }`)(() => null);
export const cellOfAnOwnPayloadOutsideOfTheNestedFn = iso(`field Root.cellOfAnOwnPayloadOutsideOfTheNestedFn => Cell* { home { load: fn() => { when Inside { id } } } }`)(() => null);
export const nameOutsideOfTheNestedFn = iso(`field Root.nameOutsideOfTheNestedFn => Cell(*a) { *a *_ maybe { load: fn() => Cell(*b) { when Some { id } } } }`)(() => null);
