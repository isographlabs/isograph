import * as store from './store';

export const Query$firstVicePresident = /* @__PURE__ */ store.readLink('Query', 'firstVicePresident', store.record<import('../../types').VicePresident>);
export const Query$vicePresident = /* @__PURE__ */ store.readLink('Query', 'vicePresident', /* @__PURE__ */ store.option(store.record<import('../../types').VicePresident>));
export const Query$vicePresidentCount = /* @__PURE__ */ store.readScalar('Query', 'vicePresidentCount', store.value<number>);
export const Query$vicePresidents = /* @__PURE__ */ store.readLinks('Query', 'vicePresidents', store.record<import('../../types').VicePresident>);
