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
  if (
    t.isIdentifier(callee) &&
    callee.name === 'iso' &&
    path.node.arguments != null
  ) {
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
    const { keyword, parentObjectEntityName, selectableName } =
      getParentObjectEntityNameAndSelectableName(path);
    if (keyword === 'entrypoint') {
      // This throws if the tag is invalid
      compileImportStatement(
        t,
        path,
        parentObjectEntityName,
        selectableName,
        'entrypoint',
        file,
      );
    } else if (keyword === 'field' || keyword === 'pointer') {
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
    } else {
      throw new Error(
        "Invalid iso tag usage. Expected 'entrypoint', 'field' or 'pointer'.",
      );
    }
  }
  return false;
}

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '\\s*(entrypoint|field|pointer)\\s*([^\\.\\s]+)\\.([^\\s\\(]+)',
  'm',
);

/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 **/
function getParentObjectEntityNameAndSelectableName(path) {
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
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);

  const keyword = typeAndField?.[1];
  const parentObjectEntityName = typeAndField?.[2];
  const selectableName = typeAndField?.[3];

  if (
    keyword == null ||
    parentObjectEntityName == null ||
    selectableName == null
  ) {
    throw new Error(
      'Malformed iso literal. I hope the iso compiler failed to accept this literal!',
    );
  }
  return { keyword, parentObjectEntityName, selectableName };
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
    config.config['artifact_directory'] ?? config.config['project_root'],
  );

  const fileToArtifactDir = pathModule.relative(folder, artifactDirectory);
  const artifactDirToArtifact = `__isograph/${type}/${field}/${artifactType}.ts`;
  let fileToArtifact = pathModule.join(
    fileToArtifactDir,
    artifactDirToArtifact,
  );

  if (os.platform() === 'win32') {
    fileToArtifact = fileToArtifact.replace(/\\/g, '/');
  }

  if (!fileToArtifact.startsWith('../')) {
    fileToArtifact = './' + fileToArtifact;
  }

  const programNode = path.scope.getProgramParent().path.node;
  if (t.isProgram(programNode) && programNode.sourceType === 'module') {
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
