import * as store from './store';

export const VicePresident$homeState = /* @__PURE__ */ store.readScalar('VicePresident', 'homeState', store.value<string>);
export const VicePresident$name = /* @__PURE__ */ store.readScalar('VicePresident', 'name', store.value<string>);
export const VicePresident$nickname = /* @__PURE__ */ store.readScalar('VicePresident', 'nickname', /* @__PURE__ */ store.option(store.value<string>));
