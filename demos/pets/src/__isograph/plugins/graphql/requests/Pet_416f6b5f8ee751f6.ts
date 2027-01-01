import { sendRequest } from '../fetch';
import { inputOption } from '../inputOption';

export const request = sendRequest("query ($id: ID!, $v0: Int, $v1: Int!) { node(id: $id) { ... on Pet { id checkIns__v0__v1: checkIns(limit: $v0, skip: $v1) { id } favoritePhrase nicknames } } }", 'Node', 'Pet', [
  {
    "responseKey": "checkIns__v0__v1",
    "field": "checkIns",
    "args": [
      [
        "limit",
        0
      ],
      [
        "skip",
        1
      ]
    ],
    "link": {
      "type": "CheckIn",
      "listDepth": 1,
      "selections": []
    }
  },
  {
    "responseKey": "favoritePhrase",
    "field": "favoritePhrase",
    "args": [],
    "link": null
  },
  {
    "responseKey": "nicknames",
    "field": "nicknames",
    "args": [],
    "link": null
  }
], [inputOption((value) => value), (value) => value]);
