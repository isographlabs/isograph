import { sendRequest } from '../fetch';
import * as input from '../input';
import type { VariableName } from '../normalize';
import type { ArgumentName, FieldName, TypeName } from '../store';

export const request = sendRequest("query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { age id name tagline } }", 'Query' as TypeName, [
  { kind: 'Linked', fieldName: 'pet' as FieldName, arguments: [['id' as ArgumentName, 'v0' as VariableName]], listDepth: 0, concreteType: 'Pet' as TypeName, selections: [
    { kind: 'Scalar', fieldName: 'age' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'id' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'name' as FieldName, arguments: [] },
    { kind: 'Scalar', fieldName: 'tagline' as FieldName, arguments: [] },
  ] },
], [input.value], null);
