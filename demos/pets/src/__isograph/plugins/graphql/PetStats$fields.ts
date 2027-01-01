import * as read from './read';
import type { FieldName, TypeName } from './store';

export const PetStats$cuteness = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetStats' as TypeName), 'cuteness' as FieldName, [], read.value<number>);
export const PetStats$energy = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetStats' as TypeName), 'energy' as FieldName, [], read.value<number>);
export const PetStats$hunger = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetStats' as TypeName), 'hunger' as FieldName, [], read.value<number>);
export const PetStats$intelligence = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetStats' as TypeName), 'intelligence' as FieldName, [], read.value<number>);
export const PetStats$sociability = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetStats' as TypeName), 'sociability' as FieldName, [], read.value<number>);
