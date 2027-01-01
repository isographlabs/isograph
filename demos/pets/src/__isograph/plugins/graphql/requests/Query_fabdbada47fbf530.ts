import { sendRequest } from '../fetch';

export const request = sendRequest("query ($v0: ID!, $v1: ID!, $v2: ID!, $v3: ID!, $v4: ID!, $v5: ID!) { pet__v0: pet(id: $v0) { id age name tagline } pet__v1: pet(id: $v1) { id age name tagline } pet__v2: pet(id: $v2) { id age name tagline } pet__v3: pet(id: $v3) { id age name tagline } pet__v4: pet(id: $v4) { id age name tagline } pet__v5: pet(id: $v5) { id age name tagline } }", 'Query', 'Query', [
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
      "listDepth": 0,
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
  },
  {
    "responseKey": "pet__v1",
    "field": "pet",
    "args": [
      [
        "id",
        1
      ]
    ],
    "link": {
      "type": "Pet",
      "listDepth": 0,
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
  },
  {
    "responseKey": "pet__v2",
    "field": "pet",
    "args": [
      [
        "id",
        2
      ]
    ],
    "link": {
      "type": "Pet",
      "listDepth": 0,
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
  },
  {
    "responseKey": "pet__v3",
    "field": "pet",
    "args": [
      [
        "id",
        3
      ]
    ],
    "link": {
      "type": "Pet",
      "listDepth": 0,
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
  },
  {
    "responseKey": "pet__v4",
    "field": "pet",
    "args": [
      [
        "id",
        4
      ]
    ],
    "link": {
      "type": "Pet",
      "listDepth": 0,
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
  },
  {
    "responseKey": "pet__v5",
    "field": "pet",
    "args": [
      [
        "id",
        5
      ]
    ],
    "link": {
      "type": "Pet",
      "listDepth": 0,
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
], [(value) => value, (value) => value, (value) => value, (value) => value, (value) => value, (value) => value]);
