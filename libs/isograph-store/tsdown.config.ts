import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';

export default mergeConfig(baseConfig, {
  exports: false,
  noExternal: ['@isograph/disposable-types'],
  dts: { build: true },
});
