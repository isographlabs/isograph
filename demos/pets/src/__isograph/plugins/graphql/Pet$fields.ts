import * as input from './input';
import * as store from './store';

export const Pet$age = /* @__PURE__ */ store.readScalar('Pet', 'age', [], store.value<number>);
export const Pet$allergies = /* @__PURE__ */ store.readScalar('Pet', 'allergies', [], /* @__PURE__ */ store.option(/* @__PURE__ */ store.list(store.value<string>)));
export const Pet$bestFriendRelationship = /* @__PURE__ */ store.readLink('Pet', 'bestFriendRelationship', [], /* @__PURE__ */ store.option(store.dataId));
export const Pet$checkIns = /* @__PURE__ */ store.readLinks('Pet', 'checkIns', [['limit', /* @__PURE__ */ input.option(input.value)], ['skip', input.value]], store.record<import('../../types').CheckIn>);
export const Pet$clinic = /* @__PURE__ */ store.readLink('Pet', 'clinic', [], /* @__PURE__ */ store.option(store.record<import('../../types').Clinic>));
export const Pet$favoritePhrase = /* @__PURE__ */ store.readScalar('Pet', 'favoritePhrase', [], /* @__PURE__ */ store.option(store.value<string>));
export const Pet$insuranceQuote = /* @__PURE__ */ store.readLink('Pet', 'insuranceQuote', [], /* @__PURE__ */ store.option(store.dataId));
export const Pet$name = /* @__PURE__ */ store.readScalar('Pet', 'name', [], store.value<string>);
export const Pet$nickname = /* @__PURE__ */ store.readScalar('Pet', 'nickname', [], /* @__PURE__ */ store.option(store.value<string>));
export const Pet$nicknames = /* @__PURE__ */ store.readScalar('Pet', 'nicknames', [], /* @__PURE__ */ store.list(store.value<string>));
export const Pet$owners = /* @__PURE__ */ store.readLinks('Pet', 'owners', [], store.record<import('../../types').Person>);
export const Pet$potentialBestFriends = /* @__PURE__ */ store.readLinks('Pet', 'potentialBestFriends', [], store.record<import('../../types').Pet>);
export const Pet$species = /* @__PURE__ */ store.readScalar('Pet', 'species', [], /* @__PURE__ */ store.enumValue<import('../../types').Species>('Species'));
export const Pet$stats = /* @__PURE__ */ store.readLink('Pet', 'stats', [], /* @__PURE__ */ store.option(store.dataId));
export const Pet$tagline = /* @__PURE__ */ store.readScalar('Pet', 'tagline', [], store.value<string>);
export const Pet$weightHistory = /* @__PURE__ */ store.readScalar('Pet', 'weightHistory', [], /* @__PURE__ */ store.option(/* @__PURE__ */ store.list(/* @__PURE__ */ store.option(store.value<number>))));
