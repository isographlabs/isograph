import * as store from './store';

export const PetStats$cuteness = /* @__PURE__ */ store.readScalar('PetStats', 'cuteness', [], store.value<number>);
export const PetStats$energy = /* @__PURE__ */ store.readScalar('PetStats', 'energy', [], store.value<number>);
export const PetStats$hunger = /* @__PURE__ */ store.readScalar('PetStats', 'hunger', [], store.value<number>);
export const PetStats$intelligence = /* @__PURE__ */ store.readScalar('PetStats', 'intelligence', [], store.value<number>);
export const PetStats$sociability = /* @__PURE__ */ store.readScalar('PetStats', 'sociability', [], store.value<number>);
