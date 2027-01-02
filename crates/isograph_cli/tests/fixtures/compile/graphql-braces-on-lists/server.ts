export const rootValue = {};

export const args = {
  'fn() => { pets { name }, all: pets }': [],
  'fn() => { pets { later } }': [],
  'fn() => { groups { name }, kennel { pets { name } }, crate { content { name } } }': [],
  'fn() => { visit { when Guests { name } }, found { when Ok { name } } }': [],
  'fn() => { match visit { Nobody => {}, _ => { later } } }': [],
  'fn() => { results { when Ok { name } } }': [],
  'fn() => { match results { Err => {}, Ok => { name } } }': [],
};
