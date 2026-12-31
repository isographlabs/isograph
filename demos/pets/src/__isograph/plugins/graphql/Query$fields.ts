import * as store from './store';

export const Query$newsfeed = /* @__PURE__ */ store.readLink('Query', 'newsfeed', ['first', 'after'], store.dataId);
export const Query$pet = /* @__PURE__ */ store.readLink('Query', 'pet', ['id'], /* @__PURE__ */ store.option(store.record<import('../../types').Pet>));
export const Query$petByName = /* @__PURE__ */ store.readLink('Query', 'petByName', ['name'], /* @__PURE__ */ store.option(store.record<import('../../types').Pet>));
export const Query$viewer = /* @__PURE__ */ store.readLink('Query', 'viewer', [], store.record<import('../../types').Person>);
