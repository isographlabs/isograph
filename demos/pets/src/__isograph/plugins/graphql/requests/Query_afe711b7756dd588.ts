import { sendRequest } from '../fetch';

export const request = sendRequest("query { viewer { id pets { id age name tagline } } }", 'Query', 'Query', [
  {
    "responseKey": "viewer",
    "field": "viewer",
    "args": [],
    "link": {
      "type": "Person",
      "id": "Field",
      "selections": [
        {
          "responseKey": "pets",
          "field": "pets",
          "args": [],
          "link": {
            "type": "Pet",
            "id": "Field",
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
      ]
    }
  }
]);
