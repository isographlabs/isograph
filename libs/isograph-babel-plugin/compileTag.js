'use strict';

const { addDefault } = require('@babel/helper-module-imports');
const pathModule = require('path');
const os = require('os');

/**
 * @typedef {import("@babel/core")} babel
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {NonNullable<import("cosmiconfig").CosmiconfigResult>} config
 */
function compileTag(t, path, config) {
  const callee = path.node.callee;
  if (t.isIdentifier(callee) && callee.name === 'iso') {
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
    const { keyword, parentObjectEntityName, selectableName } = literal;
    switch (keyword) {
      case 'entrypoint':
        compileImportStatement(
          t,
          path,
          parentObjectEntityName,
          selectableName,
          'entrypoint',
          config,
        );
        break;
      case 'field':
        if (path.parentPath.isCallExpression({ callee: path.node })) {
          const firstArg = path.parentPath.node.arguments[0];
          if (path.parentPath.node.arguments.length === 1 && firstArg != null) {
            path.parentPath.replaceWith(firstArg);
          } else {
            throw new Error(
              'Invalid iso tag usage. The iso function should be passed at most one argument.',
            );
          }
        } else {
          path.replaceWith(
            t.arrowFunctionExpression([t.identifier('x')], t.identifier('x')),
          );
        }
        break;
    }
  }
}

const entityRegex = /^\s*(entity|struct|enum)\s+\S/;

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '^\\s*(entrypoint|field)\\s+([^\\.\\s]+)\\.([^\\s\\(]+)',
);

/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'declaration', keyword: 'struct' | 'enum' } | { kind: 'selectable', keyword: 'entrypoint' | 'field', parentObjectEntityName: string, selectableName: string }}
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
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);

  const keyword = typeAndField?.[1];
  const parentObjectEntityName = typeAndField?.[2];
  const selectableName = typeAndField?.[3];

  if (
    (keyword !== 'entrypoint' && keyword !== 'field') ||
    parentObjectEntityName == null ||
    selectableName == null
  ) {
    throw new Error(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  }
  return {
    kind: 'selectable',
    keyword,
    parentObjectEntityName,
    selectableName,
  };
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {string} type
 * @param {string} field
 * @param {string} artifactType
 * @param {NonNullable<import("cosmiconfig").CosmiconfigResult>} config
 */
function compileImportStatement(t, path, type, field, artifactType, config) {
  const filename = path.state.filename;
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
    const imports = /** @type {Map<string, string>} */ (
      program.data['imports'] ??= new Map()
    );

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
