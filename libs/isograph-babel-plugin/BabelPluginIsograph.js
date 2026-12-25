'use strict';

const {
  checkImport,
  checkTaggedTemplate,
  compileTag,
} = require('./compileTag');
const cosmiconfig = require('cosmiconfig');
const loadScriptConfig = require('./loadScriptConfig');

const configExplorer = cosmiconfig('isograph', {
  // The compiler has the same names in the same order.
  searchPlaces: [
    'isograph.config.json',
    'isograph.config.js',
    'isograph.config.ts',
  ],
  loaders: {
    '.json': cosmiconfig.loadJson,
    '.js': { sync: loadScriptConfig },
    '.ts': { sync: loadScriptConfig },
  },
});
/** @typedef {import("@babel/core")} babel*/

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
      'No config found. Do you have an isograph.config.json, isograph.config.js or isograph.config.ts file somewhere?',
    );
  }

  const { types } = context;
  if (types == null) {
    throw new Error(
      'BabelPluginIsograph: Expected plugin context to include "types", but got:' +
        String(context),
    );
  }

  /** @type {babel.Visitor<import('./compileTag').FileContext>} */
  const visitor = {
    ImportDeclaration(path) {
      checkImport(types, path);
    },
    TaggedTemplateExpression(path) {
      checkTaggedTemplate(types, path);
    },
    CallExpression: {
      exit(path, file) {
        const callee = path.get('callee');
        if (callee.isCallExpression()) {
          compileTag(types, callee, file);
        } else if (!path.parentPath.isCallExpression({ callee: path.node })) {
          compileTag(types, path, file);
        }
      },
    },
  };

  return {
    visitor: {
      Program(path, state) {
        path.traverse(visitor, {
          config,
          filename: state.filename,
          imports: new Map(),
        });
      },
    },
  };
};
