export const rootValue = {
  fn: 1,
  match: 2,
  when: 3,
  field: 4,
  default: 5,
  class: 6,
  constructor: 7,
  kind: 8,
  value: 9,
  result: 10,
  self: 11,
  variables: (args: { self: number; constructor: number }) =>
    args.self + args.constructor,
  pet: { id: '1', constructor: 12, value: 13 },
};

export const args = { 'fn() => Page': [] };
