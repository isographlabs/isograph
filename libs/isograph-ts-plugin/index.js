'use strict';

/** @type {import('typescript').server.PluginModuleFactory} */
module.exports = ({ typescript: ts }) => {
  return {
    create({ languageService }) {
      /** @type {import('typescript').LanguageService} */
      const service = Object.create(languageService);
      service.findReferences = (fileName, position) => {
        if (isoLiteralAt(languageService, fileName, position) != null) {
          return [];
        }
        return languageService.findReferences(fileName, position);
      };
      service.getRenameInfo = (fileName, position, ...options) => {
        if (isoLiteralAt(languageService, fileName, position) != null) {
          return {
            canRename: false,
            localizedErrorMessage:
              'Use Isograph to rename symbols inside an iso literal.',
          };
        }
        return languageService.getRenameInfo(fileName, position, ...options);
      };
      service.findRenameLocations = (...args) => {
        const [fileName, position] = args;
        if (isoLiteralAt(languageService, fileName, position) != null) {
          return undefined;
        }
        // TypeScript overloads the last argument as a flag or preferences.
        return Reflect.apply(
          languageService.findRenameLocations,
          languageService,
          args,
        );
      };
      service.getDocumentHighlights = (fileName, position, filesToSearch) => {
        const literal = isoLiteralAt(languageService, fileName, position);
        if (literal != null) {
          const textSpan = tokenAt(literal, position);
          if (textSpan == null) return [];
          return [
            {
              fileName,
              highlightSpans: [{ textSpan, kind: ts.HighlightSpanKind.none }],
            },
          ];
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
   * @param {import('typescript').LanguageService} languageService
   * @param {string} fileName
   * @param {number} position
   */
  function isoLiteralAt(languageService, fileName, position) {
    const program = languageService.getProgram();
    const source = program?.getSourceFile(fileName);
    if (program == null || source == null) return;

    /**
     * @param {import('typescript').Node} node
     * @returns {import('typescript').NoSubstitutionTemplateLiteral | undefined}
     */
    const visit = (node) => {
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
      const checker = program.getTypeChecker();
      const symbol = checker.getSymbolAtLocation(call.expression);
      const declaration = symbol?.declarations?.[0];
      if (
        symbol == null ||
        (symbol.flags & ts.SymbolFlags.Alias) === 0 ||
        declaration == null ||
        !ts.isImportSpecifier(declaration) ||
        (declaration.propertyName ?? declaration.name).text !== 'iso'
      ) {
        return;
      }
      const generatedIso = /(?:^|[\\/])__isograph[\\/]iso(?:\.[jt]s)?$/u;
      const path = ts.findAncestor(
        declaration,
        ts.isImportDeclaration,
      )?.moduleSpecifier;
      // The generated file may not exist until the first compilation.
      if (
        path != null &&
        ts.isStringLiteral(path) &&
        generatedIso.test(path.text)
      ) {
        return node;
      }
      const target = checker.getAliasedSymbol(symbol).declarations?.[0];
      if (
        target != null &&
        generatedIso.test(target.getSourceFile().fileName)
      ) {
        return node;
      }
    };
    return visit(source);
  }

  /**
   * @param {import('typescript').NoSubstitutionTemplateLiteral} literal
   * @param {number} position
   */
  function tokenAt(literal, position) {
    const source = literal.getSourceFile();
    const first = literal.getStart(source) + 1;
    const end = literal.end - (literal.isUnterminated === true ? 0 : 1);
    if (position < first || position >= end) return;
    const text = source.text.slice(first, end);
    const offset = position - first;
    const scanner = ts.createScanner(
      ts.ScriptTarget.Latest,
      true,
      ts.LanguageVariant.Standard,
      text,
    );
    while (scanner.getTokenEnd() <= offset) {
      const kind = scanner.scan();
      const start = scanner.getTokenStart();
      if (start > offset || kind === ts.SyntaxKind.EndOfFileToken) return;

      // Iso includes the sign in a number and allows triple-quoted strings.
      if (
        kind === ts.SyntaxKind.MinusToken &&
        /[0-9]/u.test(text.charAt(start + 1))
      ) {
        scanner.scan();
      } else if (
        kind === ts.SyntaxKind.StringLiteral &&
        text.startsWith('"""', start)
      ) {
        const quotes = /\\"""|"""/gu;
        quotes.lastIndex = start + 3;
        let match = quotes.exec(text);
        while (match != null && match[0].startsWith('\\'))
          match = quotes.exec(text);
        scanner.resetTokenState(match == null ? text.length : quotes.lastIndex);
      }
      if (scanner.getTokenEnd() > offset && kind !== ts.SyntaxKind.CommaToken) {
        return { start: first + start, length: scanner.getTokenEnd() - start };
      }
    }
  }
};
