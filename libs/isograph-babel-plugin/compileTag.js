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
 * Whether the specifier imports the value `iso`, under any local name.
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.ImportSpecifier>} specifier
 */
function importsIso(t, specifier) {
  const { imported, importKind } = specifier.node;
  return (
    importKind !== 'type' &&
    !specifier.parentPath.isImportDeclaration({ importKind: 'type' }) &&
    (t.isIdentifier(imported) ? imported.name : imported.value) === 'iso'
  );
}

/**
 * Babel has no node for parentheses. The compiler does not look inside them.
 * @param {babel.types.Node} node
 */
function isParenthesized(node) {
  return node.extra?.['parenthesized'] === true;
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath} path
 */
function isIso(t, path) {
  if (!path.isIdentifier({ name: 'iso' }) || isParenthesized(path.node)) {
    return false;
  }
  const binding = path.scope.getBinding('iso')?.path;
  return (
    binding == null || (binding.isImportSpecifier() && importsIso(t, binding))
  );
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.TaggedTemplateExpression>} path
 */
function checkTaggedTemplate(t, path) {
  if (isIso(t, path.get('tag'))) {
    throw path.buildCodeFrameError(
      'You must call the iso function with parentheses. "iso`...`" is not supported',
    );
  }
}

const generatedIsoFile = /^@iso$|(?:^|\/)__isograph\/iso(?:\.ts|\.js)?$/;

/**
 * Another package can export an unrelated function named `iso`, so only an
 * import from the generated file is a mistake.
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.ImportDeclaration>} path
 */
function checkImport(t, path) {
  if (!generatedIsoFile.test(path.node.source.value)) {
    return;
  }
  for (const specifier of path.get('specifiers')) {
    if (
      specifier.isImportSpecifier() &&
      specifier.node.local.name !== 'iso' &&
      importsIso(t, specifier)
    ) {
      throw specifier.buildCodeFrameError(
        'The iso function cannot be renamed. Import it with `import { iso }`, because Isograph finds its calls by that name.',
      );
    }
  }
}

/**
 * @param {typeof babel.types} t
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @param {FileContext} file
 */
function compileTag(t, path, file) {
  if (isIso(t, path.get('callee'))) {
    const literal = parseIsoLiteral(path);
    const parent = isParenthesized(path.node) ? null : path.parentPath;
    if (literal.kind === 'Declaration') {
      const statement = parent;
      if (statement == null || !statement.isExpressionStatement()) {
        throw path.buildCodeFrameError(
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
      const call = parent;
      if (
        call == null ||
        !call.isCallExpression({ callee: path.node }) ||
        call.node.arguments.length !== 0
      ) {
        throw path.buildCodeFrameError(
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
      case 'Field': {
        const call = parent;
        if (call == null || !call.isCallExpression({ callee: path.node })) {
          throw path.buildCodeFrameError(
            'Isograph literals must be immediately called, and passed a function',
          );
        }
        const args = call.node.arguments;
        const first = args[0];
        if (args.length !== 1 || first == null) {
          throw path.buildCodeFrameError(
            'Invalid iso tag usage. The iso function should be passed exactly one argument.',
          );
        }
        if (t.isSpreadElement(first)) {
          path.replaceWith(
            t.arrowFunctionExpression([t.identifier('x')], t.identifier('x')),
          );
        } else {
          call.replaceWith(first);
        }
        break;
      }
    }
  }
}

const entityRegex = /^\s*(entity|struct|enum)\s+\S/;

const loadableRegex = /^\s*fn\b/;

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
    throw path.buildCodeFrameError('Iso invocation require one parameter.');
  }

  if (firstArg.type !== 'TemplateLiteral' || isParenthesized(firstArg)) {
    throw path.buildCodeFrameError(
      'Only template literals are allowed in iso fragments.',
    );
  }

  const quasis = firstArg.quasis;
  const firstQuasi = quasis[0];
  if (quasis.length !== 1 || firstQuasi == null) {
    throw path.buildCodeFrameError(
      'Substitutions are not allowed in iso fragments.',
    );
  }

  const content = firstQuasi.value.raw;
  if (content.trim() === '') {
    throw path.buildCodeFrameError(
      'Expected a declaration. An isograph literal cannot be empty.',
    );
  }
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
  throw path.buildCodeFrameError(
    "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.",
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

module.exports = { checkImport, checkTaggedTemplate, compileTag };
