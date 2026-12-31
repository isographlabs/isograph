import * as store from './store';

export const Person$pets = /* @__PURE__ */ store.readLinks('Person', 'pets', [], store.record<import('../../types').Pet>, false);
export const Person$posts = /* @__PURE__ */ store.readLinks('Person', 'posts', [], store.record<import('../../types').BlogPost>, false);
