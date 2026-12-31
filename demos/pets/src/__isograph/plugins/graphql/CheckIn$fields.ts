import * as store from './store';

export const CheckIn$location = /* @__PURE__ */ store.readScalar('CheckIn', 'location', [], store.value<string>);
export const CheckIn$pet = /* @__PURE__ */ store.readLink('CheckIn', 'pet', [], store.record<import('../../types').Pet>);
export const CheckIn$time = /* @__PURE__ */ store.readScalar('CheckIn', 'time', [], store.value<import('../../types').DateTime>);
