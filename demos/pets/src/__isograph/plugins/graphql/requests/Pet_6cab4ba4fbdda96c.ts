import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node(id: $id) { ... on Pet { id favoritePhrase nicknames } } }", 'Node', 'Pet', [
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
], []);
