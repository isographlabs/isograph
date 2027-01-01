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

export const request = sendRequest({ text: "query ($v0: PetFilter, $v1: PetOrder!, $v2: Int!, $v3: String) { pets____filter___v_v0____orderBy___v_v1____first___v_v2____after___v_v3: pets(filter: $v0, orderBy: $v1, first: $v2, after: $v3) { edges { node { age id name species tagline } } } viewer { id pets { age id name species tagline } } }", normalizationAst: [
  { kind: 'Linked', fieldName: 'pets' as FieldName, arguments: [['filter' as ArgumentName, 'v0' as VariableName], ['orderBy' as ArgumentName, 'v1' as VariableName], ['first' as ArgumentName, 'v2' as VariableName], ['after' as ArgumentName, 'v3' as VariableName]], listDepth: 0, concreteType: 'PetConnection' as TypeName, selections: [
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
], conversions: [/* @__PURE__ */ input.option(PetFilter$convert), PetOrder$convert, input.value, /* @__PURE__ */ input.option(input.value)] }, 'Query' as TypeName, null);
