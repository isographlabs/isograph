import { sendRequest } from '../fetch';
import { inputValue } from '../inputValue';

export const request = sendRequest("query ($v0: ID!) { pet__v0: pet(id: $v0) { id age name tagline } }", 'Query', 'Query', [
  {
    "responseKey": "pet__v0",
    "field": "pet",
    "args": [
      [
        "id",
        0
      ]
    ],
    "link": {
      "type": "Pet",
      "selections": [
        {
          "responseKey": "age",
          "field": "age",
          "args": [],
          "link": null
        },
        {
          "responseKey": "name",
          "field": "name",
          "args": [],
          "link": null
        },
        {
          "responseKey": "tagline",
          "field": "tagline",
          "args": [],
          "link": null
        }
      ]
    }
  }
], [inputValue]);
