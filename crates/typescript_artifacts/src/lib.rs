//! TypeScript artifacts: the modules the compiler writes, and their printing as TypeScript.

mod execution_plan;
mod format;
mod iso;
mod module;
mod names;
mod project;
mod swc;

use std::path::Path;

use common_lang_types::ConstExportName;
use dprint_plugin_typescript::configuration::Configuration;
use isograph_compiler::{ArtifactPath, SelectableKey, SourceDeclarations};
use prelude::Postfix;

pub use format::ArtifactFormatError;

use crate::module::TypeScriptModule;
use crate::project::Project;

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n";

/// Why an artifact could not be written.
#[derive(Debug, thiserror::Error, derive_more::From)]
pub enum ArtifactError {
    #[error("{0}")]
    Format(Box<ArtifactFormatError>),
    #[error("`{0}` is selected, and no `field` literal declares it.")]
    #[from(skip)]
    FieldNotDeclared(SelectableKey),
}

/// The path and text of every artifact: `iso.ts`, `tsconfig.json`, then the execution plan of
/// each entrypoint. `declarations` carries each literal's exported const name.
pub fn generate_artifacts(
    artifact_folder: &Path,
    declarations: &SourceDeclarations<ConstExportName>,
) -> Result<Vec<(ArtifactPath, String)>, ArtifactError> {
    let configuration = format::configuration();
    let project = Project::new(artifact_folder, declarations);
    let iso = printed(configuration.reference(), iso::iso_module())?;
    let tsconfig = (
        ArtifactPath("tsconfig.json".to_owned()),
        TSCONFIG_JSON.to_owned(),
    );
    let execution_plans = declarations
        .entrypoints
        .iter()
        .map(|entrypoint| execution_plan::execution_plan_module(project.reference(), entrypoint))
        .collect::<Result<Vec<_>, ArtifactError>>()?
        .into_iter()
        .map(|module| printed(configuration.reference(), module))
        .collect::<Result<Vec<_>, _>>()?;
    [iso, tsconfig]
        .into_iter()
        .chain(execution_plans)
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The path of `module` and its text, printed by swc and formatted by dprint.
fn printed(
    configuration: &Configuration,
    module: TypeScriptModule,
) -> Result<(ArtifactPath, String), Box<ArtifactFormatError>> {
    let text = format::formatted(
        configuration,
        module.path.reference(),
        swc::print(module.reference()),
    )?;
    (module.path, text).wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use common_lang_types::{
        ConstExportName, EntityName, RelativePathToSourceFile, SelectableName, SelectionName,
    };
    use intern::string_key::Intern;
    use isograph_compiler::{
        ArtifactPath, DeclaredEntity, DeclaredEntrypoint, DeclaredField, DeclaredFieldTarget,
        DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet, ExecutionPlan,
        ExecutionPlanStep, ExecutionPlanStepKind, NestedPlan, PlanSelection, PlanSelectionSet,
        ReaderSelection, ReaderSelectionKind, ReaderSelectionSet,
        SelectableDeclarationDirectiveSet, SelectableKey, SourceDeclarations, ToStep,
        WithoutSelectionSet,
    };
    use prelude::Postfix;

    use super::generate_artifacts;

    const HOME_PAGE: &str = "src/HomePage.tsx";

    const NO_DIRECTIVE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {});

    const DISPOSABLE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet {
            disposable: DisposableDirectiveParameters {},
        });

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    fn path(path: &str) -> RelativePathToSourceFile {
        path.intern().to()
    }

    fn entity_at(name: &str, file: &str) -> DeclaredEntity<ConstExportName> {
        DeclaredEntity {
            name: name.intern().to(),
            path: path(file),
            context: name.intern().to(),
        }
    }

    fn entity(name: &str) -> DeclaredEntity<ConstExportName> {
        entity_at(name, HOME_PAGE)
    }

    fn field(
        key: SelectableKey,
        target: Option<&str>,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<ReaderSelectionSet>,
    ) -> DeclaredField<ConstExportName> {
        DeclaredField {
            key,
            path: path(HOME_PAGE),
            context: key.selectable.to_string().intern().to(),
            target: target.map_or(DeclaredFieldTarget::Opaque, |target| {
                DeclaredFieldTarget::To(target.intern().to())
            }),
            directive_set,
            data,
        }
    }

    fn reader(field: SelectableKey, kind: ReaderSelectionKind) -> ReaderSelection {
        ReaderSelection {
            alias: field.selectable.to_string().intern().to::<SelectionName>(),
            field,
            kind,
        }
    }

    fn step(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        kind: ExecutionPlanStepKind,
        data: Option<PlanSelectionSet>,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            directive_set,
            data,
            kind,
        }
    }

    fn selected_without_braces() -> ExecutionPlanStepKind {
        ExecutionPlanStepKind::To(ToStep {
            without_selection_set: WithoutSelectionSet::Selected,
            nested: None,
        })
    }

    fn select(field: SelectableKey, value_index: usize) -> PlanSelection {
        PlanSelection {
            alias: field.selectable.to_string().intern().to(),
            value_index,
        }
    }

    fn empty() -> SourceDeclarations<ConstExportName> {
        SourceDeclarations {
            entities: Vec::new(),
            fields: Vec::new(),
            entrypoints: Vec::new(),
        }
    }

    fn generated(
        declarations: &SourceDeclarations<ConstExportName>,
    ) -> Vec<(ArtifactPath, String)> {
        generate_artifacts(Path::new("src/__isograph"), declarations)
            .expect("the test's declarations print")
    }

    fn text_at<'a>(artifacts: &'a [(ArtifactPath, String)], path: &str) -> &'a str {
        artifacts
            .iter()
            .find(|(artifact_path, _)| artifact_path.0 == path)
            .map(|(_, text)| text.as_str())
            .expect("the test generated this artifact")
    }

    fn position(text: &str, needle: &str) -> usize {
        text.find(needle)
            .unwrap_or_else(|| panic!("the text contains {needle:?}:\n{text}"))
    }

    /// `Query.a` without `to`, `Query.b` without `to` and `@disposable`, `Query.c` to `User`,
    /// `Query.d` to `User` and `@disposable`, and the entrypoint `Query.Page`, which selects
    /// all four.
    fn four_kinds() -> SourceDeclarations<ConstExportName> {
        let [a, b, c, d, page] = ["a", "b", "c", "d", "Page"].map(|name| key("Query", name));
        SourceDeclarations {
            entities: vec![entity("Query"), entity("User")],
            fields: vec![
                field(a, None, NO_DIRECTIVE, None),
                field(b, None, DISPOSABLE, None),
                field(c, Some("User"), NO_DIRECTIVE, None),
                field(d, Some("User"), DISPOSABLE, None),
                field(
                    page,
                    None,
                    NO_DIRECTIVE,
                    ReaderSelectionSet(vec![
                        reader(a, ReaderSelectionKind::Opaque),
                        reader(b, ReaderSelectionKind::Opaque),
                        reader(c, ReaderSelectionKind::WithoutSelectionSet),
                        reader(d, ReaderSelectionKind::WithoutSelectionSet),
                    ])
                    .wrap_some(),
                ),
            ],
            entrypoints: DeclaredEntrypoint {
                field: page,
                plan: ExecutionPlan(vec![
                    step(a, NO_DIRECTIVE, ExecutionPlanStepKind::Opaque, None),
                    step(b, DISPOSABLE, ExecutionPlanStepKind::Opaque, None),
                    step(c, NO_DIRECTIVE, selected_without_braces(), None),
                    step(d, DISPOSABLE, selected_without_braces(), None),
                    step(
                        page,
                        NO_DIRECTIVE,
                        ExecutionPlanStepKind::Opaque,
                        PlanSelectionSet(vec![
                            select(a, 0),
                            select(b, 1),
                            select(c, 2),
                            select(d, 3),
                        ])
                        .wrap_some(),
                    ),
                ]),
            }
            .wrap_vec(),
        }
    }

    #[test]
    fn tsconfig_json_is_upstreams_text_with_a_trailing_newline() {
        let artifacts = generated(empty().reference());
        assert_eq!(
            text_at(artifacts.as_slice(), "tsconfig.json"),
            "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n"
        );
    }

    #[test]
    fn target_and_disposability_decide_the_step_kind() {
        let artifacts = generated(four_kinds().reference());
        let plan = text_at(artifacts.as_slice(), "Query/Page/execution_plan.ts");
        for kind in [
            "'ConstructOpaqueField'",
            "'ConstructDisposableOpaqueField'",
            "'ConstructField'",
            "'ConstructDisposableField'",
        ] {
            assert!(plan.contains(kind), "{kind}\n{plan}");
        }
    }

    #[test]
    fn comments_give_the_index_of_each_value_a_selection_reads() {
        let artifacts = generated(four_kinds().reference());
        let plan = text_at(artifacts.as_slice(), "Query/Page/execution_plan.ts");
        for comment in [
            "// on the Query record\n",
            "// valueIndex 0\n",
            "// valueIndex 2. `c` without braces\n",
            "// Page's braces: { a b c d }\n",
        ] {
            assert!(plan.contains(comment), "{comment}\n{plan}");
        }
        // No comment above the step of a field with `to`, and none for the entrypoint's value,
        // which no selection reads.
        for absent in ["// valueIndex 2\n", "valueIndex 4"] {
            assert!(!plan.contains(absent), "{absent}\n{plan}");
        }

        // `Query.Page` reads `user` without braces and through the first braces under it. No
        // selection reads the second braces.
        let [user, name, page] = [
            key("Query", "user"),
            key("User", "name"),
            key("Query", "Page"),
        ];
        let declarations = SourceDeclarations {
            entities: vec![entity("Query"), entity("User")],
            fields: vec![
                field(user, Some("User"), NO_DIRECTIVE, None),
                field(name, None, NO_DIRECTIVE, None),
                field(page, None, NO_DIRECTIVE, None),
            ],
            entrypoints: DeclaredEntrypoint {
                field: page,
                plan: ExecutionPlan(vec![
                    step(
                        user,
                        NO_DIRECTIVE,
                        ExecutionPlanStepKind::To(ToStep {
                            without_selection_set: WithoutSelectionSet::Selected,
                            nested: NestedPlan {
                                steps: ExecutionPlan(
                                    step(name, NO_DIRECTIVE, ExecutionPlanStepKind::Opaque, None)
                                        .wrap_vec(),
                                ),
                                selection_sets: vec![
                                    PlanSelectionSet(select(name, 0).wrap_vec()),
                                    PlanSelectionSet(Vec::new()),
                                ],
                            }
                            .wrap_some(),
                        }),
                        None,
                    ),
                    step(
                        page,
                        NO_DIRECTIVE,
                        ExecutionPlanStepKind::Opaque,
                        PlanSelectionSet(vec![select(user, 0), select(name, 1)]).wrap_some(),
                    ),
                ]),
            }
            .wrap_vec(),
        };
        let artifacts = generated(declarations.reference());
        let plan = text_at(artifacts.as_slice(), "Query/Page/execution_plan.ts");
        for comment in [
            "// valueIndex 0. `user` without braces\n",
            "// on each record that `user` leads to\n",
            "// valueIndex 0\n",
            "// valueIndex 1. Braces under `user`\n",
        ] {
            assert!(plan.contains(comment), "{comment}\n{plan}");
        }
        for absent in ["valueIndex 2", "valueIndex 3"] {
            assert!(!plan.contains(absent), "{absent}\n{plan}");
        }
    }

    #[test]
    fn a_plan_without_a_selection_does_not_import_selection_name() {
        let only = key("Query", "Only");
        let declarations = SourceDeclarations {
            entities: entity("Query").wrap_vec(),
            fields: field(only, None, NO_DIRECTIVE, None).wrap_vec(),
            entrypoints: DeclaredEntrypoint {
                field: only,
                plan: ExecutionPlan(
                    step(only, NO_DIRECTIVE, ExecutionPlanStepKind::Opaque, None).wrap_vec(),
                ),
            }
            .wrap_vec(),
        };
        let artifacts = generated(declarations.reference());
        let plan = text_at(artifacts.as_slice(), "Query/Only/execution_plan.ts");
        assert!(!plan.contains("SelectionName"), "{plan}");
        assert!(
            plan.contains("import type { ExecutionPlan } from '@isograph/runtime';"),
            "{plan}"
        );
    }

    #[test]
    fn specifiers_keep_byte_order_by_local_name() {
        let [best_friend, best_friend_id, page] =
            ["bestFriend", "bestFriendId", "Page"].map(|name| key("User", name));
        let declarations = SourceDeclarations {
            entities: entity("User").wrap_vec(),
            fields: vec![
                field(best_friend, None, NO_DIRECTIVE, None),
                field(best_friend_id, None, NO_DIRECTIVE, None),
                field(page, None, NO_DIRECTIVE, None),
            ],
            entrypoints: DeclaredEntrypoint {
                field: page,
                plan: ExecutionPlan(vec![
                    step(
                        best_friend,
                        NO_DIRECTIVE,
                        ExecutionPlanStepKind::Opaque,
                        None,
                    ),
                    step(
                        best_friend_id,
                        NO_DIRECTIVE,
                        ExecutionPlanStepKind::Opaque,
                        None,
                    ),
                    step(page, NO_DIRECTIVE, ExecutionPlanStepKind::Opaque, None),
                ]),
            }
            .wrap_vec(),
        };
        let artifacts = generated(declarations.reference());
        let plan = text_at(artifacts.as_slice(), "User/Page/execution_plan.ts");
        assert!(
            position(plan, "bestFriendId as User__bestFriendId__resolver")
                < position(plan, "bestFriend as User__bestFriend__resolver"),
            "{plan}"
        );
    }
}
