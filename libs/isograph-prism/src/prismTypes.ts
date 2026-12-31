/**
 * Prism's name for each kind of token of `isograph tokens`. `variable` is the
 * kind of `true` and `false`.
 */
export const prismTypes = {
  comment: 'comment',
  decorator: 'function',
  enumMember: 'constant',
  keyword: 'keyword',
  number: 'number',
  operator: 'operator',
  parameter: 'attr-name',
  property: 'property',
  string: 'string',
  type: 'class-name',
  typeParameter: 'class-name',
  variable: 'boolean',
} as const;
