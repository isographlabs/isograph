import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { age id name species tagline } } }", [
  {
    "kind": "Linked",
    "fieldName": "node",
    "arguments": [
      [
        "id",
        "id"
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
], []);
