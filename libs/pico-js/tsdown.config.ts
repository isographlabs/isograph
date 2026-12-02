import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';

export default mergeConfig(baseConfig, {
  // The package's export conditions share one batch and scheduler across import and require.
  exports: false,
  inputOptions: { optimization: { inlineConst: true } },
  dts: {
    build: true,
  },
  unbundle: false,
});
