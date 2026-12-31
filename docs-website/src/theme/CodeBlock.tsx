import OriginalCodeBlock from '@theme-original/CodeBlock';
import type { Props } from '@theme/CodeBlock';
import { isoTokensOfCode } from './prism-include-languages';

/** The remark plugin in `plugins/isoTokens.ts` sets `isoTokens`. */
export default function CodeBlock({
  isoTokens,
  ...props
}: Props & { readonly isoTokens?: string }): JSX.Element {
  if (isoTokens !== undefined) {
    // Docusaurus removes the last line break before Prism receives the text.
    const code = String(props.children).replace(/\n$/, '');
    isoTokensOfCode.set(`${props.className} ${code}`, JSON.parse(isoTokens));
  }
  return <OriginalCodeBlock {...props} />;
}
