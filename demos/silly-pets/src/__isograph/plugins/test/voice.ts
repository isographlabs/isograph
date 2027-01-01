export type Voice = (text: string) => string;

export const voice: Voice = (text) => `${text.toUpperCase()}!`;
