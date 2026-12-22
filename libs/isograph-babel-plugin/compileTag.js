'use strict';

const { addDefault } = require('@babel/helper-module-imports');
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
    if (literal.kind === 'declaration') {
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
    if (literal.kind === 'entity') {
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
      case 'entrypoint':
        compileImportStatement(
          t,
          path,
          literal.parentObjectEntityName,
          literal.selectableName,
          'entrypoint',
          file,
        );
        break;
      case 'field':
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

const operationRegex =
  /^\s*(?:(entrypoint)\s+|field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+))([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*([A-Za-z_][A-Za-z0-9_]*)\s*(<[A-Za-z0-9_,<>\s]+>)?/;

/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {
 *   | { kind: 'entity' }
 *   | { kind: 'declaration', keyword: 'struct' | 'enum' }
 *   | { kind: 'field' }
 *   | { kind: 'entrypoint', parentObjectEntityName: string,
 *       selectableName: string }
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
      return { kind: 'declaration', keyword };
    }
    return { kind: 'entity' };
  }
  const operation = operationRegex.exec(content);
  if (operation == null || operation[2] == null || operation[4] == null) {
    throw new Error(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  }
  if (operation[1] == null) {
    return { kind: 'field' };
  }
  const names = [operation[3], operation[5]].flatMap(
    (args) => args?.match(/[A-Za-z_][A-Za-z0-9_]*/g) ?? [],
  );
  return {
    kind: 'entrypoint',
    parentObjectEntityName: operation[2],
    selectableName: [operation[4], ...names].join('$'),
  };
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {string} type
 * @param {string} field
 * @param {string} artifactType
 * @param {FileContext} file
 */
function compileImportStatement(t, path, type, field, artifactType, file) {
  const { config, filename, imports } = file;
  if (filename == null) {
    throw path.buildCodeFrameError(
      'The Isograph Babel plugin needs a filename to import an entrypoint.',
    );
  }
  const folder = pathModule.dirname(filename);
  const cwd = pathModule.dirname(config.filepath);
  const artifactDirectory = pathModule.join(
    cwd,
    config.config['output_directory'] ?? '.',
  );

  const fileToArtifactDir = pathModule.relative(folder, artifactDirectory);
  const artifactDirToArtifact = `/__isograph/${type}/entrypoints/${field}/${artifactType}.ts`;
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
      id = addDefault(path, fileToArtifact, { nameHint: field }).name;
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
