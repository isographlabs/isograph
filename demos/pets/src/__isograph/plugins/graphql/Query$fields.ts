import * as input from './input';
import * as store from './store';

export const Query$newsfeed = /* @__PURE__ */ store.readLink('Query', 'newsfeed', [['first', input.value], ['after', /* @__PURE__ */ input.option(input.value)]], store.dataId);
export const Query$pet = /* @__PURE__ */ store.readLink('Query', 'pet', [['id', input.value]], /* @__PURE__ */ store.option(store.record<import('../../types').Pet>));
export const Query$petByName = /* @__PURE__ */ store.readLink('Query', 'petByName', [['name', input.value]], /* @__PURE__ */ store.option(store.record<import('../../types').Pet>));
export const Query$viewer = /* @__PURE__ */ store.readLink('Query', 'viewer', [], store.record<import('../../types').Person>);
