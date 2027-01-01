import * as read from './read';
import type { FieldName, TypeName } from './store';

export const PetEdge$cursor = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetEdge' as TypeName), 'cursor' as FieldName, [], read.value<string>);
export const PetEdge$node = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('PetEdge' as TypeName), 'node' as FieldName, [], read.record<import('../../types').Pet>, read.item);
