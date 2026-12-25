use iso_calls::{
    CallForm, IsoLiteral, IsoMistake, Keyword, iso_import, iso_literal, visit_iso_calls,
};
use isograph_config::{ISOGRAPH_FOLDER, IsographProjectConfig};
use prelude::Postfix;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use swc_core::{
    atoms::Atom,
    common::{
        DUMMY_SP, Span, SyntaxContext, errors::HANDLER,
        plugin::metadata::TransformPluginMetadataContextKind,
    },
    ecma::{
        ast::*,
        utils::{ExprFactory, StmtLike, prepend_stmts, quote_ident},
        visit::{Fold, FoldWith, fold_pass, noop_fold_type},
    },
    plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};
use thiserror::Error;

/// The plugin options: `[["@isograph/plugin-swc", { root_dir, config }]]`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WasmConfig {
    /// The absolute path of the directory holding `isograph.config.json`.
    ///
    /// Unlike native env, in WASM we can't use env::current_dir
    /// as well as `/cwd` alias. current_dir cannot resolve to actual path,
    /// `/cwd` alias won't expand to `real` path but only gives ACCESS to the cwd as
    /// mounted path, which we can't use in this case.
    root_dir: PathBuf,
    config: IsographProjectConfig,
}

#[plugin_transform]
fn isograph_plugin_transform(
    program: Program,
    metadata: TransformPluginProgramMetadata,
) -> Program {
    match plugin_setup(metadata.reference()) {
        Ok(PluginSetup {
            wasm_config: WasmConfig { root_dir, config },
            file_name,
        }) => program.apply(compile_iso_literal_visitor(
            config.reference(),
            Path::new(file_name.as_str()),
            root_dir.as_path(),
            SyntaxContext::empty().apply_mark(metadata.unresolved_mark),
        )),
        Err(error) => {
            HANDLER.with(|handler| handler.err(error.to_string().as_str()));
            program
        }
    }
}

struct PluginSetup {
    wasm_config: WasmConfig,
    file_name: String,
}

fn plugin_setup(
    metadata: &TransformPluginProgramMetadata,
) -> Result<PluginSetup, PluginSetupError> {
    let json = metadata
        .get_transform_plugin_config()
        .ok_or(PluginSetupError::MissingPluginConfig)?;
    let wasm_config = serde_json::from_str(json.as_str())?;
    let file_name = metadata
        .get_context(TransformPluginMetadataContextKind::Filename.reference())
        .ok_or(PluginSetupError::MissingFileName)?;
    PluginSetup {
        wasm_config,
        file_name,
    }
    .wrap_ok()
}

#[derive(Error, Debug)]
enum PluginSetupError {
    #[error("The Isograph SWC plugin received no options. Pass {{ root_dir, config }}.")]
    MissingPluginConfig,

    #[error("The Isograph SWC plugin options are invalid: {0}")]
    InvalidPluginConfig(#[from] serde_json::Error),

    #[error("The Isograph SWC plugin requires the name of the file being transformed.")]
    MissingFileName,
}

pub fn compile_iso_literal_visitor<'a>(
    config: &'a IsographProjectConfig,
    filepath: &'a Path,
    root_dir: &'a Path,
    unresolved_ctxt: SyntaxContext,
) -> impl Pass + 'a {
    fold_pass(IsoLiteralPass {
        config,
        filepath,
        root_dir,
        unresolved_ctxt,
    })
}

/// Picks the artifact reference from the program kind, then folds with a visitor.
struct IsoLiteralPass<'a> {
    root_dir: &'a Path,
    config: &'a IsographProjectConfig,
    filepath: &'a Path,
    unresolved_ctxt: SyntaxContext,
}

impl Fold for IsoLiteralPass<'_> {
    noop_fold_type!();

    fn fold_program(&mut self, program: Program) -> Program {
        let mut mistakes = Vec::new();
        visit_iso_calls(
            program.reference(),
            self.unresolved_ctxt,
            |call| match call {
                Ok((literal, _)) => {
                    if let CallForm::FunctionCall = literal.form
                        && Keyword::of(literal.text.raw.as_str()).is_none()
                    {
                        mistakes.push(IsoMistake {
                            span: literal.span,
                            message: UNKNOWN_KEYWORD,
                        });
                    }
                }
                Err(mistake) => mistakes.push(mistake),
            },
        );
        if mistakes.is_empty() {
            return program.fold_children_with(self);
        }
        for mistake in mistakes {
            show_error(mistake.span, mistake.message);
        }
        program
    }

    fn fold_module(&mut self, module: Module) -> Module {
        let iso_ctxt =
            iso_import(module.reference()).map_or(self.unresolved_ctxt, |import| import.context);
        module.fold_with(&mut self.visitor(ArtifactReference::Import(vec![]), iso_ctxt))
    }

    fn fold_script(&mut self, script: Script) -> Script {
        script.fold_with(&mut self.visitor(
            ArtifactReference::Require(self.unresolved_ctxt),
            self.unresolved_ctxt,
        ))
    }
}

impl<'a> IsoLiteralPass<'a> {
    fn visitor(
        &self,
        artifact_reference: ArtifactReference,
        iso_ctxt: SyntaxContext,
    ) -> IsoLiteralCompilerVisitor<'a> {
        IsoLiteralCompilerVisitor {
            root_dir: self.root_dir,
            config: self.config,
            filepath: self.filepath,
            artifact_reference,
            iso_ctxt,
        }
    }
}

/// How a loadable literal refers to its artifact.
enum ArtifactReference {
    /// Hoisted default imports, one per artifact path.
    Import(Vec<IsographImport>),
    /// `require(path).default` in place.
    Require(SyntaxContext),
}

const UNKNOWN_KEYWORD: &str =
    "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.";

#[derive(Error, Debug)]
#[error(
    "Cannot compute the path from this file to the artifact of the function. root_dir and the file name must both be absolute."
)]
struct ArtifactPathUnavailable;

fn show_error(span: Span, message: &str) {
    HANDLER.with(|handler| handler.struct_span_err(span, message).emit());
}

#[derive(Debug, Clone)]
struct IsographImport {
    path: Atom,
    item: Ident,
}

impl IsographImport {
    fn as_module_item(&self) -> ModuleItem {
        ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
            span: Default::default(),
            specifiers: ImportSpecifier::Default(ImportDefaultSpecifier {
                span: Default::default(),
                local: self.item.clone(),
            })
            .wrap_vec(),
            src: self.path.clone().to::<Str>().boxed(),
            type_only: false,
            with: None,
            phase: Default::default(),
        }))
    }
}

/// The name of the folder that the compiler writes for a loadable.
#[derive(Debug, Clone)]
struct LoadableLiteral(String);

impl LoadableLiteral {
    fn new(raw: &str) -> Self {
        let text = raw.replace("\r\n", "\n").replace('\r', "\n");
        let hash = Sha256::digest(text)
            .iter()
            .take(8)
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        Self(hash)
    }

    fn build_require_expr_from_path(path: &str, unresolved_ctxt: SyntaxContext) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: quote_ident!(unresolved_ctxt, "require").as_callee(),
                args: Lit::Str(Str {
                    span: Default::default(),
                    value: path.to(),
                    raw: None,
                })
                .as_arg()
                .wrap_vec(),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })
            .boxed(),
            prop: MemberProp::Ident(IdentName {
                sym: "default".to(),
                span: DUMMY_SP,
            }),
        })
    }

    fn path_for_artifact(
        &self,
        real_filepath: &Path,
        config: &IsographProjectConfig,
        root_dir: &Path,
    ) -> Result<PathBuf, ArtifactPathUnavailable> {
        let folder = real_filepath.parent().ok_or(ArtifactPathUnavailable)?;

        let artifact_directory = match config.output_directory.as_ref() {
            Some(output_directory) => root_dir.join(output_directory),
            None => root_dir.to_path_buf(),
        }
        .join(ISOGRAPH_FOLDER);

        // diff_paths returns the absolute path unchanged when `folder` is relative.
        let file_to_artifact_dir = pathdiff::diff_paths(artifact_directory, folder)
            .filter(|path| path.is_relative())
            .ok_or(ArtifactPathUnavailable)?;

        let file_to_artifact = PathBuf::from(format!(
            "{}/loadables/{}/loadable.ts",
            file_to_artifact_dir.display(),
            self.0,
        ));

        let file_to_artifact = if cfg!(target_os = "windows") {
            PathBuf::from(format!("{}", file_to_artifact.display()).replace('\\', "/"))
        } else {
            file_to_artifact
        };

        // A path that does not start with `../` would be a bare specifier.
        let file_to_artifact = if file_to_artifact.starts_with("..") {
            file_to_artifact
        } else {
            PathBuf::from(format!("./{}", file_to_artifact.display()))
        };

        file_to_artifact.wrap_ok()
    }
}

struct IsoLiteralCompilerVisitor<'a> {
    root_dir: &'a Path,
    config: &'a IsographProjectConfig,
    filepath: &'a Path,
    artifact_reference: ArtifactReference,
    iso_ctxt: SyntaxContext,
}

impl IsoLiteralCompilerVisitor<'_> {
    fn handle_valid_isograph_loadable_literal(
        &mut self,
        iso_template_literal: LoadableLiteral,
    ) -> Result<Expr, ArtifactPathUnavailable> {
        let file_to_artifact =
            iso_template_literal.path_for_artifact(self.filepath, self.config, self.root_dir)?;

        match &mut self.artifact_reference {
            ArtifactReference::Require(unresolved_ctxt) => {
                LoadableLiteral::build_require_expr_from_path(
                    file_to_artifact.display().to_string().reference(),
                    unresolved_ctxt.dereference(),
                )
            }
            ArtifactReference::Import(imports) => {
                let path: Atom = file_to_artifact.display().to_string().to();
                let item = if let Some(import) = imports.iter().find(|import| import.path == path) {
                    import.item.clone()
                } else {
                    let ident_name = format!("_loadable__{}", iso_template_literal.0);
                    let item = Ident::new_private(ident_name.to(), DUMMY_SP);
                    imports.push(IsographImport {
                        path,
                        item: item.clone(),
                    });
                    item
                };
                Expr::Ident(item)
            }
        }
        .wrap_ok()
    }

    /// What replaces the call of `iso` and its outer call.
    fn compile_iso_call_statement(
        &mut self,
        keyword: Keyword,
        literal: &IsoLiteral<'_>,
    ) -> Result<Expr, ArtifactPathUnavailable> {
        let replace_iso = |reference: Expr| match literal.outer_call {
            Some(call) => Expr::Call(CallExpr {
                callee: reference.as_callee(),
                ..call.clone()
            }),
            None => reference,
        };
        match keyword {
            Keyword::Entity | Keyword::Struct | Keyword::Enum => *Expr::undefined(DUMMY_SP),
            Keyword::Fn => replace_iso(self.handle_valid_isograph_loadable_literal(
                LoadableLiteral::new(literal.text.raw.as_str()),
            )?),
            Keyword::Field => match literal.outer_call.map(|call| call.args.as_slice()) {
                Some([first]) if first.spread.is_none() => first.expr.as_ref().clone(),
                _ => replace_iso(build_arrow_identity_expr()),
            },
        }
        .wrap_ok()
    }
}

fn declaration_statement(statement: &Stmt, iso_ctxt: SyntaxContext) -> Option<()> {
    let Stmt::Expr(statement) = statement else {
        return None;
    };
    let literal = iso_literal(statement.expr.reference(), iso_ctxt)?.ok()?;
    if let CallForm::TaggedTemplate = literal.form {
        return None;
    }
    match Keyword::of(literal.text.raw.as_str())? {
        Keyword::Struct | Keyword::Enum => ().wrap_some(),
        Keyword::Entity | Keyword::Field | Keyword::Fn => None,
    }
}

fn erase_declarations<T: StmtLike>(items: &mut Vec<T>, iso_ctxt: SyntaxContext) {
    let directive = |item: &T| item.as_stmt().is_some_and(Stmt::can_precede_directive);
    let prologue = items.iter().take_while(|item| directive(item)).count();
    items.retain(|item| {
        item.as_stmt()
            .and_then(|stmt| declaration_statement(stmt, iso_ctxt))
            .is_none()
    });
    if items.get(prologue).is_some_and(directive) {
        items.insert(prologue, Stmt::Block(BlockStmt::default()).to());
    }
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
    noop_fold_type!();

    fn fold_stmts(&mut self, mut statements: Vec<Stmt>) -> Vec<Stmt> {
        erase_declarations(&mut statements, self.iso_ctxt);
        statements
            .into_iter()
            .map(|statement| statement.fold_children_with(self))
            .collect()
    }

    fn fold_stmt(&mut self, statement: Stmt) -> Stmt {
        if declaration_statement(statement.reference(), self.iso_ctxt).is_some() {
            return Stmt::Block(BlockStmt::default());
        }
        statement.fold_children_with(self)
    }

    fn fold_expr(&mut self, expr: Expr) -> Expr {
        if let Some(Ok(literal)) = iso_literal(expr.reference(), self.iso_ctxt)
            && let CallForm::FunctionCall = literal.form
            && let Some(keyword) = Keyword::of(literal.text.raw.as_str())
        {
            return match self.compile_iso_call_statement(keyword, literal.reference()) {
                Ok(build_expr) => build_expr.fold_with(self),
                Err(err) => {
                    show_error(literal.span, err.to_string().as_str());
                    // On error, we keep the same expression and fail showing the error
                    expr
                }
            };
        }

        expr.fold_children_with(self)
    }

    fn fold_module_items(&mut self, mut items: Vec<ModuleItem>) -> Vec<ModuleItem> {
        erase_declarations(&mut items, self.iso_ctxt);
        let mut items = items
            .into_iter()
            .map(|item| item.fold_children_with(self))
            .collect::<Vec<_>>();

        if let ArtifactReference::Import(imports) = self.artifact_reference.reference() {
            prepend_stmts(
                &mut items,
                imports.iter().map(|import| import.as_module_item()),
            );
        }

        items
    }
}

fn build_arrow_identity_expr() -> Expr {
    Expr::Arrow(ArrowExpr {
        params: Pat::Ident(
            Ident::new("x".to::<Atom>(), DUMMY_SP, SyntaxContext::empty()).to::<BindingIdent>(),
        )
        .wrap_vec(),
        body: Ident::new("x".to::<Atom>(), DUMMY_SP, SyntaxContext::empty())
            .to::<ArrowFunctionBody>()
            .boxed(),
        span: DUMMY_SP,
        is_async: false,
        is_generator: false,
        return_type: None,
        type_params: None,
        ctxt: SyntaxContext::empty(),
    })
}
