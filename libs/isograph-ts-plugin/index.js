'use strict';

/** @type {import('typescript').server.PluginModuleFactory} */
module.exports = ({ typescript: ts }) => {
  return {
    create({ languageService }) {
      /** @type {import('typescript').LanguageService} */
      const service = Object.create(languageService);
      service.getDocumentHighlights = (fileName, position, filesToSearch) => {
        const program = languageService.getProgram();
        const source = program?.getSourceFile(fileName);
        if (
          program != null &&
          source != null &&
          isIsoLiteral(program, source, position)
        ) {
          return [];
        }
        return languageService.getDocumentHighlights(
          fileName,
          position,
          filesToSearch,
        );
      };
      return service;
    },
  };

  /**
   * @param {import('typescript').Program} program
   * @param {import('typescript').SourceFile} source
   * @param {number} position
   */
  function isIsoLiteral(program, source, position) {
    /**
     * @param {import('typescript').Node} node
     * @returns {true | undefined}
     */
    function visit(node) {
      if (position < node.pos || position >= node.end) return;
      if (!ts.isNoSubstitutionTemplateLiteral(node)) {
        return ts.forEachChild(node, visit);
      }
      const call = node.parent;
      if (
        position < node.getStart(source) ||
        !ts.isCallExpression(call) ||
        call.arguments[0] !== node ||
        !ts.isIdentifier(call.expression) ||
        call.expression.text !== 'iso'
      ) {
        return;
      }
      const declaration = program
        .getTypeChecker()
        .getSymbolAtLocation(call.expression)?.declarations?.[0];
      if (
        declaration == null ||
        !ts.isImportSpecifier(declaration) ||
        (declaration.propertyName ?? declaration.name).text !== 'iso'
      ) {
        return;
      }
      const path = ts.findAncestor(
        declaration,
        ts.isImportDeclaration,
      )?.moduleSpecifier;
      if (
        path != null &&
        ts.isStringLiteral(path) &&
        /(?:^|\/)__isograph\/iso(?:\.[jt]s)?$/u.test(path.text)
      ) {
        return true;
      }
    }
    return visit(source) != null;
  }
};
