export const size = iso(`
	struct Size { width: Number, height: Number }
`);
export const box = iso(`field Root.box(width: Number)`)(() => null);
export const page = iso(`
	field Root.page => {
		box(Size {
			width: 1,
			height: 2,
		})
	}
`)(() => null);
