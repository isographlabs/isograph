import { sendRequest } from '../fetch';
import * as input from '../input';
import type { VariableName } from '../normalize';
import type { ArgumentName, FieldName, TypeName } from '../store';

const PetFilter$convert: input.ConvertInput = /* @__PURE__ */ input.inputObject(() => [
  ['species', /* @__PURE__ */ input.option(/* @__PURE__ */ input.list(Species$convert))],
  ['minimumAge', input.value],
  ['hasBestFriend', /* @__PURE__ */ input.option(input.value)],
]);

const PetOrder$convert = /* @__PURE__ */ input.enumValue({
  'PetOrder.NAME': 'NAME',
  'PetOrder.AGE': 'AGE',
});

const Species$convert = /* @__PURE__ */ input.enumValue({
  'Species.CAT': 'CAT',
  'Species.DOG': 'DOG',
});

export const request = sendRequest({ text: "query ($v0: Int!, $v1: String, $v2: PetFilter, $v3: PetOrder!, $v4: Int!) { newsfeed____first___v_v0____after___v_v1: newsfeed(first: $v0, after: $v1) { edges { node { __typename ... on Advertisement { Advertisement__id: id Advertisement__message: message } ... on BlogPost { BlogPost__id: id BlogPost__title: title } ... on CheckIn { CheckIn__id: id CheckIn__location: location } } } } pets____filter___v_v2____orderBy___v_v3____first___v_v4____after___v_v1: pets(filter: $v2, orderBy: $v3, first: $v4, after: $v1) { edges { node { age id name species tagline } } } viewer { id pets { age id name species tagline } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'newsfeed' as FieldName, arguments: [['first' as ArgumentName, 'v0' as VariableName], ['after' as ArgumentName, 'v1' as VariableName]], listDepth: 0, concreteType: 'NewsfeedConnection' as TypeName, selections: [
    { kind: 'Linked', fieldName: 'edges' as FieldName, arguments: [], listDepth: 1, concreteType: 'NewsfeedEdge' as TypeName, selections: [
      { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [], listDepth: 0, concreteType: null, abstractType: { name: 'NewsfeedItem' as TypeName, possibleTypes: ['Advertisement' as TypeName, 'BlogPost' as TypeName, 'CheckIn' as TypeName] }, selections: [
        { kind: 'Scalar', fieldName: '__typename' as FieldName, arguments: [] },
        { kind: 'InlineFragment', type: 'Advertisement' as TypeName, selections: [
          { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
          { kind: 'Scalar', fieldName: 'message' as FieldName, arguments: [] },
        ] },
        { kind: 'InlineFragment', type: 'BlogPost' as TypeName, selections: [
          { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
          { kind: 'Scalar', fieldName: 'title' as FieldName, arguments: [] },
        ] },
        { kind: 'InlineFragment', type: 'CheckIn' as TypeName, selections: [
          { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
          { kind: 'Scalar', fieldName: 'location' as FieldName, arguments: [] },
        ] },
      ] },
    ] },
  ] },
  { kind: 'Linked', fieldName: 'pets' as FieldName, arguments: [['filter' as ArgumentName, 'v2' as VariableName], ['orderBy' as ArgumentName, 'v3' as VariableName], ['first' as ArgumentName, 'v4' as VariableName], ['after' as ArgumentName, 'v1' as VariableName]], listDepth: 0, concreteType: 'PetConnection' as TypeName, selections: [
    { kind: 'Linked', fieldName: 'edges' as FieldName, arguments: [], listDepth: 1, concreteType: 'PetEdge' as TypeName, selections: [
      { kind: 'Linked', fieldName: 'node' as FieldName, arguments: [], listDepth: 0, concreteType: 'Pet' as TypeName, selections: [
        { kind: 'Scalar', fieldName: 'age' as FieldName, arguments: [] },
        { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
        { kind: 'Scalar', fieldName: 'name' as FieldName, arguments: [] },
        { kind: 'Scalar', fieldName: 'species' as FieldName, arguments: [] },
        { kind: 'Scalar', fieldName: 'tagline' as FieldName, arguments: [] },
      ] },
    ] },
  ] },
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
], conversions: [input.value, /* @__PURE__ */ input.option(input.value), /* @__PURE__ */ input.option(PetFilter$convert), PetOrder$convert, input.value] }, 'Query' as TypeName, null);
