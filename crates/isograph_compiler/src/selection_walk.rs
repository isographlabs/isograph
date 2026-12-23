use std::collections::HashMap;

use common_lang_types::{EntityName, VariantName};
use isograph_parser::{
    ArmPattern, IsoLiteralItem, IsographResolutionNode as Node, LoadableDeclarationParent,
    ParsedIsoLiteral, SelectionBodyParent, SelectionItemParent, SelectionSetParent,
    SelectionSetPath, VariantNameWrapperParent,
};
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableKey, SelectingDeclaration, SelectionParent,
};

/// A selected name resolved on its parent, or another syntax path.
pub enum ResolvedPath<'a> {
    Field(SelectableKey),
    Variant((EntityName, VariantName)),
    Syntax(&'a Node<'a>),
}

fn body_span(parent: &SelectionBodyParent<'_>) -> Option<Span> {
    let body = match parent {
        SelectionBodyParent::Field(field) => field.inner.selection_set.as_ref()?,
        SelectionBodyParent::MatchArm(arm) => arm.inner.body.reference(),
    };
    body.as_ref().ok().map(|body| body.location)
}

fn item_span(parent: &SelectionItemParent<'_>) -> Option<Span> {
    match parent.enclosing_item() {
        Ok(selection) => set_span(selection.parent.parent.reference()),
        Err(loadable) => loadable.selection.as_ref().ok()?.location.wrap_some(),
    }
}

// Brace-delimited groups and the selection of a top-level `loadable` index the
// map. Each starts at a distinct token, even if the closing brace is missing.
fn set_span(set: &SelectionSetPath<'_>) -> Option<Span> {
    let group = match set.parent.reference() {
        SelectionSetParent::SelectableDeclaration(field) => field.inner.selection_set.as_ref()?,
        SelectionSetParent::Selection(body) => return body_span(body),
        SelectionSetParent::VariantSelection(variant) => {
            variant.inner.selection_set.as_ref().ok()?
        }
        SelectionSetParent::Item(parent) => return item_span(parent),
    };
    group.location.wrap_some()
}

pub fn for_each_resolved_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    mut visit: impl FnMut(WithSpan<ResolvedPath<'_>>),
) {
    let mut parents = HashMap::new();
    parsed.for_each_path(|path| {
        if let Some(resolved) = resolve_path(db, client, parsed, path.reference(), &mut parents) {
            visit(resolved);
        }
    });
}

fn selecting_declaration(parsed: &ParsedIsoLiteral) -> Option<SelectingDeclaration<'_>> {
    match parsed.item.as_ref().ok()?.item.item.item.reference() {
        IsoLiteralItem::Selectable(field) => SelectingDeclaration::Selectable(field).wrap_some(),
        IsoLiteralItem::Loadable(loadable) => SelectingDeclaration::Loadable(loadable).wrap_some(),
        IsoLiteralItem::Entity(_) => None,
    }
}

fn resolve_path<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    path: &'a WithSpan<Node<'a>>,
    parents: &mut HashMap<Span, SelectionParent>,
) -> Option<WithSpan<ResolvedPath<'a>>> {
    let parent_of = |item: &SelectionItemParent<'_>| parents.get(item_span(item)?.reference());
    let node = path.item.reference();
    match node {
        Node::SelectableDeclaration(field) => {
            if let Some(set) = field.inner.selection_set.as_ref() {
                parents.insert(
                    set.location,
                    SelectionParent::of_declaration(db, client, field.inner),
                );
            }
        }
        Node::LoadableDeclaration(loadable) => {
            if let LoadableDeclarationParent::Literal(_) = loadable.parent
                && let Ok(selection) = loadable.inner.selection.as_ref()
            {
                parents.insert(selection.location, SelectionParent::root());
            }
        }
        Node::Selection(selection) => {
            let parent = parent_of(selection.parent.reference())?;
            let name = selection.inner.name;
            let lookup = parent
                .lookup(db, client, name.item.0.unchecked_conversion())
                .ok()?;
            let key = lookup.key();
            if let Some(Ok(set)) = selection.inner.selection_set.as_ref()
                && let Some(declaration) = selecting_declaration(parsed)
                && let Ok(nested) = lookup.nested(db, client, declaration, selection.inner)
            {
                parents.insert(set.location, nested);
            }
            return ResolvedPath::Field(key)
                .with_span(name.location)
                .wrap_some();
        }
        Node::VariantSelection(variant) => {
            let parent = parent_of(variant.parent.reference())?;
            let entity = parent.entity_name()?;
            let name = variant.inner.name;
            if let Ok(set) = variant.inner.selection_set.as_ref()
                && let Some(payload) = parent.variant_payload(db, client, name.item.0)
            {
                parents.insert(set.location, payload);
            }
            return ResolvedPath::Variant((entity, name.item.0))
                .with_span(name.location)
                .wrap_some();
        }
        Node::MatchArm(arm) => {
            let span = body_span(arm.parent.parent.parent.reference())?;
            let parent = parents.get(span.reference())?;
            let entity = parent.entity_name()?;
            if let Ok(body) = arm.inner.body.as_ref()
                && let Ok(payload) = parent.arm_payload(db, client, arm)
            {
                parents.insert(body.location, payload);
            }
            let pattern = arm.inner.pattern.reference();
            if let ArmPattern::Variant(name) = pattern.item.reference() {
                return ResolvedPath::Variant((entity, name.0))
                    .with_span(pattern.location)
                    .wrap_some();
            }
        }
        Node::SelectionNameWrapper(_) => return None,
        Node::VariantNameWrapper(name)
            if matches!(
                name.parent,
                VariantNameWrapperParent::Selection(_) | VariantNameWrapperParent::MatchArm(_)
            ) =>
        {
            return None;
        }
        _ => {}
    }
    ResolvedPath::Syntax(node)
        .with_span(path.location)
        .wrap_some()
}
