iso(`entity Root`);
iso(`enum Neighbor { Successor }`);
iso(`field Root.neighbor(
  number: Number
  direction: Neighbor
) to Root
"Returns the next record."`);
iso(`field Root.name to String`);
iso(`field Root.Stepper(number: Number) {
  next: neighbor(
    number
    Neighbor.Successor
  ) { name }
}`);
iso(`field Root.incomplete { neighbor( }`);
