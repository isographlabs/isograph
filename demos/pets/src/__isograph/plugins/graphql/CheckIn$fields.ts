import * as read from './read';
import type { FieldName, TypeName } from './store';

export const CheckIn$location = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('CheckIn' as TypeName), 'location' as FieldName, [], read.value<string>);
export const CheckIn$pet = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('CheckIn' as TypeName), 'pet' as FieldName, [], read.record<import('../../types').Pet>, read.item);
export const CheckIn$time = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('CheckIn' as TypeName), 'time' as FieldName, [], read.value<import('../../types').DateTime>);
