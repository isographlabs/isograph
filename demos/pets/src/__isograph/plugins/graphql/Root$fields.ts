import * as input from './input';
import * as read from './read';
import type { ArgumentName, FieldName, TypeName } from './store';

const PetFilter$convert: input.ConvertInput = /* @__PURE__ */ input.inputObject(() => [
  ['species', /* @__PURE__ */ input.option(/* @__PURE__ */ input.list(Species$convert))],
  ['minimumAge', input.value],
  ['hasBestFriend', /* @__PURE__ */ input.option(input.value)],
]);

const PetOrder$convert = /* @__PURE__ */ input.enumValue({
  'PetOrder.NAME': 'NAME',
  'PetOrder.AGE': 'AGE',
});

const Species$convert = /* @__PURE__ */ input.enumValue({
  'Species.CAT': 'CAT',
  'Species.DOG': 'DOG',
});

export const Root$newsfeed = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'newsfeed' as FieldName, [['first' as ArgumentName, input.value], ['after' as ArgumentName, /* @__PURE__ */ input.option(input.value)]], read.dataId, read.item);
export const Root$node = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'node' as FieldName, [['id' as ArgumentName, input.value]], /* @__PURE__ */ read.option(/* @__PURE__ */ read.variant<import('../../types').Node>([
  ['Advertisement' as TypeName, 'Node.Advertisement', read.record<import('../../types').Advertisement>],
  ['BlogPost' as TypeName, 'Node.BlogPost', read.record<import('../../types').BlogPost>],
  ['CheckIn' as TypeName, 'Node.CheckIn', read.record<import('../../types').CheckIn>],
  ['Clinic' as TypeName, 'Node.Clinic', read.record<import('../../types').Clinic>],
  ['Comment' as TypeName, 'Node.Comment', read.record<import('../../types').Comment>],
  ['Person' as TypeName, 'Node.Person', read.record<import('../../types').Person>],
  ['Pet' as TypeName, 'Node.Pet', read.record<import('../../types').Pet>],
  ['VetVisit' as TypeName, 'Node.VetVisit', read.record<import('../../types').VetVisit>],
])), read.item);
export const Root$pet = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'pet' as FieldName, [['id' as ArgumentName, input.value]], /* @__PURE__ */ read.option(read.record<import('../../types').Pet>), read.item);
export const Root$petByName = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'petByName' as FieldName, [['name' as ArgumentName, input.value]], /* @__PURE__ */ read.option(read.record<import('../../types').Pet>), read.item);
export const Root$pets = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'pets' as FieldName, [['filter' as ArgumentName, /* @__PURE__ */ input.option(PetFilter$convert)], ['orderBy' as ArgumentName, PetOrder$convert], ['first' as ArgumentName, input.value], ['after' as ArgumentName, /* @__PURE__ */ input.option(input.value)]], read.dataId, read.item);
export const Root$petsById = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'petsById' as FieldName, [['ids' as ArgumentName, /* @__PURE__ */ input.list(input.value)]], /* @__PURE__ */ read.option(read.record<import('../../types').Pet>), /* @__PURE__ */ read.listOf(read.item));
export const Root$search = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'search' as FieldName, [['text' as ArgumentName, input.value], ['limit' as ArgumentName, /* @__PURE__ */ input.option(input.value)]], /* @__PURE__ */ read.variant<import('../../types').SearchResult>([
  ['Clinic' as TypeName, 'SearchResult.Clinic', read.record<import('../../types').Clinic>],
  ['Pet' as TypeName, 'SearchResult.Pet', read.record<import('../../types').Pet>],
]), /* @__PURE__ */ read.listOf(read.item));
export const Root$viewer = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.root('Query' as TypeName), 'viewer' as FieldName, [], read.record<import('../../types').Person>, read.item);
