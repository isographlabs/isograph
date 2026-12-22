//! Clippy cannot ban `Ok`/`Err`/`Some` constructors (`disallowed-methods` is
//! methods, not enum variants). This walk is the enforcement.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Postfix;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{Expr, ImplItemFn, ItemConst, ItemFn, ItemStatic, Macro, Pat, TraitItemFn};

enum CtorCheck {
    Lint,
    InWrapImpl,
    /// Postfix methods cannot be called in const contexts.
    InConstItem,
}

const RUST_ROOTS: &[&str] = &[
    "crates/common_lang_types",
    "crates/graphql_schema_parser",
    "crates/iso_types",
    "crates/isograph_cli",
    "crates/isograph_config",
    "crates/isograph_lsp",
    "crates/isograph_parser",
    "crates/pico",
    "crates/prelude",
    "crates/resolve_position",
    "crates/resolve_position_macros",
    "crates/safe_peekable",
    "crates/scoped_stack",
    "crates/span",
    "crates/string_key_newtype",
    "crates/swc_isograph_plugin",
    "crates/tests",
    "crates/u64_newtypes",
];

#[test]
fn rust_sources_use_postfix_constructors() {
    let root = workspace_root();
    let mut hits = Vec::new();
    for rel in RUST_ROOTS {
        lint_files(root.join(rel), "rs", lint_rust_file, &mut hits);
    }
    assert!(
        hits.is_empty(),
        "use postfix wrappers, not Ok/Err/Some, Box::new, vec![x], or .into():\n{}",
        hits.join("\n")
    );
}

#[test]
fn pending_docs_use_postfix_constructors() {
    let root = workspace_root();
    let mut hits = Vec::new();
    lint_files(
        root.join("refactors/pending"),
        "md",
        lint_markdown_file,
        &mut hits,
    );
    assert!(
        hits.is_empty(),
        "use postfix wrappers, not Ok/Err/Some, Box::new, vec![x], or .into():\n{}",
        hits.join("\n")
    );
}

#[test]
fn the_postfix_lint_reports_an_unreadable_directory() {
    let path = workspace_root().join("Cargo.toml");
    let mut hits = Vec::new();
    lint_files(path, "rs", lint_rust_file, &mut hits);
    assert!(matches!(hits.as_slice(), [error] if error.contains("Cargo.toml")));
}

#[test]
fn some_is_allowed_in_a_const_initializer_and_not_in_a_function_body() {
    let mut hits = Vec::new();
    lint_rust_snippet(
        "snippet.rs",
        1,
        "const A: Option<u8> = Some(1);
         trait T { const B: Option<u8> = Some(2); }
         impl F { const C: Option<u8> = Some(3); }
         const fn d() -> Option<u8> { Some(4) }
         fn a() -> Option<u8> {
            let _ = const { Some(5) };
            Some(6)
         }",
        &mut hits,
    );
    assert_eq!(
        hits,
        "snippet.rs:7: Some( constructor".to_string().wrap_vec()
    );
}

#[test]
fn runtime_bodies_inside_constants_still_need_postfix_constructors() {
    let mut hits = Vec::new();
    lint_rust_snippet(
        "snippet.rs",
        1,
        "const fn make() -> fn() -> Option<u8> { || Some(1) }
         trait T { const F: fn() -> Option<u8> = identity!(|| Some(2)); }
         fn f() {
            let _ = const {
                let future = async { Some(3) };
                (future, || vec![1], Some(4))
            };
         }",
        &mut hits,
    );
    assert_eq!(
        hits,
        [
            "snippet.rs:1: Some( constructor",
            "snippet.rs:2: Some( constructor",
            "snippet.rs:5: Some( constructor",
            "snippet.rs:6: vec![x]",
        ]
    );
}

#[test]
fn the_postfix_lint_distinguishes_constructors_from_unrelated_variants() {
    let mut hits = Vec::new();
    lint_rust_snippet(
        "snippet.rs",
        1,
        "fn f() {
            Other::Ok(1); Other::Err(2); Other::Some(3);
            Ok(1); Result::Err(2); std::option::Option::Some(3);
        }",
        &mut hits,
    );
    assert_eq!(
        hits,
        [
            "snippet.rs:3: Ok( constructor",
            "snippet.rs:3: Err( constructor",
            "snippet.rs:3: Some( constructor",
        ]
    );
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/prelude sits under crates/")
        .parent()
        .expect("crates sits under the workspace root")
        .to_path_buf()
}

fn lint_files(
    root: PathBuf,
    extension: &str,
    lint: fn(&Path, &mut Vec<String>),
    hits: &mut Vec<String>,
) {
    let mut stack = root.wrap_vec();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(dir.reference())
            .inspect_err(|e| hits.push(format!("{}: failed to read: {e}", dir.display())))
        else {
            continue;
        };
        for entry in entries {
            let Ok((path, kind)) = entry
                .and_then(|entry| entry.file_type().map(|kind| (entry.path(), kind)))
                .inspect_err(|e| {
                    hits.push(format!("{}: failed to read entry: {e}", dir.display()));
                })
            else {
                continue;
            };
            if kind.is_dir() {
                if extension != "rs" || !path.ends_with("target") {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|e| e == extension) {
                lint(path.reference(), hits);
            }
        }
    }
}

fn lint_rust_file(path: &Path, hits: &mut Vec<String>) {
    let Ok(src) = fs::read_to_string(path)
        .inspect_err(|e| hits.push(format!("{}: failed to read: {e}", path.display())))
    else {
        return;
    };
    let Ok(file) = syn::parse_file(src.reference())
        .inspect_err(|e| hits.push(format!("{}: failed to parse: {e}", path.display())))
    else {
        return;
    };
    let mut collector = Collector {
        path: path.display().to_string(),
        hits,
        ctor_check: CtorCheck::Lint,
    };
    collector.visit_file(file.reference());
}

fn lint_markdown_file(path: &Path, hits: &mut Vec<String>) {
    let Ok(src) = fs::read_to_string(path)
        .inspect_err(|e| hits.push(format!("{}: failed to read: {e}", path.display())))
    else {
        return;
    };
    let display = path.display().to_string();
    let mut rest = src.as_str();
    let mut line = 1usize;
    while let Some(start) = rest.find("```") {
        line += rest[..start].bytes().filter(|&b| b == b'\n').count();
        rest = &rest[start + 3..];
        let nl = match rest.find('\n') {
            Some(i) => i,
            None => break,
        };
        let info = rest[..nl].trim();
        let lang = info
            .split(|c: char| c == ',' || c.is_whitespace())
            .next()
            .unwrap_or("");
        rest = &rest[nl + 1..];
        line += 1;
        let end = match rest.find("```") {
            Some(i) => i,
            None => break,
        };
        let body = &rest[..end];
        if matches!(lang, "rust" | "rs") && !snippet_is_external(body) {
            lint_rust_snippet(display.reference(), line, body, hits);
        }
        line += body.bytes().filter(|&b| b == b'\n').count();
        rest = &rest[end + 3..];
    }
}

fn snippet_is_external(body: &str) -> bool {
    body.lines()
        .find(|line| !line.trim().is_empty())
        .is_some_and(|line| line.trim().starts_with("// external"))
}

fn lint_rust_snippet(path: &str, start_line: usize, body: &str, hits: &mut Vec<String>) {
    let before = hits.len();
    if let Ok(file) = syn::parse_file(body) {
        let mut collector = Collector {
            path: path.to_string(),
            hits,
            ctor_check: CtorCheck::Lint,
        };
        collector.visit_file(file.reference());
        shift_new_hits(hits, before, path, start_line.saturating_sub(1));
        return;
    }
    if let Ok(item) = syn::parse_str::<syn::Item>(body) {
        let mut collector = Collector {
            path: path.to_string(),
            hits,
            ctor_check: CtorCheck::Lint,
        };
        collector.visit_item(item.reference());
        shift_new_hits(hits, before, path, start_line.saturating_sub(1));
        return;
    }
    if let Ok(expr) = syn::parse_str::<Expr>(body) {
        let mut collector = Collector {
            path: path.to_string(),
            hits,
            ctor_check: CtorCheck::Lint,
        };
        collector.visit_expr(expr.reference());
        shift_new_hits(hits, before, path, start_line.saturating_sub(1));
        return;
    }
    let wrapped = format!("fn __postfix_wrap() {{\n{body}\n}}");
    if let Ok(file) = syn::parse_file(wrapped.reference()) {
        let mut collector = Collector {
            path: path.to_string(),
            hits,
            ctor_check: CtorCheck::Lint,
        };
        collector.visit_file(file.reference());
        shift_new_hits(hits, before, path, start_line.saturating_sub(1));
        return;
    }
    scan_snippet_lines(path, start_line, body, hits);
}

fn shift_new_hits(hits: &mut [String], before: usize, path: &str, delta: usize) {
    for hit in hits.iter_mut().skip(before) {
        if let Some(adjusted) = shift_hit_line(hit, path, delta) {
            *hit = adjusted;
        }
    }
}

fn shift_hit_line(hit: &str, path: &str, delta: usize) -> Option<String> {
    let rest = hit.strip_prefix(format!("{path}:").reference())?;
    let (line, msg) = rest.split_once(": ")?;
    let n: usize = line.parse().ok()?;
    format!("{path}:{}: {msg}", n + delta).wrap_some()
}

fn scan_snippet_lines(path: &str, start_line: usize, body: &str, hits: &mut Vec<String>) {
    for (i, line) in body.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if is_pattern_line(trimmed) {
            continue;
        }
        for ctor in ["Ok(", "Err(", "Some("] {
            if trimmed.contains(ctor) {
                hits.push(format!("{path}:{}: {ctor} constructor", start_line + i));
            }
        }
    }
}

fn is_pattern_line(trimmed: &str) -> bool {
    trimmed.contains("let Ok(")
        || trimmed.contains("let Err(")
        || trimmed.contains("let Some(")
        || (trimmed.contains("Ok(") && trimmed.contains("=>") && !trimmed.contains("=> Ok("))
        || (trimmed.contains("Err(") && trimmed.contains("=>") && !trimmed.contains("=> Err("))
        || (trimmed.contains("Some(") && trimmed.contains("=>") && !trimmed.contains("=> Some("))
}

struct Collector<'a> {
    path: String,
    hits: &'a mut Vec<String>,
    ctor_check: CtorCheck,
}

impl Collector<'_> {
    fn function_check(signature: &syn::Signature) -> CtorCheck {
        if signature.constness.is_some() {
            CtorCheck::InConstItem
        } else if matches!(
            signature.ident.to_string().as_str(),
            "wrap_ok" | "wrap_err" | "wrap_some" | "boxed" | "wrap_vec" | "to" | "to_option"
        ) {
            CtorCheck::InWrapImpl
        } else {
            CtorCheck::Lint
        }
    }

    fn with_check(&mut self, check: CtorCheck, visit: impl FnOnce(&mut Self)) {
        let previous = std::mem::replace(&mut self.ctor_check, check);
        visit(self);
        self.ctor_check = previous;
    }

    fn record(&mut self, span: proc_macro2::Span, what: &str) {
        let line = span.start().line;
        let where_ = if line == 0 {
            self.path.clone()
        } else {
            format!("{}:{line}", self.path)
        };
        self.hits.push(format!("{where_}: {what}"));
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.with_check(Self::function_check(node.sig.reference()), |visitor| {
            syn::visit::visit_item_fn(visitor, node);
        });
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        self.with_check(Self::function_check(node.sig.reference()), |visitor| {
            syn::visit::visit_impl_item_fn(visitor, node);
        });
    }

    fn visit_trait_item_fn(&mut self, node: &'ast TraitItemFn) {
        self.with_check(Self::function_check(node.sig.reference()), |visitor| {
            syn::visit::visit_trait_item_fn(visitor, node);
        });
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        self.with_check(CtorCheck::InConstItem, |visitor| {
            syn::visit::visit_item_const(visitor, node);
        });
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        self.with_check(CtorCheck::InConstItem, |visitor| {
            syn::visit::visit_item_static(visitor, node);
        });
    }

    fn visit_impl_item_const(&mut self, node: &'ast syn::ImplItemConst) {
        self.with_check(CtorCheck::InConstItem, |visitor| {
            syn::visit::visit_impl_item_const(visitor, node);
        });
    }

    fn visit_trait_item_const(&mut self, node: &'ast syn::TraitItemConst) {
        self.with_check(CtorCheck::InConstItem, |visitor| {
            syn::visit::visit_trait_item_const(visitor, node);
        });
    }

    fn visit_expr_const(&mut self, node: &'ast syn::ExprConst) {
        self.with_check(CtorCheck::InConstItem, |visitor| {
            syn::visit::visit_expr_const(visitor, node);
        });
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        let check = if node.constness.is_some() {
            CtorCheck::InConstItem
        } else {
            CtorCheck::Lint
        };
        self.with_check(check, |visitor| {
            syn::visit::visit_expr_closure(visitor, node);
        });
    }

    fn visit_expr_async(&mut self, node: &'ast syn::ExprAsync) {
        self.with_check(CtorCheck::Lint, |visitor| {
            syn::visit::visit_expr_async(visitor, node);
        });
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        if let CtorCheck::Lint = self.ctor_check {
            match expr {
                Expr::Call(call) => {
                    if let Expr::Path(path) = call.func.as_ref()
                        && let Some(name) = ctor_name(path.path.reference())
                    {
                        self.record(path.path.span(), &format!("{name}( constructor"));
                    } else if is_box_new(call.func.reference()) {
                        self.record(call.func.span(), "Box::new");
                    }
                }
                Expr::MethodCall(m) if m.method == "into" && m.args.is_empty() => {
                    self.record(m.method.span(), ".into()");
                }
                _ => {}
            }
        }
        syn::visit::visit_expr(self, expr);
    }

    fn visit_pat(&mut self, _pat: &'ast Pat) {}

    fn visit_macro(&mut self, mac: &'ast Macro) {
        if let CtorCheck::InWrapImpl = self.ctor_check {
            return;
        }
        let name = mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        match name.as_str() {
            "quote" | "quote_spanned" => return,
            "matches" => {
                if let Ok(expr) = syn::parse2::<Expr>(tokens_before_comma(mac.tokens.clone())) {
                    self.visit_expr(expr.reference());
                }
                return;
            }
            "vec" if matches!(self.ctor_check, CtorCheck::Lint) => {
                if let Ok(exprs) = syn::parse2::<ExprList>(mac.tokens.clone())
                    && exprs.0.len() == 1
                    && !mac.tokens.to_string().contains(';')
                {
                    self.record(mac.path.span(), "vec![x]");
                }
                return;
            }
            _ => {}
        }
        if let Ok(exprs) = syn::parse2::<ExprList>(mac.tokens.clone()) {
            for expr in exprs.0 {
                self.visit_expr(expr.reference());
            }
        }
    }
}

struct ExprList(Vec<Expr>);

impl syn::parse::Parse for ExprList {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut exprs = Vec::new();
        while !input.is_empty() {
            if let Ok(expr) = input.parse::<Expr>() {
                exprs.push(expr);
                if input.peek(syn::Token![,]) {
                    input.parse::<syn::Token![,]>()?;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        Self(exprs).wrap_ok()
    }
}

fn tokens_before_comma(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let mut out = proc_macro2::TokenStream::new();
    for tt in tokens {
        if let proc_macro2::TokenTree::Punct(p) = tt.reference()
            && p.as_char() == ','
        {
            break;
        }
        out.extend(std::iter::once(tt));
    }
    out
}

fn is_box_new(func: &Expr) -> bool {
    let Expr::Path(path) = func else {
        return false;
    };
    let segs = path
        .path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>();
    matches!(
        segs.iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        ["Box", "new"] | ["std", "boxed", "Box", "new"]
    )
}

fn ctor_name(path: &syn::Path) -> Option<&'static str> {
    let mut segments = path.segments.iter().rev();
    let ident = segments.next()?.ident.reference();
    let owner = segments.next().map(|segment| segment.ident.reference());
    if ident == "Some" && owner.is_none_or(|name| name == "Option") {
        "Some".wrap_some()
    } else if ident == "Ok" && owner.is_none_or(|name| name == "Result") {
        "Ok".wrap_some()
    } else if ident == "Err" && owner.is_none_or(|name| name == "Result") {
        "Err".wrap_some()
    } else {
        None
    }
}
