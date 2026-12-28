use std::collections::BTreeSet;

use common_lang_types::{SelectableName, SelectionName};
use intern::string_key::Intern;
use iso_types::IsoType;
use iso_value_check::ParameterSource;
use isograph_parser::{Selection, SelectionBody, SelectionSet, items_that_parsed};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use super::fields_ignoring_case;
use crate::field_declaration::selected_target;
use crate::field_key::FieldOwner;
use crate::resolve_selection::{definitions_on, selected_field};
use crate::schema::fields_of_record;
use crate::{
    ClientId, CompilationProfile, EntityNameAndSelectableName, IsographDb, LiteralEdit,
    LiteralSpan, QuickFix, field_argument_definitions, field_argument_names, field_type_parameters,
};

/// A selection that a quick fix may replace.
#[derive(Clone, Copy)]
pub(crate) struct ReplaceableSelection<'a> {
    /// The selection as it is written, without its alias.
    pub text: WithSpan<&'a str>,
    /// The set whose names the new selection cannot have.
    pub set: Option<&'a SelectionSet>,
    /// The field that the literal declares, if the selection is on the record
    /// of that field.
    pub declared: Option<SelectableName>,
    /// `None` when text after the selection did not parse.
    pub complete: Option<&'a Selection>,
}

/// `None` when the selection set or the match of `selection` did not parse or
/// has no `}` of its own.
pub(super) fn closed_selection(selection: &Selection) -> Option<()> {
    if let Some(body) = selection.selection_set.as_ref() {
        match body.as_ref().ok()?.item.reference() {
            SelectionBody::Fields(set) => set.1,
            SelectionBody::Match(arms) => arms.1,
        }?;
    }
    ().wrap_some()
}

/// The fields that a selection on `record` can write as `name { ... }`, by
/// name, with the type of the record that the braces select from.
#[memo]
fn fields_with_targets<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: IsoType,
) -> Vec<(SelectableName, IsoType)> {
    fields_of_record(db, client, record.reference())
        .filter_map(|selected| {
            let field = selected.field;
            let target = selected_target(db, client, selected.reference())?.ok()?;
            let names = field_argument_names(db, client, field).as_ref().ok()?;
            let parameters = field_argument_definitions(db, client, field)
                .as_ref()
                .ok()?;
            let types = field_type_parameters(db, client, field).as_ref().ok()?;
            let takes_no_argument = names.len() == parameters.len()
                && parameters
                    .iter()
                    .all(|parameter| matches!(parameter.source, Ok(ParameterSource::Global)));
            (takes_no_argument && types.own.is_empty()).to_option()?;
            (field.selectable, target).wrap_some()
        })
        .collect()
}

/// The edits that put `selection`, which selects `name`, into another field of
/// `record`. The target of that field has the field `name`.
pub(crate) fn selections_in_other_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: SelectableName,
    selection: ReplaceableSelection<'_>,
) -> impl Iterator<Item = QuickFix> {
    let ReplaceableSelection {
        text,
        set,
        declared,
        complete: _,
    } = selection;
    let taken = set
        .into_iter()
        .flat_map(|set| items_that_parsed(set.0.reference()))
        .filter_map(|sibling| sibling.item.response_name())
        .map(|name| name.item.0)
        .collect::<BTreeSet<SelectionName>>();
    fields_with_targets(db, client, record.clone())
        .iter()
        .filter(move |(field, target)| {
            field.dereference().wrap_some() != declared
                && !taken.contains(field.unchecked_conversion::<SelectionName>().reference())
                && selected_field(db, client, target, name).is_some()
        })
        .take(3)
        .map(move |(field, _)| {
            QuickFix::EditLiteral(LiteralEdit {
                title: format!("Wrap `{name}` in `{field}`").intern(),
                span: LiteralSpan(text.location),
                replacement: format!("{field} {{ {} }}", text.item).intern(),
            })
        })
}

/// The field that `selection` needs on the entity of `record`. `None` when
/// more than its name has to be known, or when its declaration would conflict
/// with another one.
pub(crate) fn field_to_create<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    selection: &Selection,
) -> Option<EntityNameAndSelectableName> {
    let Selection {
        name,
        type_arguments: None,
        arguments: None,
        selection_set: None,
        directive_set: _,
    } = selection
    else {
        return None;
    };
    let parent_entity_name = record.entity_name()?;
    let selectable_name = name.item.0.unchecked_conversion();
    let owner = FieldOwner::Entity(parent_entity_name);
    let conflicts = definitions_on(db, client, owner, selectable_name)
        .any(|(_, parent)| FieldOwner::from(parent) == owner)
        || fields_ignoring_case(db, client, owner, selectable_name)
            .next()
            .is_some();
    if conflicts {
        return None;
    }
    EntityNameAndSelectableName {
        parent_entity_name,
        selectable_name,
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use intern::Lookup;
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with, file, source_path};
    use crate::{LiteralId, QuickFix, iso_literal_validation_errors};

    /// The literal `page` after each quick fix of its only error, in a project
    /// that also has `fields` and the field `President.id`.
    fn pages_after_fixes(fields: &[&str], page: &str) -> Vec<String> {
        let schema = file(&["entity President", "field President.id"]);
        let db = db_with(&[
            ("src/fields.ts", file(fields).as_str()),
            ("src/page.ts", file(&[page]).as_str()),
            ("src/schema.ts", schema.as_str()),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let errors = iso_literal_validation_errors(db.reference(), literal).as_slice();
        let [problem] = errors else {
            panic!("the only mistake is the selection of `id`: {errors:?}");
        };
        assert!(problem.message.lookup().ends_with(".id` is not defined."));
        problem
            .code_actions
            .iter()
            .filter_map(|fix| match fix {
                QuickFix::EditLiteral(edit) => edit.wrap_some(),
                QuickFix::CreateField(_) => None,
            })
            .map(|fix| {
                let mut edited = page.to_owned();
                edited.replace_range(fix.span.0.as_usize_range(), fix.replacement.lookup());
                edited
            })
            .collect()
    }

    const PRESIDENT: &str = "field Root.president to President";

    #[test]
    fn a_fix_puts_the_selection_into_a_field_whose_target_has_the_selected_field() {
        for (page, expected) in [
            ("field Root.x { id }", "field Root.x { president { id } }"),
            (
                "field Root.x { x: id }",
                "field Root.x { x: president { id } }",
            ),
            (
                "field Root.x { id 5 }",
                "field Root.x { president { id } 5 }",
            ),
            (
                "field Root.x {\n  id(1) {\n    y\n  }\n  z: {}\n}",
                "field Root.x {\n  president { id(1) {\n    y\n  } }\n  z: {}\n}",
            ),
        ] {
            assert_eq!(pages_after_fixes(&[PRESIDENT], page), [expected]);
        }
    }

    #[test]
    fn a_member_of_a_struct_is_offered() {
        assert_eq!(
            pages_after_fixes(
                &["struct Term { president: President }"],
                "field Term.x { id }"
            ),
            ["field Term.x { president { id } }"]
        );
    }

    #[test]
    fn the_first_three_fields_by_name_are_offered() {
        let fields = [
            "field Root.d to President",
            "field Root.b to President",
            "field Root.c to President",
            "field Root.a to President",
        ];
        assert_eq!(
            pages_after_fixes(&fields, "field Root.x { id }"),
            [
                "field Root.x { a { id } }",
                "field Root.x { b { id } }",
                "field Root.x { c { id } }",
            ]
        );
    }

    #[test]
    fn a_field_that_needs_more_than_its_name_is_not_offered() {
        for field in [
            "field Root.president(number: Number) to President",
            "field Root.president<T> to President",
        ] {
            assert!(
                pages_after_fixes(&[field], "field Root.x { id }").is_empty(),
                "{field}"
            );
        }
    }

    #[test]
    fn a_name_that_another_selection_returns_is_offered_only_after_an_alias() {
        for (page, expected) in [
            ("field Root.x { id, president }", [].as_slice()),
            (
                "field Root.x { a: id, president }",
                &["field Root.x { a: president { id }, president }"],
            ),
        ] {
            assert_eq!(pages_after_fixes(&[PRESIDENT], page), expected);
        }
    }

    #[test]
    fn the_declared_field_is_offered_only_on_another_record() {
        for (page, expected) in [
            ("field Root.president to President { id }", [].as_slice()),
            (
                "field Root.president to President { next { id } }",
                &["field Root.president to President { next { president { id } } }"],
            ),
        ] {
            assert_eq!(
                pages_after_fixes(&["field Root.next to Root"], page),
                expected
            );
        }
    }

    #[test]
    fn a_selection_set_without_a_closing_brace_has_no_fix() {
        let page = "fn() => id { name";
        assert!(pages_after_fixes(&[PRESIDENT], page).is_empty());
    }
}
