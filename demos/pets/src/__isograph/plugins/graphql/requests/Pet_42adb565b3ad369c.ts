import { sendRequest } from '../fetch';
import * as input from '../input';

export const request = sendRequest("query ($id: ID!, $v0: Int, $v1: Int!) { node____id___v_id: node(id: $id) { ... on Pet { checkIns____limit___v_v0____skip___v_v1: checkIns(limit: $v0, skip: $v1) { id location time } favoritePhrase id nicknames potentialBestFriends { age id name species tagline } stats { cuteness intelligence } vetVisits { id reason } } } }", [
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
        "kind": "Linked",
        "fieldName": "checkIns",
        "arguments": [
          [
            "limit",
            "v0"
          ],
          [
            "skip",
            "v1"
          ]
        ],
        "concreteType": "CheckIn",
        "selections": [
          {
            "kind": "Scalar",
            "fieldName": "id",
            "arguments": []
          },
          {
            "kind": "Scalar",
            "fieldName": "location",
            "arguments": []
          },
          {
            "kind": "Scalar",
            "fieldName": "time",
            "arguments": []
          }
        ]
      },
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
            "fieldName": "species",
            "arguments": []
          },
          {
            "kind": "Scalar",
            "fieldName": "tagline",
            "arguments": []
          }
        ]
      },
      {
        "kind": "Linked",
        "fieldName": "stats",
        "arguments": [],
        "concreteType": "PetStats",
        "selections": [
          {
            "kind": "Scalar",
            "fieldName": "cuteness",
            "arguments": []
          },
          {
            "kind": "Scalar",
            "fieldName": "intelligence",
            "arguments": []
          }
        ]
      },
      {
        "kind": "Linked",
        "fieldName": "vetVisits",
        "arguments": [],
        "concreteType": "VetVisit",
        "selections": [
          {
            "kind": "Scalar",
            "fieldName": "id",
            "arguments": []
          },
          {
            "kind": "Scalar",
            "fieldName": "reason",
            "arguments": []
          }
        ]
      }
    ]
  }
], [/* @__PURE__ */ input.option(input.value), input.value]);
