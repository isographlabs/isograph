use std::collections::{HashMap, HashSet};
use std::mem;

use common_lang_types::EntityName;
use intern::Lookup;
use prelude::Postfix;
use swc_common::DUMMY_SP;
use swc_ecma_ast::{
    BindingIdent, Decl, Id, Ident, ModuleItem, Stmt, TsEntityName, TsTupleElement, TsType,
    TsTypeAliasDecl, TsTypeParam, TsTypeParamDecl, TsTypeParamInstantiation, TsTypeQuery,
    TsTypeRef,
};
use swc_ecma_visit::{Visit, VisitMut, VisitMutWith, VisitWith};

use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::imports::{LocalName, ModuleImports};

// dprint overflows on deep nesting. TypeScript's variance checker can
// overflow on chains of aliases if we extract every level.
const MAX_INLINE_DEPTH: usize = 12;

pub(super) fn extract_shared_types(
    body: &mut [ModuleItem],
    names: &mut ModuleImports,
) -> Result<Vec<ModuleItem>, IdentifierError> {
    let mut bindings = Bindings::default();
    body.visit_with(&mut bindings);
    let mut extraction = Extraction {
        bindings,
        names,
        depth: 0,
        aliases: Vec::new(),
        references: HashMap::new(),
        error: None,
    };
    body.iter_mut().try_for_each(|item| {
        item.visit_mut_with(&mut extraction);
        extraction.error.take().map_or_else(|| ().wrap_ok(), Err)
    })?;
    if extraction.aliases.is_empty() {
        return Vec::new().wrap_ok();
    }
    // A repeated parent contributes one use of each child.
    let mut uses = Uses::default();
    body.visit_with(&mut uses);
    extraction
        .aliases
        .iter()
        .for_each(|alias| alias.visit_with(&mut uses));
    // Children precede their parents. Each inlined body moves to its only
    // reference, whose type arguments are the original parameter names.
    let mut entities = extraction.names.type_entities().collect::<HashMap<_, _>>();
    let mut inline = Inline::default();
    let mut aliases = Vec::new();
    for mut alias in extraction.aliases {
        inline.depth = 0;
        alias.type_ann.visit_mut_with(&mut inline);
        let id = alias.id.to_id();
        if matches!(uses.0.get(&id), Some(1)) && inline.depth <= MAX_INLINE_DEPTH {
            inline.types.insert(id, (alias.type_ann, inline.depth));
        } else {
            let name = alias_name(alias.type_ann.as_ref(), aliases.len(), names, &mut entities)?;
            alias.id = super::ident(name.reference());
            inline.names.insert(id, alias.id.clone());
            aliases.push(ModuleItem::Stmt(Stmt::Decl(Decl::TsTypeAlias(
                alias.boxed(),
            ))));
        }
    }
    for item in body {
        item.visit_mut_with(&mut inline);
    }
    aliases.wrap_ok()
}

fn alias_name(
    ty: &TsType,
    index: usize,
    names: &mut ModuleImports,
    entities: &mut HashMap<&'static str, EntityName>,
) -> Result<Identifier, IdentifierError> {
    let mut referenced = ReferencedEntity {
        entities,
        entity: None,
    };
    ty.visit_with(&mut referenced);
    let suffix = match (referenced.entity, ty) {
        (Some(entity), _) => entity.lookup().wrap_some(),
        (None, TsType::TsTypeRef(reference)) => match &reference.type_name {
            TsEntityName::Ident(name) => name.sym.as_ref().wrap_some(),
            TsEntityName::TsQualifiedName(name) => name.right.sym.as_ref().wrap_some(),
        },
        (None, _) => None,
    };
    let suffix = suffix.map(PropertyName::try_from).transpose()?;
    let name = names.identifier(LocalName::LocalType((index, suffix)))?;
    if let Some(entity) = referenced.entity {
        entities.insert(name.as_str(), entity);
    }
    name.wrap_ok()
}

struct ReferencedEntity<'a> {
    entities: &'a HashMap<&'static str, EntityName>,
    entity: Option<EntityName>,
}

// A payload identifies the data more precisely than its wrapper.
impl Visit for ReferencedEntity<'_> {
    fn visit_ts_type_ref(&mut self, reference: &TsTypeRef) {
        reference.type_params.visit_with(self);
        reference.type_name.visit_with(self);
    }

    fn visit_ts_type_query(&mut self, query: &TsTypeQuery) {
        query.type_args.visit_with(self);
        query.expr_name.visit_with(self);
    }

    fn visit_ts_entity_name(&mut self, name: &TsEntityName) {
        if self.entity.is_none()
            && let TsEntityName::Ident(name) = name
        {
            self.entity = self.entities.get(name.sym.as_ref()).copied();
        }
    }
}

#[derive(Default)]
struct Bindings {
    parameters: HashMap<Id, (usize, TsTypeParam)>,
    locals: HashSet<Id>,
}

impl Visit for Bindings {
    fn visit_ts_type_param(&mut self, param: &TsTypeParam) {
        if param.constraint.is_some() {
            self.locals.insert(param.name.to_id());
        } else {
            let index = self.parameters.len();
            self.parameters
                .entry(param.name.to_id())
                .or_insert_with(|| (index, param.clone()));
        }
        param.visit_children_with(self);
    }

    fn visit_ts_tuple_element(&mut self, element: &TsTupleElement) {
        // SWC uses a binding pattern for a tuple label, but a label binds
        // neither a type nor a value.
        element.ty.visit_with(self);
    }

    fn visit_binding_ident(&mut self, binding: &BindingIdent) {
        self.locals.insert(binding.id.to_id());
        binding.visit_children_with(self);
    }
}

fn minimum_depth(ty: &TsType) -> Option<usize> {
    let width = match ty {
        TsType::TsTypeLit(object) => object.members.len(),
        TsType::TsTypeRef(reference) => {
            let args = reference.type_params.as_ref()?;
            // Aliasing ReturnType<typeof ...> at each step can exhaust
            // TypeScript's variance checker even on short input types.
            if args.params.iter().any(|arg| arg.is_ts_type_query()) {
                return None;
            }
            args.params.len()
        }
        _ => return None,
    };
    if width > 1 { 1 } else { 2 }.wrap_some()
}

struct Extraction<'a> {
    bindings: Bindings,
    names: &'a mut ModuleImports,
    depth: usize,
    aliases: Vec<TsTypeAliasDecl>,
    references: HashMap<TsType, TsTypeRef>,
    error: Option<IdentifierError>,
}

impl VisitMut for Extraction<'_> {
    fn visit_mut_ts_type_alias_decl(&mut self, alias: &mut TsTypeAliasDecl) {
        // A recursive alias must keep its outer constructor.
        alias.type_params.visit_mut_with(self);
        alias.type_ann.as_mut().visit_mut_children_with(self);
    }

    fn visit_mut_ts_type(&mut self, ty: &mut TsType) {
        let siblings = mem::take(&mut self.depth);
        ty.visit_mut_children_with(self);
        if let Some(minimum) = minimum_depth(ty)
            && self.depth >= minimum
        {
            if let Some(reference) = self.references.get(ty) {
                *ty = TsType::TsTypeRef(reference.clone());
            } else if let Err(error) = self.extract(ty) {
                self.error = error.wrap_some();
            }
        }
        self.depth = siblings.max(self.depth + 1);
    }
}

impl Extraction<'_> {
    fn extract(&mut self, ty: &mut TsType) -> Result<(), IdentifierError> {
        let mut references = References::default();
        ty.visit_with(&mut references);
        if references.bound.is_some() || !references.names.is_disjoint(&self.bindings.locals) {
            return ().wrap_ok();
        }
        let mut params = references
            .names
            .iter()
            .filter_map(|id| self.bindings.parameters.get(id))
            .collect::<Vec<_>>();
        params.sort_unstable_by_key(|(index, _)| index.dereference());
        let name = self
            .names
            .identifier(LocalName::LocalType((self.aliases.len(), None)))?;
        let (type_params, args) = if params.is_empty() {
            (None, None)
        } else {
            let params = params
                .into_iter()
                .map(|(_, param)| param.clone())
                .collect::<Vec<_>>();
            let args = params
                .iter()
                .map(|param| {
                    TsType::TsTypeRef(TsTypeRef {
                        span: DUMMY_SP,
                        type_name: TsEntityName::Ident(param.name.clone()),
                        type_params: None,
                    })
                    .boxed()
                })
                .collect();
            (
                TsTypeParamDecl {
                    span: DUMMY_SP,
                    params,
                }
                .boxed()
                .wrap_some(),
                TsTypeParamInstantiation {
                    span: DUMMY_SP,
                    params: args,
                }
                .boxed()
                .wrap_some(),
            )
        };
        let id = super::ident(name.reference());
        let reference = TsTypeRef {
            span: DUMMY_SP,
            type_name: TsEntityName::Ident(id.clone()),
            type_params: args,
        };
        let original = mem::replace(ty, TsType::TsTypeRef(reference.clone()));
        let alias = TsTypeAliasDecl {
            span: DUMMY_SP,
            declare: false,
            id,
            type_params,
            type_ann: original.boxed(),
        };
        self.references
            .insert(alias.type_ann.as_ref().clone(), reference);
        self.aliases.push(alias);
        ().wrap_ok()
    }
}

#[derive(Default)]
struct References {
    names: HashSet<Id>,
    bound: Option<()>,
}

impl Visit for References {
    fn visit_ts_entity_name(&mut self, name: &TsEntityName) {
        if let TsEntityName::Ident(ident) = name {
            self.names.insert(ident.to_id());
        }
        name.visit_children_with(self);
    }

    fn visit_ts_type_param_decl(&mut self, _: &TsTypeParamDecl) {
        self.bound = ().wrap_some();
    }
}

#[derive(Default)]
struct Uses(HashMap<Id, usize>);

impl Visit for Uses {
    fn visit_ts_type_ref(&mut self, reference: &TsTypeRef) {
        if let TsEntityName::Ident(ident) = &reference.type_name {
            *self.0.entry(ident.to_id()).or_default() += 1;
        }
        reference.visit_children_with(self);
    }
}

#[derive(Default)]
struct Inline {
    names: HashMap<Id, Ident>,
    types: HashMap<Id, (Box<TsType>, usize)>,
    depth: usize,
}

impl VisitMut for Inline {
    fn visit_mut_ts_type(&mut self, ty: &mut TsType) {
        if let TsType::TsTypeRef(reference) = ty
            && let TsEntityName::Ident(ident) = &mut reference.type_name
        {
            if let Some((body, depth)) = self.types.remove(&ident.to_id()) {
                *ty = *body;
                self.depth = self.depth.max(depth);
                return;
            }
            if let Some(name) = self.names.get(&ident.to_id()) {
                ident.clone_from(name);
            }
        }
        let siblings = mem::take(&mut self.depth);
        ty.visit_mut_children_with(self);
        self.depth = siblings.max(self.depth + 1);
    }
}
