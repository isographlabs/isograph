import * as read from './read';
import type { FieldName, TypeName } from './store';

export const VetVisit$clinic = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('VetVisit' as TypeName), 'clinic' as FieldName, [], read.record<import('../../types').Clinic>, read.item);
export const VetVisit$pet = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('VetVisit' as TypeName), 'pet' as FieldName, [], read.record<import('../../types').Pet>, read.item);
export const VetVisit$reason = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('VetVisit' as TypeName), 'reason' as FieldName, [], read.value<string>);
export const VetVisit$time = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('VetVisit' as TypeName), 'time' as FieldName, [], read.value<import('../../types').DateTime>);
