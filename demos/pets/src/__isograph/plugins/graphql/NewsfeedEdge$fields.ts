import * as read from './read';
import type { FieldName, TypeName } from './store';

export const NewsfeedEdge$cursor = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ /* @__PURE__ */ read.object('NewsfeedEdge' as TypeName), 'cursor' as FieldName, [], read.value<string>);
export const NewsfeedEdge$node = /* @__PURE__ */ read.readLinks(/* @__PURE__ */ /* @__PURE__ */ read.object('NewsfeedEdge' as TypeName), 'node' as FieldName, [], /* @__PURE__ */ read.variant<import('../../types').NewsfeedItem>([
  ['Advertisement' as TypeName, 'NewsfeedItem.Advertisement', read.record<import('../../types').Advertisement>],
  ['BlogPost' as TypeName, 'NewsfeedItem.BlogPost', read.record<import('../../types').BlogPost>],
  ['CheckIn' as TypeName, 'NewsfeedItem.CheckIn', read.record<import('../../types').CheckIn>],
]), read.item);
