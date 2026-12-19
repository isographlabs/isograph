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
    if (literal.kind === 'typeDeclaration') {
      const statement = path.parentPath;
      if (!statement.isExpressionStatement({ expression: path.node })) {
        throw new Error(
          'Invalid iso tag usage. A struct or enum literal is a statement: iso(`struct Name(String)`);.',
        );
      }
      statement.remove();
      return;
    }
    switch (literal.kind) {
      case 'entrypoint':
        compileImportStatement(
          t,
          path,
          literal.type,
          literal.folderName,
          'entrypoint',
          config,
        );
        break;
      case 'field':
        if (t.isCallExpression(path.parentPath.node)) {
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

const fieldRegex = /^\s*field[\s<]/;

const entrypointRegex = /^\s*entrypoint\s+([^@]*)/;

const nameRegex = /[A-Za-z_][A-Za-z0-9_]*/g;

/**
 * The type and the folder name of the artifacts of an entrypoint whose header,
 * the text after `entrypoint`, is `header`: the first name is the type, the
 * name after the period is the field, and every other name, in order, is `$`
 * followed by the name. `null` when the header has no period, or no name on
 * either side of it.
 *
 * @param {string} header
 * @returns {{ type: string, folderName: string } | null}
 */
function entrypointFolder(header) {
  const period = header.indexOf('.');
  if (period === -1) {
    return null;
  }
  const [type, ...recordArguments] =
    header.slice(0, period).match(nameRegex) ?? [];
  const [field, ...typeArguments] =
    header.slice(period + 1).match(nameRegex) ?? [];
  if (type == null || field == null) {
    return null;
  }
  return {
    type,
    folderName:
      field +
      [...recordArguments, ...typeArguments].map((name) => '$' + name).join(''),
  };
}

/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'typeDeclaration' } | { kind: 'field' } | { kind: 'entrypoint', type: string, folderName: string }}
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
    return declaration[1] === 'entity'
      ? { kind: 'entity' }
      : { kind: 'typeDeclaration' };
  }
  if (fieldRegex.test(content)) {
    return { kind: 'field' };
  }
  const header = entrypointRegex.exec(content)?.[1];
  const folder = header == null ? null : entrypointFolder(header);
  if (folder == null) {
    throw new Error(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  }
  return { kind: 'entrypoint', ...folder };
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {string} type
 * @param {string} folderName
 * @param {string} artifactType
 * @param {NonNullable<import("cosmiconfig").CosmiconfigResult>} config
 */
function compileImportStatement(
  t,
  path,
  type,
  folderName,
  artifactType,
  config,
) {
  const filename = path.state.filename;
  const folder = pathModule.dirname(filename);
  const cwd = pathModule.dirname(config.filepath);
  const artifactDirectory = pathModule.join(
    cwd,
    config.config['output_directory'] ?? '.',
  );

  const fileToArtifactDir = pathModule.relative(folder, artifactDirectory);
  const artifactDirToArtifact = `/__isograph/${type}/entrypoints/${folderName}/${artifactType}.ts`;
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
      id = addDefault(path, fileToArtifact, { nameHint: folderName }).name;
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
