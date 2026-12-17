import type { PrismGrammar, PrismLib } from 'prism-react-renderer';

// Ejected from @docusaurus/theme-classic. The original also loads
// `prism.additionalLanguages` from the `prismjs` package, which this site
// neither configures nor depends on.

const string = {
  pattern: /"""(?:\\"""|[\s\S])*?"""|"(?:\\.|[^"\\\r\n])*"/,
  greedy: true,
};

// The site's Prism themes give `class-name` no color.
const entityName = { pattern: /[A-Za-z_]\w*/, alias: 'constant' };

const iso: PrismGrammar = {
  string,
  declaration: {
    pattern:
      /\b(?:entity[ \t]+[A-Za-z_]\w*|(?:entrypoint|field)[ \t]+[A-Za-z_]\w*[ \t]*\.[ \t]*[A-Za-z_]\w*(?:[ \t]*\([^()]*\))?(?:[ \t]*\bto[ \t]+[A-Za-z_]\w*)?)/,
    inside: {
      'variable-definitions': {
        pattern: /\([^()]*\)/,
        inside: {
          variable: /[A-Za-z_]\w*(?=\s*:)/,
          'class-name': entityName,
          punctuation: /[(),:]/,
        },
      },
      keyword: [/^\w+/, { pattern: /(\s)to(?=\s)/, lookbehind: true }],
      function: { pattern: /(\.[ \t]*)[A-Za-z_]\w*/, lookbehind: true },
      punctuation: /\./,
      'class-name': entityName,
    },
  },
  directive: { pattern: /@[ \t]*[A-Za-z_]\w*/, alias: 'atrule' },
  arguments: {
    pattern: /\((?:"""(?:\\"""|[\s\S])*?"""|"(?:\\.|[^"\\\r\n])*"|[^()"])*\)/,
    greedy: true,
    inside: {
      string,
      'attr-name': /[A-Za-z_]\w*(?=\s*:)/,
      boolean: /\b(?:false|null|true)\b/,
      number: {
        pattern: /(^|[^\w.])-?(?:0|[1-9]\d*)(?![\w.])/,
        lookbehind: true,
      },
      variable: /[A-Za-z_]\w*/,
      punctuation: /[()[\]{},:]/,
    },
  },
  punctuation: /[{}()[\],:.]/,
  function: /[A-Za-z_]\w*/,
};

// The same call shape that `isograph_extract_typescript` extracts.
const isoLiteral = {
  pattern: /(iso\(\s*)`[^`]+`/,
  lookbehind: true,
  greedy: true,
  inside: {
    'template-punctuation': { pattern: /^`|`$/, alias: 'string' },
    iso: { pattern: /[\s\S]+/, inside: iso },
  },
};

export default function prismIncludeLanguages(PrismObject: PrismLib): void {
  PrismObject.languages.iso = iso;
  ['javascript', 'jsx', 'typescript', 'tsx'].forEach((language) => {
    PrismObject.languages.insertBefore(language, 'template-string', {
      'iso-literal': isoLiteral,
    });
  });
}
