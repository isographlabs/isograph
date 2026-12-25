use iso_calls::{CallForm, iso_context, iso_literal};
use isograph_config::{ISOGRAPH_FOLDER, IsographProjectConfig};
use prelude::Postfix;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    sync::LazyLock,
};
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

static LOADABLE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^fn\b").expect("LOADABLE_REGEX is a valid regex"));

static FIELD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+)",
        r"[A-Za-z_][A-Za-z0-9_]*\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*[A-Za-z_]",
    ))
    .expect("FIELD_REGEX is a valid regex")
});

static ENTITY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(entity|struct|enum)\s+\S").expect("ENTITY_REGEX is a valid regex")
});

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
        let artifact_reference = if program.is_module() {
            ArtifactReference::Import(vec![])
        } else {
            ArtifactReference::Require(self.unresolved_ctxt)
        };
        let iso_ctxt = iso_context(program.reference(), self.unresolved_ctxt);
        program.fold_children_with(&mut IsoLiteralCompilerVisitor {
            root_dir: self.root_dir,
            config: self.config,
            filepath: self.filepath,
            artifact_reference,
            iso_ctxt,
        })
    }
}

/// How a loadable literal refers to its artifact.
enum ArtifactReference {
    /// Hoisted default imports, one per artifact path.
    Import(Vec<IsographImport>),
    /// `require(path).default` in place.
    Require(SyntaxContext),
}

#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.")]
    InvalidIsoKeyword,
    #[error(
        "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
    )]
    StructNotStatement,
    #[error(
        "Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name {{ A, B }}`);"
    )]
    EnumNotStatement,

    #[error(
        "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
    )]
    EntityLiteralNotCalledWithNoArguments,

    #[error("Invalid iso tag usage. The iso function should be passed exactly one argument.")]
    IsoFnCallRequiresOneArg,

    #[error(
        "Cannot compute the path from this file to the artifact of the function. root_dir and the file name must both be absolute."
    )]
    ArtifactPathUnavailable,
}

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

/// An `iso` literal, by keyword.
#[derive(Debug, Clone)]
enum IsoLiteral {
    /// `entity Owner`: its call, `iso(...)<BackingType>()`, is replaced with `undefined`.
    Entity,
    Declaration(Declaration),
    /// `field Type.name`: its call is replaced with the call's argument.
    Field,
    /// `fn`: replaced with a reference to its artifact. A call
    /// of it stays.
    Loadable(LoadableLiteral),
}

#[derive(Debug, Clone)]
enum Declaration {
    Struct,
    Enum,
}

impl IsoLiteral {
    fn parse(raw: &str) -> Option<IsoLiteral> {
        let text = if raw.contains('\u{feff}') {
            Cow::Owned(raw.replace('\u{feff}', " "))
        } else {
            Cow::Borrowed(raw)
        };
        let text = text.trim();
        if let Some(captures) = ENTITY_REGEX.captures(text) {
            return match &captures[1] {
                "entity" => IsoLiteral::Entity.wrap_some(),
                "struct" => IsoLiteral::Declaration(Declaration::Struct).wrap_some(),
                "enum" => IsoLiteral::Declaration(Declaration::Enum).wrap_some(),
                _ => None,
            };
        }
        if LOADABLE_REGEX.is_match(text) {
            IsoLiteral::Loadable(LoadableLiteral::new(raw)).wrap_some()
        } else if FIELD_REGEX.is_match(text) {
            IsoLiteral::Field.wrap_some()
        } else {
            None
        }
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
    ) -> Result<PathBuf, IsographTransformError> {
        let real_filepath = with_slashes(real_filepath);
        let folder = real_filepath
            .parent()
            .ok_or(IsographTransformError::ArtifactPathUnavailable)?;

        let artifact_directory = match config.output_directory.as_ref() {
            Some(output_directory) => join_directory(root_dir, output_directory),
            None => root_dir.to_path_buf(),
        }
        .join(ISOGRAPH_FOLDER);
        let artifact_directory = with_slashes(artifact_directory.reference());

        let file_root = root(real_filepath.reference())
            .ok_or(IsographTransformError::ArtifactPathUnavailable)?;
        if root(artifact_directory.reference()) != file_root.wrap_some() {
            return IsographTransformError::ArtifactPathUnavailable.wrap_err();
        }

        let file_to_artifact_dir = pathdiff::diff_paths(artifact_directory, folder)
            .filter(|path| path.is_relative())
            .ok_or(IsographTransformError::ArtifactPathUnavailable)?;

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

/// Replaces each `\` in an absolute Windows path, and writes its drive in
/// upper case. The plugin runs as WebAssembly, where `Path` splits only at
/// `/` and compares `c:` with `C:` as two names, also when SWC runs on Windows.
fn with_slashes(path: &Path) -> Cow<'_, Path> {
    match path.as_os_str().as_encoded_bytes() {
        [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic() => {
            let mut path = path.to_string_lossy().replace('\\', "/");
            path[..1].make_ascii_uppercase();
            PathBuf::from(path).to()
        }
        [b'\\', b'\\', ..] => PathBuf::from(path.to_string_lossy().replace('\\', "/")).to(),
        _ => path.to(),
    }
}

/// `Path::join`, which in WebAssembly does not know that a directory such as
/// `D:\gen` is absolute.
fn join_directory(root_dir: &Path, directory: &Path) -> PathBuf {
    let directory = with_slashes(directory);
    match root(directory.reference()) {
        Some(_) => directory.into_owned(),
        None => root_dir.join(directory),
    }
}

/// Where an absolute path starts, after `with_slashes`.
#[derive(PartialEq)]
enum Root<'a> {
    Slash,
    Drive(u8),
    /// The names of the server and the share in `//server/share`.
    Share([Option<&'a [u8]>; 2]),
}

/// A relative path has no root, whatever `Path::is_absolute` says about it.
fn root(path: &Path) -> Option<Root<'_>> {
    match path.as_os_str().as_encoded_bytes() {
        [b'/', b'/', names @ ..] => {
            let mut names = names.split(|byte| *byte == b'/');
            Root::Share([names.next(), names.next()]).wrap_some()
        }
        [b'/', ..] => Root::Slash.wrap_some(),
        [drive, b':', b'/', ..] if drive.is_ascii_alphabetic() => {
            Root::Drive(drive.to_ascii_uppercase()).wrap_some()
        }
        _ => None,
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
    ) -> Result<Expr, IsographTransformError> {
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
        text: &str,
        outer_call: Option<&CallExpr>,
    ) -> Result<Expr, IsographTransformError> {
        let replace_iso = |reference: Expr| match outer_call {
            Some(call) => Expr::Call(CallExpr {
                callee: reference.as_callee(),
                ..call.clone()
            }),
            None => reference,
        };
        match IsoLiteral::parse(text).ok_or(IsographTransformError::InvalidIsoKeyword)? {
            IsoLiteral::Declaration(declaration) => match declaration {
                Declaration::Struct => IsographTransformError::StructNotStatement.wrap_err(),
                Declaration::Enum => IsographTransformError::EnumNotStatement.wrap_err(),
            },
            IsoLiteral::Entity => match outer_call.map(|call| call.args.as_slice()) {
                // iso(...)()
                Some([]) => (*Expr::undefined(DUMMY_SP)).wrap_ok(),
                // iso(...) or iso(...)(first_arg)
                None | Some([_, ..]) => {
                    IsographTransformError::EntityLiteralNotCalledWithNoArguments.wrap_err()
                }
            },
            IsoLiteral::Loadable(iso_template_literal) => {
                let reference =
                    self.handle_valid_isograph_loadable_literal(iso_template_literal)?;
                replace_iso(reference).wrap_ok()
            }
            IsoLiteral::Field => match outer_call.map(|call| call.args.as_slice()) {
                Some([first]) if first.spread.is_none() => first.expr.as_ref().clone().wrap_ok(),
                Some([] | [_, _, ..]) => IsographTransformError::IsoFnCallRequiresOneArg.wrap_err(),
                None | Some([_]) => replace_iso(build_arrow_identity_expr()).wrap_ok(),
            },
        }
    }
}

fn declaration_statement(statement: &Stmt, iso_ctxt: SyntaxContext) -> Option<()> {
    let Stmt::Expr(statement) = statement else {
        return None;
    };
    let iso_calls::IsoLiteral {
        text,
        form: CallForm::FunctionCall,
        outer_call: None,
        ..
    } = iso_literal(statement.expr.reference(), iso_ctxt)?.ok()?
    else {
        return None;
    };
    matches!(
        IsoLiteral::parse(text.raw.as_str()),
        Some(IsoLiteral::Declaration(_))
    )
    .to_option()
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
        match iso_literal(expr.reference(), self.iso_ctxt) {
            Some(Ok(iso_calls::IsoLiteral {
                span,
                text,
                form: CallForm::FunctionCall,
                outer_call,
            })) => match self.compile_iso_call_statement(text.raw.as_str(), outer_call) {
                Ok(build_expr) => build_expr.fold_with(self),
                Err(err) => {
                    show_error(span, err.to_string().as_str());
                    // On error, we keep the same expression and fail showing the error
                    expr
                }
            },
            Some(Err(mistake)) => {
                show_error(mistake.span, mistake.message);
                expr
            }
            Some(Ok(iso_calls::IsoLiteral {
                form: CallForm::TaggedTemplate,
                ..
            }))
            | None => expr.fold_children_with(self),
        }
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
