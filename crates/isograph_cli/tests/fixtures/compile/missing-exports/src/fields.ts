const notExported = iso(`field Root.notExported`)(() => null);
export default iso(`field Root.defaultExport`)(() => null);
export const otherName = iso(`field Root.fullName`)(() => null);
