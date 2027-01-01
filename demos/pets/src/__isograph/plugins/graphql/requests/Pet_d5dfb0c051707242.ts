import { sendRequest } from '../fetch';
import type { VariableName } from '../normalize';
import * as read from '../read';
import type { ArgumentName, FieldName, TypeName } from '../store';

export const request = sendRequest({ text: "query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { favoritePhrase id nicknames potentialBestFriends { age id name species tagline } stats { cuteness intelligence } vetVisits { id reason } } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [['id' as ArgumentName, 'id' as VariableName]], listDepth: 0, concreteType: 'Pet' as TypeName, selections: [
    { kind: 'Scalar', fieldName: 'favoritePhrase' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'nicknames' as FieldName, arguments: [] },
    { kind: 'Linked', fieldName: 'potentialBestFriends' as FieldName, arguments: [], listDepth: 1, concreteType: 'Pet' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'age' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'name' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'species' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'tagline' as FieldName, arguments: [] },
    ] },
    { kind: 'Linked', fieldName: 'stats' as FieldName, arguments: [], listDepth: 0, concreteType: 'PetStats' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'cuteness' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'intelligence' as FieldName, arguments: [] },
    ] },
    { kind: 'Linked', fieldName: 'vetVisits' as FieldName, arguments: [], listDepth: 1, concreteType: 'VetVisit' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'reason' as FieldName, arguments: [] },
    ] },
  ] },
], conversions: [] }, 'Query' as TypeName, read.idOf(read.object('Pet' as TypeName)));
