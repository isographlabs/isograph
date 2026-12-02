import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';

export default mergeConfig(baseConfig, {
  exports: false,
  dts: {
    build: true,
  },
  unbundle: false,
});
