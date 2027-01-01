import * as read from './read';
import type { FieldName, TypeName } from './store';

export const PetConnection$edges = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('PetConnection' as TypeName), 'edges' as FieldName, [], read.dataId, /* @__PURE__ */ read.listOf(read.item));
export const PetConnection$pageInfo = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('PetConnection' as TypeName), 'pageInfo' as FieldName, [], read.dataId, read.item);
export const PetConnection$totalCount = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('PetConnection' as TypeName), 'totalCount' as FieldName, [], read.value<number>);
