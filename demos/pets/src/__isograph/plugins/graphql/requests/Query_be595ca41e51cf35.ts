import { sendRequest } from '../fetch';
import type { FieldName, TypeName } from '../store';

export const request = sendRequest({ text: "query { viewer { id pets { age id name species tagline } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'viewer' as FieldName, arguments: [], listDepth: 0, concreteType: 'Person' as TypeName, selections: [
    { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    { kind: 'Linked', fieldName: 'pets' as FieldName, arguments: [], listDepth: 1, concreteType: 'Pet' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'age' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'name' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'species' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'tagline' as FieldName, arguments: [] },
    ] },
  ] },
], conversions: [] }, 'Query' as TypeName, null);
