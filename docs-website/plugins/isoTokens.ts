import path from 'node:path';
import { isoTokens } from '@isograph/prism/build';

const compiler = path.join(__dirname, '../../target/debug/isograph');

const languages = ['iso', 'ts', 'tsx', 'js', 'jsx'];

type MarkdownNode = {
  readonly type: string;
  readonly lang?: string | null;
  readonly value?: string;
  readonly children?: ReadonlyArray<MarkdownNode>;
  data?: { readonly hProperties: { readonly isoTokens: string } };
};

/**
 * A remark plugin. Each code block with iso gets the prop `isoTokens`, the iso
 * tokens of its text as JSON.
 */
export default function addIsoTokens(): (tree: MarkdownNode) => void {
  return visit;
}

function visit(mutableNode: MarkdownNode): void {
  const { type, lang, value = '', children } = mutableNode;
  if (type === 'code' && lang != null && languages.includes(lang)) {
    const tokens = isoTokens(compiler, value, lang);
    if (tokens.length > 0) {
      mutableNode.data = { hProperties: { isoTokens: JSON.stringify(tokens) } };
    }
  }
  children?.forEach(visit);
}
