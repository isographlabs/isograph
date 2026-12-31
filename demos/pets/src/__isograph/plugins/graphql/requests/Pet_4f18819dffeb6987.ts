import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { favoritePhrase id nicknames potentialBestFriends { age id name tagline } } } }", [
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
        "fieldName": "favoritePhrase",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "id",
        "arguments": []
      },
      {
        "kind": "Scalar",
        "fieldName": "nicknames",
        "arguments": []
      },
      {
        "kind": "Linked",
        "fieldName": "potentialBestFriends",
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
            "fieldName": "tagline",
            "arguments": []
          }
        ]
      }
    ]
  }
]);
