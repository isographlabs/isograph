import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';

export default mergeConfig(baseConfig, {
  // The export conditions give `import` and `require` one shared graph state.
  exports: false,
  unbundle: false,
  dts: {
    build: true,
  },
});
