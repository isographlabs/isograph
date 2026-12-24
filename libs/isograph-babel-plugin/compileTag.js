'use strict';

const { addDefault } = require('@babel/helper-module-imports');
const { createHash } = require('crypto');
const pathModule = require('path');
const os = require('os');

/**
 * @typedef {import("@babel/core")} babel
 * @typedef {Object} FileContext
 * @property {NonNullable<import("cosmiconfig").CosmiconfigResult>} config
 * @property {string | undefined} filename
 * @property {Map<string, string>} imports
 */

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {FileContext} file
 */
function compileTag(t, path, file) {
  const callee = path.node.callee;
  if (t.isIdentifier(callee) && callee.name === 'iso') {
    const binding = path.scope.getBinding('iso')?.path;
    if (binding != null) {
      if (
        !binding.isImportSpecifier() ||
        binding.node.importKind === 'type' ||
        binding.parentPath.isImportDeclaration({ importKind: 'type' })
      ) {
        return;
      }
      const imported = binding.node.imported;
      if (
        (t.isIdentifier(imported) ? imported.name : imported.value) !== 'iso'
      ) {
        return;
      }
    }
    const literal = parseIsoLiteral(path);
    if (literal.kind === 'Declaration') {
      const statement = path.parentPath;
      if (!statement.isExpressionStatement()) {
        throw new Error(
          literal.keyword === 'struct'
            ? 'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);'
            : 'Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);',
        );
      }
      const next = statement.key === 0 ? statement.getNextSibling().node : null;
      if (
        !statement.inList ||
        (t.isExpressionStatement(next) && t.isStringLiteral(next.expression))
      ) {
        statement.replaceWith(t.blockStatement([]));
      } else {
        statement.remove();
      }
      return;
    }
    if (literal.kind === 'Entity') {
      const call = path.parentPath;
      if (
        !call.isCallExpression({ callee: path.node }) ||
        call.node.arguments.length !== 0
      ) {
        throw new Error(
          'Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>().',
        );
      }
      call.replaceWith(call.scope.buildUndefinedNode());
      return;
    }
    switch (literal.kind) {
      case 'Loadable':
        compileImportStatement(t, path, literal.hash, file);
        break;
      case 'Field':
        if (path.parentPath.isCallExpression({ callee: path.node })) {
          const args = path.parentPath.node.arguments;
          const first = args[0];
          if (args.length !== 1 || first == null) {
            throw path.parentPath.buildCodeFrameError(
              'Invalid iso tag usage. The iso function should be passed exactly one argument.',
            );
          }
          if (!t.isSpreadElement(first)) {
            path.parentPath.replaceWith(first);
            return;
          }
        }
        path.replaceWith(
          t.arrowFunctionExpression([t.identifier('x')], t.identifier('x')),
        );
        break;
    }
  }
}

const entityRegex = /^\s*(entity|struct|enum)\s+\S/;

const loadableRegex = /^\s*(fn|loadable)\b/;

const fieldRegex =
  /^\s*field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+)[A-Za-z_][A-Za-z0-9_]*\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*[A-Za-z_]/;

/**
 * The name of the folder that the compiler writes for a loadable.
 * @param {string} raw the text between the backticks
 */
function loadableHash(raw) {
  return createHash('sha256').update(raw).digest('hex').slice(0, 16);
}

/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {
 *   | { kind: 'Entity' }
 *   | { kind: 'Declaration', keyword: 'struct' | 'enum' }
 *   | { kind: 'Field' }
 *   | { kind: 'Loadable', hash: string }
 * }
 **/
function parseIsoLiteral(path) {
  const firstArg = path.node.arguments[0];
  if (path.node.arguments.length !== 1 || firstArg == null) {
    throw new Error(
      `BabelPluginIsograph: Iso invocation require one parameter, found ${path.node.arguments.length}`,
    );
  }

  if (firstArg.type !== 'TemplateLiteral') {
    throw new Error(
      'BabelPluginIsograph: Only template literals are allowed in iso fragments.',
    );
  }

  const quasis = firstArg.quasis;
  const firstQuasi = quasis[0];
  if (quasis.length !== 1 || firstQuasi == null) {
    throw new Error(
      'BabelPluginIsograph: Substitutions are not allowed in iso fragments.',
    );
  }

  const content = firstQuasi.value.raw;
  const declaration = entityRegex.exec(content);
  if (declaration != null) {
    const keyword = declaration[1];
    if (keyword === 'struct' || keyword === 'enum') {
      return { kind: 'Declaration', keyword };
    }
    return { kind: 'Entity' };
  }
  if (loadableRegex.test(content)) {
    return { kind: 'Loadable', hash: loadableHash(content) };
  }
  if (fieldRegex.test(content)) {
    return { kind: 'Field' };
  }
  throw new Error(
    'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
  );
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {string} hash
 * @param {FileContext} file
 */
function compileImportStatement(t, path, hash, file) {
  const { config, filename, imports } = file;
  if (filename == null) {
    throw path.buildCodeFrameError(
      'The Isograph Babel plugin needs a filename to import a function.',
    );
  }
  const folder = pathModule.dirname(filename);
  const cwd = pathModule.dirname(config.filepath);
  const artifactDirectory = pathModule.join(
    cwd,
    config.config['output_directory'] ?? '.',
  );

  const fileToArtifactDir = pathModule.relative(folder, artifactDirectory);
  const artifactDirToArtifact = `/__isograph/loadables/${hash}/loadable.ts`;
  let fileToArtifact = pathModule.join(
    fileToArtifactDir,
    artifactDirToArtifact,
  );

  if (os.platform() === 'win32') {
    fileToArtifact = fileToArtifact.replace(/\\/g, '/');
  }

  // If we do not have to traverse upward, e.g. if the file is in
  // src/HomePage, and the artifact directory is src/, then fileToArtifact
  // will start with a /. require('/...') is not good, as that is treated
  // as an absolute path. It should instead be './...'. If the artifact
  // directory is below the file's folder, fileToArtifact starts with that
  // folder's name, which would be a bare specifier.
  if (fileToArtifact.startsWith('/')) {
    fileToArtifact = '.' + fileToArtifact;
  } else if (!fileToArtifact.startsWith('../')) {
    fileToArtifact = './' + fileToArtifact;
  }

  const program = path.scope.getProgramParent();
  if (program.path.isProgram() && program.path.node.sourceType === 'module') {
    let id = imports.get(fileToArtifact);
    if (id == null) {
      id = addDefault(path, fileToArtifact, { nameHint: 'loadable' }).name;
      imports.set(fileToArtifact, id);
    }

    path.replaceWith(t.identifier(id));
  } else {
    path.replaceWith(
      t.memberExpression(
        t.callExpression(t.identifier('require'), [
          t.stringLiteral(fileToArtifact),
        ]),
        t.identifier('default'),
      ),
    );
  }
}

module.exports = compileTag;
