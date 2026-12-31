import { mergeConfig } from 'tsdown';
import baseConfig from '../../tsdown.config.ts';

export default mergeConfig(baseConfig, {
  entry: ['src/index.ts', 'src/build.ts'],
});
