import type {NormalizationAst} from '@isograph/react';
const normalizationAst: NormalizationAst = {
  kind: "NormalizationAst",
  selections: [
    {
      kind: "Linked",
      isFallible: false,
      fieldName: "board",
      arguments: null,
      concreteType: "Square",
      selections: [
        {
          kind: "Scalar",
          isFallible: false,
          fieldName: "label",
          arguments: null,
        },
      ],
    },
  ],
};
export default normalizationAst;
