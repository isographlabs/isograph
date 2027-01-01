import type { EagerReaderArtifact, ReaderAst } from '@isograph/react';
import { Query__boardLabels__param } from './param_type';
import { Query__boardLabels__output_type } from './output_type';
import { boardLabels as resolver } from '../../../nestedLists.test';

const readerAst: ReaderAst<Query__boardLabels__param> = [
  {
    kind: "Linked",
    isFallible: false,
    fieldName: "board",
    alias: null,
    arguments: null,
    condition: null,
    isUpdatable: true,
    refetchQueryIndex: null,
    selections: [
      {
        kind: "Link",
        alias: "__link",
      },
      {
        kind: "Scalar",
        isFallible: false,
        fieldName: "label",
        alias: null,
        arguments: null,
        isUpdatable: false,
      },
    ],
  },
];

const artifact = (): EagerReaderArtifact<
  Query__boardLabels__param,
  Query__boardLabels__output_type
> => ({
  kind: "EagerReaderArtifact",
  fieldName: "boardLabels",
  resolver,
  readerAst,
  hasUpdatable: true,
});

export default artifact;
