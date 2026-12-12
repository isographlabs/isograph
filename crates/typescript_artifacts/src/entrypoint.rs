use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredEntrypoint, DeclaredFieldTarget, ReaderSelectionKind,
};
use prelude::Postfix;

use crate::ArtifactError;
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, ExportDefault, Expression, Import, ImportKind,
    ImportSpecifier, TypeScriptItem, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{
    DISPOSABLE_TYPES, ENTRYPOINT, EXECUTION_PLAN, EXECUTION_PLAN_FILE, OUTPUT_TYPE, RUNTIME,
    artifact_path, entity_alias, same_folder, source_from_field_folder,
};
use crate::param_type::{selected_output_type_name, selected_type};
use crate::project::Project;

const RECORD: &str = "record";

/// `<E>/<f>/entrypoint.ts`: runs the entrypoint's plan on the root record the caller passes.
/// It returns what a selection of the entrypoint's field without braces reads.
pub(crate) fn entrypoint_module(
    project: &Project<'_>,
    entrypoint: &DeclaredEntrypoint,
) -> Result<TypeScriptModule, ArtifactError> {
    let entity = project.entity(entrypoint.field.entity)?;
    let entity_type = entity_alias(entity.name);
    let selected = match project.field(entrypoint.field)?.target {
        DeclaredFieldTarget::Opaque => ReaderSelectionKind::Opaque,
        DeclaredFieldTarget::To(_) => ReaderSelectionKind::WithoutSelectionSet,
    };
    TypeScriptModule {
        path: ArtifactPath(artifact_path(entrypoint.field, ENTRYPOINT)),
        imports: vec![
            Import::named(
                ImportKind::Type,
                ImportSpecifier::plain("ItemCleanupPair").wrap_vec(),
                DISPOSABLE_TYPES.to_owned(),
            ),
            Import::named(
                ImportKind::Value,
                ImportSpecifier::plain("executeEntrypoint").wrap_vec(),
                RUNTIME.to_owned(),
            ),
            Import::named(
                ImportKind::Type,
                ImportSpecifier::renamed(entity.context.lookup(), entity_type.clone()).wrap_vec(),
                source_from_field_folder(project.source_from_artifact_folder(entity.path).as_str()),
            ),
            Import::default_binding(
                ImportKind::Value,
                EXECUTION_PLAN.to_owned(),
                same_folder(EXECUTION_PLAN_FILE),
            ),
            Import::named(
                ImportKind::Type,
                ImportSpecifier::plain(
                    selected_output_type_name(entrypoint.field, selected.reference()).as_str(),
                )
                .wrap_vec(),
                same_folder(OUTPUT_TYPE),
            ),
        ],
        items: TypeScriptItem::ExportDefault(ExportDefault {
            comment: None,
            expression: Expression::Arrow(
                ArrowFunction {
                    params: TypedName {
                        name: RECORD.to_owned(),
                        type_: TypeScriptType::typeof_query(entity_type.as_str(), &[], Vec::new()),
                    }
                    .wrap_vec(),
                    return_type: None,
                    body: Expression::As(
                        AsExpression {
                            expression: Expression::Call(
                                CallExpression {
                                    callee: Expression::Identifier("executeEntrypoint".to_owned()),
                                    args: vec![
                                        Expression::Call(
                                            CallExpression {
                                                callee: Expression::Identifier(
                                                    EXECUTION_PLAN.to_owned(),
                                                ),
                                                args: Vec::new(),
                                            }
                                            .boxed(),
                                        ),
                                        Expression::Object(Vec::new()),
                                        Expression::Identifier(RECORD.to_owned()),
                                    ],
                                }
                                .boxed(),
                            ),
                            type_: TypeScriptType::generic(
                                "ItemCleanupPair",
                                selected_type(entrypoint.field, selected.reference()).wrap_vec(),
                            ),
                        }
                        .boxed(),
                    ),
                }
                .boxed(),
            ),
        })
        .wrap_vec(),
    }
    .wrap_ok()
}
