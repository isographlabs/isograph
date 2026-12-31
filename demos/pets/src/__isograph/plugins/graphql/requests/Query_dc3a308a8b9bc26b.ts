import { sendRequest } from '../fetch';
import * as input from '../input';

export const request = sendRequest("query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { age id name species tagline } }", [
  {
    "kind": "Linked",
    "fieldName": "pet",
    "arguments": [
      [
        "id",
        "v0"
      ]
    ],
    "concreteType": "Pet",
    "selections": [
      {
        "kind": "Scalar",
        "fieldName": "age",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "id",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "name",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "species",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "tagline",
        "arguments": []
      }
    ]
  }
], [input.value]);
