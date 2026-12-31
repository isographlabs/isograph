import * as store from './store';

export const VetVisit$clinic = /* @__PURE__ */ store.readLink('VetVisit', 'clinic', [], store.record<import('../../types').Clinic>);
export const VetVisit$pet = /* @__PURE__ */ store.readLink('VetVisit', 'pet', [], store.record<import('../../types').Pet>);
export const VetVisit$reason = /* @__PURE__ */ store.readScalar('VetVisit', 'reason', [], store.value<string>);
export const VetVisit$time = /* @__PURE__ */ store.readScalar('VetVisit', 'time', [], store.value<import('../../types').DateTime>);
