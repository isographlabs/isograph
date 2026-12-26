'use strict';

const { addDefault } = require('@babel/helper-module-imports');
const cosmiconfig = require('cosmiconfig');
const pathModule = require('path');
const compileFile = require('./isoCompiler');
const loadScriptConfig = require('./loadScriptConfig');

/**
 * @typedef {import("@babel/core")} babel
 * @typedef {import("./isoCompiler").Range} Range
 */

const JSON_CONFIG = 'isograph.config.json';
const JS_CONFIG = 'isograph.config.js';
const TS_CONFIG = 'isograph.config.ts';

/** The name of the generated function. */
const ISO = 'iso';

const configExplorer = cosmiconfig('isograph', {
  // The compiler has the same names in the same order.
  searchPlaces: [JSON_CONFIG, JS_CONFIG, TS_CONFIG],
  // Rust reads the text of a config and reports its mistakes.
  ignoreEmptySearchPlaces: false,
  loaders: {
    '.json': { sync: (_, text) => ({ text }) },
    '.js': { sync: (filepath) => ({ text: loadScriptConfig(filepath) }) },
    '.ts': { sync: (filepath) => ({ text: loadScriptConfig(filepath) }) },
  },
});

/**
 * @typedef {Object} Context
 * @property  {typeof babel.types} [types]
 * */

/**
 * @typedef {Object} Options
 * @property  {string} [searchFrom]
 * */

/**
 * @param {Context} context
 * @param {Options} options
 * @returns {babel.PluginObj} */
module.exports = function BabelPluginIsograph(context, options) {
  const config = configExplorer.searchSync(options.searchFrom);
  if (config == null) {
    throw new Error(
      `No config found. Do you have an ${JSON_CONFIG}, ${JS_CONFIG} or ${TS_CONFIG} file somewhere?`,
    );
  }

  const { types } = context;
  if (types == null) {
    throw new Error(
      'BabelPluginIsograph: Expected plugin context to include "types", but got:' +
        String(context),
    );
  }

  return {
    // Babel calls `pre` of every plugin before any visitor, so a plugin that
    // comes earlier in the list does not change the calls first.
    pre(file) {
      const { filename } = this;
      const program = file.path;
      if (filename == null) {
        throw new Error(
          'The Isograph Babel plugin needs the name of the file.',
        );
      }
      if (file.code === '' && program.node.body.length > 0) {
        throw new Error(
          'The Isograph Babel plugin needs the text of the file. Pass it to transformFromAst.',
        );
      }
      const compiled = compileFile(
        {
          // Vite passes names such as `/src/C.tsx?split`.
          filename: filename.replace(/(\.[cm]?[jt]sx?)\?.*$/s, '$1'),
          root: pathModule.dirname(config.filepath),
          config: config.isEmpty === true ? '' : config.config['text'],
        },
        file.code,
      );
      switch (compiled.kind) {
        case 'Replacements':
          replaceCalls(types, program, file.code, compiled.value);
          break;
        case 'Mistake':
          throw errorAt(
            program,
            file.code,
            compiled.value.range,
            compiled.value.message,
          );
        case 'SyntaxError':
          // Only Babel can parse some files, and most of them do not call
          // `iso`.
          if (callsIso(types, program.node)) {
            throw errorAt(
              program,
              file.code,
              compiled.value.range,
              compiled.value.message,
            );
          }
          break;
        case 'InvalidConfig':
          throw new Error(`${config.filepath}: ${compiled.value}`);
      }
    },
    visitor: {},
  };
};

/**
 * @param {typeof babel.types} t
 * @param {babel.types.Program} program
 */
function callsIso(t, program) {
  let calls = false;
  t.traverseFast(program, (node) => {
    calls ||=
      // `import { iso as other }`
      (t.isImportSpecifier(node) &&
        t.isIdentifier(node.imported, { name: ISO }) &&
        node.local.name !== ISO) ||
      (t.isCallExpression(node) &&
        t.isIdentifier(node.callee, { name: ISO })) ||
      (t.isTaggedTemplateExpression(node) &&
        t.isIdentifier(node.tag, { name: ISO }));
  });
  return calls;
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.Program>} program
 * @param {string} code
 * @param {ReadonlyArray<import("./isoCompiler").ReplacedCall>} calls
 */
function replaceCalls(t, program, code, calls) {
  if (calls.length === 0) {
    return;
  }
  /** @param {{ start?: number | null, end?: number | null }} range */
  const key = ({ start, end }) => `${start}:${end}`;
  const replacements = new Map(
    calls.map(({ call, replacement }) => [key(call), replacement]),
  );
  /** @type {Set<string>} */
  const replaced = new Set();
  /** @type {Map<string, babel.types.Identifier>} */
  const imports = new Map();

  program.traverse({
    CallExpression: {
      exit(call) {
        const replacement = replacements.get(key(call.node));
        if (replacement == null) {
          return;
        }
        replaced.add(key(call.node));
        switch (replacement.kind) {
          case 'Undefined':
            call.replaceWith(call.scope.buildUndefinedNode());
            break;
          case 'NoStatement':
            removeStatement(t, call.parentPath);
            break;
          case 'Argument':
            call.replaceWith(
              /** @type {babel.types.Expression} */ (call.node.arguments[0]),
            );
            break;
          case 'Identity':
            call.replaceWith(
              t.arrowFunctionExpression([t.identifier('x')], t.identifier('x')),
            );
            break;
          case 'Loadable': {
            const path = replacement.value;
            if (program.node.sourceType !== 'module') {
              call.replaceWith(
                t.memberExpression(
                  t.callExpression(t.identifier('require'), [
                    t.stringLiteral(path),
                  ]),
                  t.identifier('default'),
                ),
              );
              break;
            }
            const loadable =
              imports.get(path) ??
              addDefault(call, path, { nameHint: 'loadable' });
            imports.set(path, loadable);
            call.replaceWith(t.cloneNode(loadable));
            break;
          }
        }
      },
    },
  });

  const missing = calls.find(({ call }) => !replaced.has(key(call)));
  if (missing != null) {
    throw errorAt(
      program,
      code,
      missing.call,
      'The Isograph Babel plugin cannot find this call in the syntax tree of Babel. Another plugin changed the file before it.',
    );
  }
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath} statement
 */
function removeStatement(t, statement) {
  // A string after the removed statement would become a directive.
  const next = statement.key === 0 ? statement.getNextSibling().node : null;
  if (
    !statement.inList ||
    (t.isExpressionStatement(next) && t.isStringLiteral(next.expression))
  ) {
    statement.replaceWith(t.blockStatement([]));
  } else {
    statement.remove();
  }
}

/**
 * @param {babel.NodePath} program
 * @param {string} code
 * @param {Range} range
 * @param {string} message
 */
function errorAt(program, code, range, message) {
  /** @param {number} position */
  const location = (position) => {
    const lineBreaks = [
      ...code.slice(0, position).matchAll(/\r\n|[\n\r\u2028\u2029]/g),
    ];
    const last = lineBreaks.at(-1);
    return {
      line: lineBreaks.length + 1,
      column: position - (last == null ? 0 : last.index + last[0].length),
    };
  };
  const loc = { start: location(range.start), end: location(range.end) };
  return program.hub.buildError(
    /** @type {babel.types.Node} */ (/** @type {unknown} */ ({ loc })),
    message,
    SyntaxError,
  );
}
