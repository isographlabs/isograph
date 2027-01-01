import { sendRequest } from '../fetch';
import type { VariableName } from '../normalize';
import * as read from '../read';
import type { ArgumentName, FieldName, TypeName } from '../store';

export const request = sendRequest({ text: "query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { age id name species tagline } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [['id' as ArgumentName, 'id' as VariableName]], listDepth: 0, concreteType: 'Pet' as TypeName, selections: [
    { kind: 'Scalar', fieldName: 'age' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'name' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'species' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'tagline' as FieldName, arguments: [] },
  ] },
], conversions: [] }, 'Query' as TypeName, /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('Pet' as TypeName)));
