import * as store from './store';

export const Person$name = /* @__PURE__ */ store.readScalar('Person', 'name', store.value<string>);
export const Person$pets = /* @__PURE__ */ store.readLinks('Person', 'pets', store.record<import('../../types').Pet>);
export const Person$posts = /* @__PURE__ */ store.readLinks('Person', 'posts', store.record<import('../../types').BlogPost>);
