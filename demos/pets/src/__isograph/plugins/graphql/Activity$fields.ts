import * as read from './read';
import type { FieldName, TypeName } from './store';

export const Activity$id = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.oneOf([
  ['Activity.CheckIn', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('CheckIn' as TypeName))],
  ['Activity.VetVisit', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('VetVisit' as TypeName))],
]), 'id' as FieldName, [], read.value<string>);
export const Activity$pet = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.oneOf([
  ['Activity.CheckIn', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('CheckIn' as TypeName))],
  ['Activity.VetVisit', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('VetVisit' as TypeName))],
]), 'pet' as FieldName, [], read.record<import('../../types').Pet>, read.item);
export const Activity$time = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.oneOf([
  ['Activity.CheckIn', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('CheckIn' as TypeName))],
  ['Activity.VetVisit', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('VetVisit' as TypeName))],
]), 'time' as FieldName, [], read.value<import('../../types').DateTime>);
