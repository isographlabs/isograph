export const PetChart = iso(`field Pet.PetChart => Access* { chart, name }`)(read);
iso(`fn() => pet { PetChart }`);
