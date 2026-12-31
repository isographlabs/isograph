// The plan of the entrypoint has the steps `clock`, `pet` and `returnData`, and
// the plan below `pet` has the step `sound`.
iso(`fn(id: String) => { clock, pet(id) { sound } }`);
