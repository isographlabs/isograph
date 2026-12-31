import { sendRequest } from '../fetch';

export const request = sendRequest("query { viewer { id pets { age id name species tagline } } }", [
  {
    "kind": "Linked",
    "fieldName": "viewer",
    "arguments": [],
    "concreteType": "Person",
    "selections": [
      {
        "kind": "Scalar",
        "fieldName": "id",
        "arguments": []
      },
      {
        "kind": "Linked",
        "fieldName": "pets",
        "arguments": [],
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
    ]
  }
], []);
