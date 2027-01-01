import * as read from './read';
import type { FieldName, TypeName } from './store';

export const NewsfeedConnection$edges = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('NewsfeedConnection' as TypeName), 'edges' as FieldName, [], read.dataId, /* @__PURE__ */ read.listOf(read.item));
export const NewsfeedConnection$pageInfo = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('NewsfeedConnection' as TypeName), 'pageInfo' as FieldName, [], read.dataId, read.item);
