import * as read from './read';
import type { FieldName, TypeName } from './store';

export const BlogPost$author = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'author' as FieldName, [], read.record<import('../../types').Person>, read.item);
export const BlogPost$comments = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'comments' as FieldName, [], read.record<import('../../types').Comment>, /* @__PURE__ */ read.listOf(read.item));
export const BlogPost$content = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'content' as FieldName, [], read.value<string>);
export const BlogPost$pets = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'pets' as FieldName, [], read.record<import('../../types').Pet>, /* @__PURE__ */ read.listOf(read.item));
export const BlogPost$time = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'time' as FieldName, [], read.value<import('../../types').DateTime>);
export const BlogPost$title = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('BlogPost' as TypeName), 'title' as FieldName, [], read.value<string>);
