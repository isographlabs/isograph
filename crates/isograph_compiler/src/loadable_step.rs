use std::collections::BTreeMap;

use prelude::Postfix;
use serde::Serialize;

use crate::execution_plan::{FieldValue, ValueIndex, ValueTarget};
use crate::field_declaration::{ArgumentValue, LocalOrGlobal, PlanVariable};
use crate::record_plan_key::{RecordPlanKey, RecordPlanReader};
use crate::validation::SelectableKey;
use crate::{CompilationProfile, IsographDb};

/// The value of the step is a function that runs the plan of `selection` on the
/// record of the step. The variables of that plan are `captured_variables`,
/// then the arguments of the call. Its first values are `captured_values`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    /// It has one selection set with one item.
    pub selection: RecordPlanKey,
    pub captured_variables: Vec<PlanVariable>,
    /// Each value once, in the order of `FieldValue`, with its position in the
    /// plan of the step.
    captured_values: Vec<(CapturedValue, ValueIndex)>,
}

/// The value of a field for one reader, in the variables of the `fn` that
/// captures it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CapturedValue {
    pub(crate) field: SelectableKey,
    pub(crate) arguments: Vec<ArgumentValue<LocalOrGlobal>>,
    /// `None` when the field is declared without `to`.
    pub(crate) reader: Option<RecordPlanReader>,
}

/// The key of one plan. Only the plan of a `fn` in a selection set can have
/// captured values. Two `fn`s with the same selection share a plan if they
/// capture the same values, whatever the positions of these values are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadablePlanKey {
    pub(crate) selection: RecordPlanKey,
    /// In the order of the `LoadableStep` that has this key.
    captured_values: Vec<CapturedValue>,
}

impl LoadableStep {
    pub(crate) fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        selection: RecordPlanKey,
        captured_variables: Vec<PlanVariable>,
        captured_values: BTreeMap<FieldValue<'_>, ValueIndex>,
    ) -> Self {
        Self {
            selection,
            captured_variables,
            captured_values: captured_values
                .into_iter()
                .map(|(value, index)| (CapturedValue::new(db, value), index))
                .collect(),
        }
    }

    pub fn captured_values(&self) -> &[(CapturedValue, ValueIndex)] {
        self.captured_values.as_slice()
    }

    pub fn plan_key(&self) -> LoadablePlanKey {
        LoadablePlanKey {
            selection: self.selection.clone(),
            captured_values: self
                .captured_values
                .iter()
                .map(|(value, _)| value.clone())
                .collect(),
        }
    }
}

impl CapturedValue {
    fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        ((field, arguments), target): FieldValue<'_>,
    ) -> Self {
        Self {
            field,
            arguments: arguments.to_vec(),
            reader: match target {
                ValueTarget::Opaque => None,
                ValueTarget::To(reader) => RecordPlanReader::new(db, reader).wrap_some(),
            },
        }
    }

    pub(crate) fn lookup<'a, TProfile: CompilationProfile>(
        &'a self,
        db: &'a IsographDb<TProfile>,
    ) -> FieldValue<'a> {
        let Self {
            field,
            arguments,
            reader,
        } = self;
        let target = match reader {
            None => ValueTarget::Opaque,
            Some(reader) => ValueTarget::To(reader.lookup(db)),
        };
        ((field.dereference(), arguments.as_slice()), target)
    }
}

impl LoadablePlanKey {
    pub(crate) fn captured_values(&self) -> &[CapturedValue] {
        self.captured_values.as_slice()
    }

    /// The key with the values that its `MemoRef`s refer to.
    pub fn serializable<'a, TProfile: CompilationProfile>(
        &'a self,
        db: &'a IsographDb<TProfile>,
    ) -> impl Serialize + use<'a, TProfile> {
        let Self {
            selection,
            captured_values,
        } = self;
        (
            selection
                .readers()
                .iter()
                .map(|reader| reader.lookup(db))
                .collect::<Vec<_>>(),
            captured_values
                .iter()
                .map(|value| value.lookup(db))
                .collect::<Vec<_>>(),
        )
    }
}

impl From<RecordPlanKey> for LoadablePlanKey {
    fn from(selection: RecordPlanKey) -> Self {
        Self {
            selection,
            captured_values: Vec::new(),
        }
    }
}
