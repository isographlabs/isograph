import * as input from './input';
import * as read from './read';
import type { ArgumentName, FieldName, TypeName } from './store';

export const Pet$activities = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'activities' as FieldName, [], /* @__PURE__ */ read.variant<import('../../types').Activity>([
  ['CheckIn' as TypeName, 'Activity.CheckIn', read.record<import('../../types').CheckIn>],
  ['VetVisit' as TypeName, 'Activity.VetVisit', read.record<import('../../types').VetVisit>],
]), /* @__PURE__ */ read.listOf(read.item));
export const Pet$age = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'age' as FieldName, [], read.value<number>);
export const Pet$allergies = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'allergies' as FieldName, [], /* @__PURE__ */ read.option(/* @__PURE__ */ read.list(read.value<string>)));
export const Pet$bestFriendRelationship = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'bestFriendRelationship' as FieldName, [], /* @__PURE__ */ read.option(read.dataId), read.item);
export const Pet$checkIns = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'checkIns' as FieldName, [['limit' as ArgumentName, /* @__PURE__ */ input.option(input.value)], ['skip' as ArgumentName, input.value]], read.record<import('../../types').CheckIn>, /* @__PURE__ */ read.listOf(read.item));
export const Pet$clinic = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'clinic' as FieldName, [], /* @__PURE__ */ read.option(read.record<import('../../types').Clinic>), read.item);
export const Pet$favoritePhrase = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'favoritePhrase' as FieldName, [], /* @__PURE__ */ read.option(read.value<string>));
export const Pet$insuranceQuote = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'insuranceQuote' as FieldName, [], /* @__PURE__ */ read.option(read.dataId), read.item);
export const Pet$name = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'name' as FieldName, [], read.value<string>);
export const Pet$nickname = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'nickname' as FieldName, [], /* @__PURE__ */ read.option(read.value<string>));
export const Pet$nicknames = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'nicknames' as FieldName, [], /* @__PURE__ */ read.list(read.value<string>));
export const Pet$owners = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'owners' as FieldName, [], read.record<import('../../types').Person>, /* @__PURE__ */ read.listOf(read.item));
export const Pet$potentialBestFriends = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'potentialBestFriends' as FieldName, [], read.record<import('../../types').Pet>, /* @__PURE__ */ read.listOf(read.item));
export const Pet$species = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'species' as FieldName, [], /* @__PURE__ */ read.enumValue<import('../../types').Species>('Species' as TypeName));
export const Pet$stats = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'stats' as FieldName, [], /* @__PURE__ */ read.option(read.dataId), read.item);
export const Pet$tagline = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'tagline' as FieldName, [], read.value<string>);
export const Pet$vetVisits = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Pet' as TypeName), 'vetVisits' as FieldName, [], read.record<import('../../types').VetVisit>, /* @__PURE__ */ read.optionOf(/* @__PURE__ */ read.listOf(read.item)));
export const Pet$weightHistory = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Pet' as TypeName), 'weightHistory' as FieldName, [], /* @__PURE__ */ read.option(/* @__PURE__ */ read.list(/* @__PURE__ */ read.option(read.value<number>))));
