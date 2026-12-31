import { sendRequest } from '../fetch';

export const request = sendRequest("query ($id: ID!) { node(id: $id) { ... on VicePresident { id homeState } } }", 'Node', 'VicePresident', [
  {
    "responseKey": "homeState",
    "field": "homeState",
    "args": [],
    "link": null
  }
]);
