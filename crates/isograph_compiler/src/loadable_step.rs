use crate::field_declaration::PlanVariable;
use crate::record_plan_key::RecordPlanKey;

/// The value of the step is a function that runs the plan of `selection` on the
/// record of the step. The variables of that plan are `captured_variables`,
/// then the arguments of the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    /// It has one selection set with one item.
    pub selection: RecordPlanKey,
    pub captured_variables: Vec<PlanVariable>,
}

/// The key of one plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadablePlanKey {
    pub selection: RecordPlanKey,
}

impl LoadableStep {
    pub fn plan_key(&self) -> LoadablePlanKey {
        LoadablePlanKey {
            selection: self.selection.clone(),
        }
    }
}

impl From<RecordPlanKey> for LoadablePlanKey {
    fn from(selection: RecordPlanKey) -> Self {
        Self { selection }
    }
}
