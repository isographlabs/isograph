import * as read from './read';
import type { FieldName, TypeName } from './store';

export const Person$pets = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Person' as TypeName), 'pets' as FieldName, [], read.record<import('../../types').Pet>, /* @__PURE__ */ read.listOf(read.item));
export const Person$posts = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('Person' as TypeName), 'posts' as FieldName, [], read.record<import('../../types').BlogPost>, /* @__PURE__ */ read.listOf(read.item));
