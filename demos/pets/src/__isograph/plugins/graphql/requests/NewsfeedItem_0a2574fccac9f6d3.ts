import { sendRequest } from '../fetch';
import type { VariableName } from '../normalize';
import * as read from '../read';
import type { ArgumentName, FieldName, TypeName } from '../store';

export const request = sendRequest({ text: "query ($id: ID!) { node____id___v_id: node(id: $id) { ... on NewsfeedItem { __typename ... on Advertisement { Advertisement__advertiser: advertiser Advertisement__id: id } ... on BlogPost { BlogPost__content: content BlogPost__id: id } ... on CheckIn { CheckIn__id: id CheckIn__time: time } } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [['id' as ArgumentName, 'id' as VariableName]], listDepth: 0, concreteType: null, abstractType: { name: 'NewsfeedItem' as TypeName, possibleTypes: ['Advertisement' as TypeName, 'BlogPost' as TypeName, 'CheckIn' as TypeName] }, selections: [
    { kind: 'Scalar', fieldName: '__typename' as FieldName, arguments: [] },
    { kind: 'InlineFragment', type: 'Advertisement' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'advertiser' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    ] },
    { kind: 'InlineFragment', type: 'BlogPost' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'content' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    ] },
    { kind: 'InlineFragment', type: 'CheckIn' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'time' as FieldName, arguments: [] },
    ] },
  ] },
], conversions: [] }, 'Query' as TypeName, read.oneOf([
  ['NewsfeedItem.Advertisement', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('Advertisement' as TypeName))],
  ['NewsfeedItem.BlogPost', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('BlogPost' as TypeName))],
  ['NewsfeedItem.CheckIn', /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('CheckIn' as TypeName))],
]));
