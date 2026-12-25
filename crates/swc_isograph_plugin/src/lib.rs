use isograph_config::{ISOGRAPH_FOLDER, IsographProjectConfig};
use prelude::Postfix;
use regex::Regex;
use serde::Deserialize;
use std::{
    borrow::Cow,
    fmt,
    path::{Path, PathBuf},
    sync::LazyLock,
};
use swc_atoms::Atom;
use swc_core::{
    common::{
        DUMMY_SP, Span, SyntaxContext, errors::HANDLER,
        plugin::metadata::TransformPluginMetadataContextKind,
    },
    ecma::{
        ast::*,
        visit::{Fold, FoldWith, fold_pass, noop_fold_type},
    },
    plugin::proxies::TransformPluginProgramMetadata,
};
use swc_ecma_utils::{ExprFactory, prepend_stmts, quote_ident};
use swc_plugin_macro::plugin_transform;
use swc_trace_macro::swc_trace;

use thiserror::Error;
use tracing::debug;

static OPERATION_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s*(entrypoint|field|pointer)\s*([^\.\s]+)\.([^\s\(]+)")
        .expect("OPERATION_REGEX is a valid regex")
});

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WasmConfig {
    /// Unlike native env, in WASM we can't use env::current_dir
    /// as well as `/cwd` alias. current_dir cannot resolve to actual path,
    /// `/cwd` alias won't expand to `real` path but only gives ACCESS to the cwd as
    /// mounted path, which we can't use in this case.
    /// Must be an absolute path
    pub root_dir: PathBuf,
    pub config: IsographProjectConfig,
}

#[plugin_transform]
fn isograph_plugin_transform(
    program: Program,
    metadata: TransformPluginProgramMetadata,
) -> Program {
    match plugin_setup(
        metadata.get_transform_plugin_config(),
        metadata.get_context(&TransformPluginMetadataContextKind::Filename),
    ) {
        Ok(PluginSetup {
            wasm_config: WasmConfig { root_dir, config },
            file_name,
        }) => {
            debug!("Config: {:?}", config);
            program.apply(compile_iso_literal_visitor(
                &config,
                Path::new(file_name.as_str()),
                root_dir.as_path(),
                SyntaxContext::empty().apply_mark(metadata.unresolved_mark),
            ))
        }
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
    json: Option<String>,
    file_name: Option<String>,
) -> Result<PluginSetup, PluginSetupError> {
    let json = json.ok_or(PluginSetupError::MissingPluginConfig)?;
    let wasm_config = serde_json::from_str(&json)?;
    let file_name = file_name.ok_or(PluginSetupError::MissingFileName)?;
    Ok(PluginSetup {
        wasm_config,
        file_name,
    })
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

struct IsoLiteralPass<'a> {
    root_dir: &'a Path,
    config: &'a IsographProjectConfig,
    filepath: &'a Path,
    unresolved_ctxt: SyntaxContext,
}

impl Fold for IsoLiteralPass<'_> {
    noop_fold_type!();

    fn fold_module(&mut self, module: Module) -> Module {
        let iso_ctxt = iso_import_context(module.reference()).unwrap_or(self.unresolved_ctxt);
        module.fold_with(&mut self.visitor(ArtifactReference::Import(vec![]), iso_ctxt))
    }

    fn fold_script(&mut self, script: Script) -> Script {
        script.fold_with(&mut self.visitor(
            ArtifactReference::Require(self.unresolved_ctxt),
            self.unresolved_ctxt,
        ))
    }
}

fn iso_import_context(module: &Module) -> Option<SyntaxContext> {
    module.body.iter().find_map(|item| {
        let import = item.as_module_decl()?.as_import()?;
        if import.type_only {
            return None;
        }
        import.specifiers.iter().find_map(|specifier| {
            let named = specifier.as_named()?;
            if !named.is_type_only
                && named.local.sym == "iso"
                && named
                    .imported
                    .as_ref()
                    .is_none_or(|name| name.atom().as_ref() == "iso")
            {
                named.local.ctxt.wrap_some()
            } else {
                None
            }
        })
    })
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

enum ArtifactReference {
    Import(Vec<IsographImport>),
    Require(SyntaxContext),
}

#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entrypoint', 'field' or 'pointer'.")]
    InvalidIsoKeyword,

    #[error("Invalid iso tag usage. The iso function should be passed exactly one argument.")]
    IsoFnCallRequiresOneArg,

    #[error("Iso invocation require one parameter.")]
    IsoRequiresOneArg,

    #[error("Only template literals are allowed in iso fragments.")]
    OnlyAllowedTemplateLiteral,

    #[error("Substitutions are not allowed in iso fragments.")]
    SubstitutionsNotAllowedInIsoFragments,

    #[error(
        "Cannot compute the path from this file to the entrypoint artifact. root_dir and the file name must both be absolute."
    )]
    ArtifactPathUnavailable,
}

fn show_error(span: Span, err: &IsographTransformError) {
    HANDLER.with(|handler| {
        handler.struct_span_err(span, &err.to_string()).emit();
    });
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
            specifiers: vec![ImportSpecifier::Default(ImportDefaultSpecifier {
                span: Default::default(),
                local: self.item.clone(),
            })],
            src: Box::new(self.path.clone().into()),
            type_only: false,
            with: None,
            phase: Default::default(),
        }))
    }
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
enum ArtifactType {
    Entrypoint,
    Field,
}

impl fmt::Display for ArtifactType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArtifactType::Entrypoint => f.write_str("entrypoint"),
            ArtifactType::Field => f.write_str("field"),
        }
    }
}

impl ArtifactType {
    fn from_keyword(keyword: &str) -> Option<ArtifactType> {
        match keyword {
            "entrypoint" => Some(ArtifactType::Entrypoint),
            "field" | "pointer" => Some(ArtifactType::Field),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct ValidIsographTemplateLiteral {
    pub field_type: String,
    pub field_name: String,
    pub artifact_type: ArtifactType,
}

impl ValidIsographTemplateLiteral {
    fn build_require_expr_from_path(path: &str, unresolved_ctxt: SyntaxContext) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: quote_ident!(unresolved_ctxt, "require").as_callee(),
                args: vec![
                    Lit::Str(Str {
                        span: Default::default(),
                        value: Atom::from(path),
                        raw: None,
                    })
                    .as_arg(),
                ],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
            prop: MemberProp::Ident(IdentName {
                sym: "default".into(),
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

        let artifact_directory = join_directory(
            root_dir,
            config
                .artifact_directory
                .as_ref()
                .unwrap_or(&config.project_root),
        )
        .join(ISOGRAPH_FOLDER);
        let artifact_directory = with_slashes(artifact_directory.as_path());

        debug!("artifact_directory: {:#?}", artifact_directory);

        let file_root = root(real_filepath.reference())
            .ok_or(IsographTransformError::ArtifactPathUnavailable)?;
        if root(artifact_directory.reference()) != file_root.wrap_some() {
            return IsographTransformError::ArtifactPathUnavailable.wrap_err();
        }

        let file_to_artifact_dir = pathdiff::diff_paths(artifact_directory, folder)
            .filter(|path| path.is_relative())
            .ok_or(IsographTransformError::ArtifactPathUnavailable)?;

        let file_to_artifact = PathBuf::from(format!(
            "{}/{}/{}/{}.ts",
            file_to_artifact_dir.display(),
            self.field_type,
            self.field_name,
            self.artifact_type
        ));

        let file_to_artifact = if cfg!(target_os = "windows") {
            PathBuf::from(format!("{}", file_to_artifact.display()).replace('\\', "/"))
        } else {
            file_to_artifact
        };

        let file_to_artifact = if file_to_artifact.starts_with("..") {
            file_to_artifact
        } else {
            PathBuf::from(format!("./{}", file_to_artifact.display()))
        };

        Ok(file_to_artifact)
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

#[swc_trace]
impl IsoLiteralCompilerVisitor<'_> {
    fn parse_iso_template_literal(
        expr_or_spread: &ExprOrSpread,
    ) -> Result<ValidIsographTemplateLiteral, IsographTransformError> {
        if expr_or_spread.spread.is_none()
            && let Expr::Tpl(Tpl { quasis, .. }) = &*expr_or_spread.expr
        {
            let first = if let Some((first, [])) = quasis.split_first() {
                first
            } else {
                return Err(IsographTransformError::SubstitutionsNotAllowedInIsoFragments);
            };

            return OPERATION_REGEX
                .captures_iter(first.raw.trim())
                .next()
                .and_then(|capture_group| {
                    debug!("capture_group {:?}", capture_group);
                    let artifact_type = ArtifactType::from_keyword(&capture_group[1])?;
                    Some(ValidIsographTemplateLiteral {
                        artifact_type,
                        field_type: capture_group[2].to_string(),
                        field_name: capture_group[3].to_string(),
                    })
                })
                .ok_or(IsographTransformError::InvalidIsoKeyword);
        }
        Err(IsographTransformError::OnlyAllowedTemplateLiteral)
    }

    fn handle_valid_isograph_entrypoint_literal(
        &mut self,
        iso_template_literal: ValidIsographTemplateLiteral,
    ) -> Result<Expr, IsographTransformError> {
        let file_to_artifact =
            iso_template_literal.path_for_artifact(self.filepath, self.config, self.root_dir)?;

        match &mut self.artifact_reference {
            ArtifactReference::Require(unresolved_ctxt) => {
                ValidIsographTemplateLiteral::build_require_expr_from_path(
                    &file_to_artifact.display().to_string(),
                    unresolved_ctxt.dereference(),
                )
            }
            ArtifactReference::Import(imports) => {
                let path: Atom = file_to_artifact.display().to_string().to();
                let item = if let Some(import) = imports.iter().find(|import| import.path == path) {
                    import.item.clone()
                } else {
                    let ident_name = format!(
                        "_{}__{}",
                        iso_template_literal.field_type, iso_template_literal.field_name
                    );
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

    fn compile_iso_call_statement(
        &mut self,
        iso_args: &[ExprOrSpread],
        outer_call: Option<&CallExpr>,
    ) -> Result<Expr, IsographTransformError> {
        let first = if let Some((first, [])) = iso_args.split_first() {
            first
        } else {
            return Err(IsographTransformError::IsoRequiresOneArg);
        };

        let iso_template_literal = Self::parse_iso_template_literal(first)?;

        debug!("iso_template_literal: {:#?}", iso_template_literal);

        let replace_iso = |reference: Expr| match outer_call {
            Some(call) => Expr::Call(CallExpr {
                callee: reference.as_callee(),
                ..call.clone()
            }),
            None => reference,
        };
        match iso_template_literal.artifact_type {
            ArtifactType::Entrypoint => {
                let reference =
                    self.handle_valid_isograph_entrypoint_literal(iso_template_literal)?;
                replace_iso(reference).wrap_ok()
            }
            ArtifactType::Field => match outer_call.map(|call| call.args.as_slice()) {
                Some([first]) if first.spread.is_none() => first.expr.as_ref().clone().wrap_ok(),
                Some([] | [_, _, ..]) => IsographTransformError::IsoFnCallRequiresOneArg.wrap_err(),
                None | Some([_]) => replace_iso(build_arrow_identity_expr()).wrap_ok(),
            },
        }
    }
}

/// An `iso` invocation as it appears in the tree: `iso(iso_args)` bare, or
/// `iso(iso_args)(...)` immediately called.
struct IsoCall<'a> {
    iso_args: &'a [ExprOrSpread],
    outer_call: Option<&'a CallExpr>,
    /// The span of the `iso(...)` call itself, where errors are reported.
    span: Span,
}

fn iso_call(expr: &Expr, iso_ctxt: SyntaxContext) -> Option<IsoCall<'_>> {
    let Expr::Call(call) = expr else {
        return None;
    };
    let Callee::Expr(callee) = call.callee.reference() else {
        return None;
    };
    match (**callee).reference() {
        Expr::Ident(ident) if ident.sym == "iso" && ident.ctxt == iso_ctxt => IsoCall {
            iso_args: call.args.as_slice(),
            outer_call: None,
            span: call.span,
        }
        .wrap_some(),
        Expr::Call(CallExpr {
            callee: Callee::Expr(inner_callee),
            args: iso_args,
            span: iso_span,
            ..
        }) => match (**inner_callee).reference() {
            Expr::Ident(ident) if ident.sym == "iso" && ident.ctxt == iso_ctxt => IsoCall {
                iso_args,
                outer_call: call.wrap_some(),
                span: iso_span.dereference(),
            }
            .wrap_some(),
            _ => None,
        },
        _ => None,
    }
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
    noop_fold_type!();

    fn fold_expr(&mut self, expr: Expr) -> Expr {
        if let Some(IsoCall {
            iso_args,
            outer_call,
            span,
        }) = iso_call(expr.reference(), self.iso_ctxt)
        {
            return match self.compile_iso_call_statement(iso_args, outer_call) {
                Ok(build_expr) => build_expr.fold_with(self),
                Err(err) => {
                    show_error(span, &err);
                    expr
                }
            };
        }

        expr.fold_children_with(self)
    }

    fn fold_module_items(&mut self, items: Vec<ModuleItem>) -> Vec<ModuleItem> {
        let mut items = items
            .into_iter()
            .map(|item| item.fold_children_with(self))
            .collect::<Vec<_>>();

        if let ArtifactReference::Import(imports) = &self.artifact_reference {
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
        params: vec![Pat::Ident(
            Ident::new("x".into(), DUMMY_SP, SyntaxContext::empty()).into(),
        )],
        body: Box::new(Ident::new("x".into(), DUMMY_SP, SyntaxContext::empty()).into()),
        span: DUMMY_SP,
        is_async: false,
        is_generator: false,
        return_type: None,
        type_params: None,
        ctxt: SyntaxContext::empty(),
    })
}

#[test]
fn plugin_setup_reports_missing_and_invalid_metadata() {
    assert!(matches!(
        plugin_setup(None, Some("/File.js".into())),
        Err(PluginSetupError::MissingPluginConfig)
    ));
    assert!(matches!(
        plugin_setup(Some("{}".into()), Some("/File.js".into())),
        Err(PluginSetupError::InvalidPluginConfig(_))
    ));
    let config = include_str!("../tests/fixtures/base/duplicate_entrypoint/isograph.config.json");
    let options = format!(r#"{{"root_dir":"/","config":{config}}}"#);
    assert!(matches!(
        plugin_setup(Some(options), None),
        Err(PluginSetupError::MissingFileName)
    ));
}

#[test]
fn a_spread_template_is_not_a_literal_argument() {
    let argument = ExprOrSpread {
        spread: DUMMY_SP.wrap_some(),
        expr: Expr::Tpl(Tpl {
            quasis: TplElement {
                raw: "entrypoint Query.HomeRoute".to(),
                tail: true,
                ..Default::default()
            }
            .wrap_vec(),
            ..Default::default()
        })
        .boxed(),
    };
    assert!(matches!(
        IsoLiteralCompilerVisitor::parse_iso_template_literal(argument.reference()),
        Err(IsographTransformError::OnlyAllowedTemplateLiteral)
    ));
}

#[test]
fn windows_paths_give_an_import_with_slashes() {
    let config = serde_json::from_str::<IsographProjectConfig>(
        r#"{"project_root":"src\\components","artifact_directory":"src\\gen","schema":"schema.graphql"}"#,
    )
    .expect("the config is valid");
    let entrypoint = ValidIsographTemplateLiteral {
        field_type: "Query".to_owned(),
        field_name: "HomeRoute".to_owned(),
        artifact_type: ArtifactType::Entrypoint,
    };
    assert_eq!(
        entrypoint
            .path_for_artifact(
                Path::new(r"C:\project\src\pages\Home.tsx"),
                config.reference(),
                Path::new("C:/project"),
            )
            .expect("both paths are absolute"),
        Path::new("../gen/__isograph/Query/HomeRoute/entrypoint.ts")
    );
}

#[cfg(test)]
fn path_for_home_route(
    real_filepath: &str,
    root_dir: &str,
) -> Result<PathBuf, IsographTransformError> {
    let config = serde_json::from_str::<IsographProjectConfig>(
        r#"{"project_root":"src\\components","artifact_directory":"src\\gen","schema":"schema.graphql"}"#,
    )
    .expect("the config is valid");
    ValidIsographTemplateLiteral {
        field_type: "Query".to_owned(),
        field_name: "HomeRoute".to_owned(),
        artifact_type: ArtifactType::Entrypoint,
    }
    .path_for_artifact(
        Path::new(real_filepath),
        config.reference(),
        Path::new(root_dir),
    )
}

#[test]
fn a_drive_in_another_letter_case_is_the_same_drive() {
    assert_eq!(
        path_for_home_route(r"c:\project\src\pages\Home.tsx", r"C:\project")
            .expect("both paths are absolute"),
        Path::new("../gen/__isograph/Query/HomeRoute/entrypoint.ts")
    );
}

#[test]
fn a_file_on_another_drive_cannot_reach_the_artifact() {
    assert!(matches!(
        path_for_home_route(r"D:\work\pages\Home.tsx", r"C:\project"),
        Err(IsographTransformError::ArtifactPathUnavailable)
    ));
}

#[test]
fn a_file_on_another_server_cannot_reach_the_artifact() {
    assert!(matches!(
        path_for_home_route(r"\\two\share\pages\Home.tsx", r"\\one\share"),
        Err(IsographTransformError::ArtifactPathUnavailable)
    ));
}

#[test]
fn an_absolute_windows_artifact_directory_is_not_below_the_root_dir() {
    let config = serde_json::from_str::<IsographProjectConfig>(
        r#"{"project_root":"src","artifact_directory":"C:\\gen","schema":"schema.graphql"}"#,
    )
    .expect("the config is valid");
    let entrypoint = ValidIsographTemplateLiteral {
        field_type: "Query".to_owned(),
        field_name: "HomeRoute".to_owned(),
        artifact_type: ArtifactType::Entrypoint,
    };
    assert_eq!(
        entrypoint
            .path_for_artifact(
                Path::new(r"C:\project\src\Home.tsx"),
                config.reference(),
                Path::new(r"C:\project"),
            )
            .expect("both paths are absolute"),
        Path::new("../../gen/__isograph/Query/HomeRoute/entrypoint.ts")
    );
}

#[test]
fn a_relative_windows_file_name_cannot_reach_the_artifact() {
    assert!(matches!(
        path_for_home_route(r"src\pages\Home.tsx", r"C:\project"),
        Err(IsographTransformError::ArtifactPathUnavailable)
    ));
}
