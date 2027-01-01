import { sendRequest } from '../fetch';
import * as input from '../input';
import type { VariableName } from '../normalize';
import * as read from '../read';
import type { ArgumentName, FieldName, TypeName } from '../store';

export const request = sendRequest({ text: "query ($id: ID!, $v0: Int, $v1: Int!) { node____id___v_id: node(id: $id) { ... on Pet { activities { __typename id time ... on CheckIn { CheckIn__location: location } ... on VetVisit { VetVisit__reason: reason } } checkIns____limit___v_v0____skip___v_v1: checkIns(limit: $v0, skip: $v1) { id location time } favoritePhrase id nicknames potentialBestFriends { age id name species tagline } stats { cuteness intelligence } vetVisits { id reason } } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [['id' as ArgumentName, 'id' as VariableName]], listDepth: 0, concreteType: 'Pet' as TypeName, selections: [
    { kind: 'Linked', fieldName: 'activities' as FieldName, arguments: [], listDepth: 1, concreteType: null, abstractType: { name: 'Activity' as TypeName, possibleTypes: ['CheckIn' as TypeName, 'VetVisit' as TypeName] }, selections: [
      { kind: 'Scalar', fieldName: '__typename' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'time' as FieldName, arguments: [] },
      { kind: 'InlineFragment', type: 'CheckIn' as TypeName, selections: [
        { kind: 'Scalar', fieldName: 'location' as FieldName, arguments: [] },
      ] },
      { kind: 'InlineFragment', type: 'VetVisit' as TypeName, selections: [
        { kind: 'Scalar', fieldName: 'reason' as FieldName, arguments: [] },
      ] },
    ] },
    { kind: 'Linked', fieldName: 'checkIns' as FieldName, arguments: [['limit' as ArgumentName, 'v0' as VariableName], ['skip' as ArgumentName, 'v1' as VariableName]], listDepth: 1, concreteType: 'CheckIn' as TypeName, selections: [
      { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'location' as FieldName, arguments: [] },
      { kind: 'Scalar', fieldName: 'time' as FieldName, arguments: [] },
    ] },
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
], conversions: [/* @__PURE__ */ input.option(input.value), input.value] }, 'Query' as TypeName, /* @__PURE__ */ read.idOf(/* @__PURE__ */ read.object('Pet' as TypeName)));
