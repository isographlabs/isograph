import * as store from './store';

export const Pet$age = store.readScalar('Pet', 'age', store.value<number>);
export const Pet$allergies = store.readScalar('Pet', 'allergies', store.option(store.list(store.value<string>)));
export const Pet$checkIns = store.readLinks('Pet', 'checkIns', store.record<import('../../types').CheckIn>);
export const Pet$clinic = store.readLink('Pet', 'clinic', store.option(store.record<import('../../types').Clinic>));
export const Pet$favoritePhrase = store.readScalar('Pet', 'favoritePhrase', store.option(store.value<string>));
export const Pet$name = store.readScalar('Pet', 'name', store.value<string>);
export const Pet$nickname = store.readScalar('Pet', 'nickname', store.option(store.value<string>));
export const Pet$nicknames = store.readScalar('Pet', 'nicknames', store.list(store.value<string>));
export const Pet$owners = store.readLinks('Pet', 'owners', store.record<import('../../types').Person>);
export const Pet$potentialBestFriends = store.readLinks('Pet', 'potentialBestFriends', store.record<import('../../types').Pet>);
export const Pet$tagline = store.readScalar('Pet', 'tagline', store.value<string>);
export const Pet$weightHistory = store.readScalar('Pet', 'weightHistory', store.option(store.list(store.option(store.value<number>))));
