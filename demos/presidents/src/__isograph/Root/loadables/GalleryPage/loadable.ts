import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../../Root/fields/GalleryPage/output_type';
import type { Root__GalleryPage__parameters } from '../../../Root/fields/GalleryPage/parameters_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default (record: Root, ...parameters: Root__GalleryPage__parameters) =>
  executeLoadable(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
