export const rootValue = {};

export const args = {
  'fn() => Cell* Async* { home { when Inside { name } } }': [],
  'fn() => Cell* Async* { match home { Outside => {}, Inside => { name } } }': [],
  'fn() => Async* { match home { Outside => {}, Inside => {} } }': [],
  'fn() => Option* { match fetched { Failed => {}, _ => { later } } }': [],
  'fn() => Option* { match visits { Nobody => {}, _ => { later } } }': [],
  'fn() => { match both { Pending => {}, _ => { Cell* *_ later } } }': [],
  'fn() => Result(*r) { results { when Ok { name } } }': [],
  'fn() => Result(*r) { visit { when Guest { when Ok { name } } } }': [],
  'fn() => Result(*r) { *r *_ both { Cell* when Ready { name } } }': [],
  'fn() => Async* { deep { Cell* Async* when Some { name } } }': [],
  'fn() => Cell* Async(*a) { *a *_ deep { Cell* Async(*b) when Some { name } } }': [],
};
