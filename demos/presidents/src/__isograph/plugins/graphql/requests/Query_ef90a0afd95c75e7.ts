import { sendRequest } from '../fetch';

export const request = sendRequest("query ($v0: ID!, $v1: Int!) { firstVicePresident { id name nickname } vicePresident__v0: vicePresident(id: $v0) { id name nickname } vicePresidentCount__v1: vicePresidentCount(until: $v1) vicePresidents { id name nickname } }", 'Query', 'Query', [
  {
    "responseKey": "firstVicePresident",
    "field": "firstVicePresident",
    "args": [],
    "link": {
      "type": "VicePresident",
      "selections": [
        {
          "responseKey": "name",
          "field": "name",
          "args": [],
          "link": null
        },
        {
          "responseKey": "nickname",
          "field": "nickname",
          "args": [],
          "link": null
        }
      ]
    }
  },
  {
    "responseKey": "vicePresident__v0",
    "field": "vicePresident",
    "args": [
      [
        "id",
        0
      ]
    ],
    "link": {
      "type": "VicePresident",
      "selections": [
        {
          "responseKey": "name",
          "field": "name",
          "args": [],
          "link": null
        },
        {
          "responseKey": "nickname",
          "field": "nickname",
          "args": [],
          "link": null
        }
      ]
    }
  },
  {
    "responseKey": "vicePresidentCount__v1",
    "field": "vicePresidentCount",
    "args": [
      [
        "until",
        1
      ]
    ],
    "link": null
  },
  {
    "responseKey": "vicePresidents",
    "field": "vicePresidents",
    "args": [],
    "link": {
      "type": "VicePresident",
      "selections": [
        {
          "responseKey": "name",
          "field": "name",
          "args": [],
          "link": null
        },
        {
          "responseKey": "nickname",
          "field": "nickname",
          "args": [],
          "link": null
        }
      ]
    }
  }
]);
