'use strict';

const {
  checkImport,
  checkTaggedTemplate,
  compileTag,
} = require('./compileTag');
const cosmiconfig = require('cosmiconfig');
const pathModule = require('path');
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

  // `RelativePathToArtifactFolder` in the compiler is the same folder.
  const artifactFolder = pathModule.join(
    pathModule.dirname(config.filepath),
    config.config['output_directory'] ?? '.',
    '__isograph',
  );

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
    // Babel calls `pre` of every plugin before any visitor, so a plugin that
    // comes earlier in the list does not change the calls first.
    pre(file) {
      file.path.traverse(visitor, {
        artifactFolder,
        filename: this.filename,
        imports: new Map(),
      });
    },
    visitor: {},
  };
};
