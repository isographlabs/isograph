import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node(id: $id) { ... on Pet { id favoritePhrase nicknames potentialBestFriends { id age name tagline } } } }", 'Node', 'Pet', [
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
  },
  {
    "responseKey": "potentialBestFriends",
    "field": "potentialBestFriends",
    "args": [],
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
], []);
