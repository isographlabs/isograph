use std::collections::BTreeSet;

use common_lang_types::SelectableName;
use pico::MemoRef;
use prelude::Postfix;

use crate::field_declaration::{PlanVariable, ReaderBody, ReaderMatch, ReaderSelectionSet};
use crate::{CompilationProfile, IsographDb};

/// The readers of a record, each once, in the order of `TargetReader`. Steps
/// with the same readers share one plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey(Vec<RecordPlanReader>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RecordPlanReader {
    /// The reader of a selection without a selection set. It receives the value
    /// of this key of the record, or the record itself if there is no key.
    RecordSelf(Option<SelectableName>),
    Fields(MemoRef<ReaderSelectionSet<PlanVariable, (), ()>>),
    Match(MemoRef<ReaderMatch<PlanVariable, (), ()>>),
}

/// A reader of a record, borrowed from the composed selection set that holds
/// it.
pub(crate) type Reader<'a> =
    ReaderBody<&'a ReaderSelectionSet<PlanVariable, (), ()>, &'a ReaderMatch<PlanVariable, (), ()>>;

/// A reader of the records that a field with `to` points to.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub(crate) enum TargetReader<'a> {
    RecordSelf(Option<SelectableName>),
    Body(Reader<'a>),
}

impl RecordPlanKey {
    pub(crate) fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        readers: BTreeSet<TargetReader<'_>>,
    ) -> Self {
        Self(
            readers
                .into_iter()
                .map(|reader| RecordPlanReader::new(db, reader))
                .collect(),
        )
    }

    pub fn readers(&self) -> &[RecordPlanReader] {
        self.0.as_slice()
    }
}

impl RecordPlanReader {
    pub(crate) fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        reader: TargetReader<'_>,
    ) -> Self {
        match reader {
            TargetReader::RecordSelf(key) => Self::RecordSelf(key),
            TargetReader::Body(ReaderBody::Fields(fields)) => {
                Self::Fields(pico::intern_ref(db, fields))
            }
            TargetReader::Body(ReaderBody::Match(matched)) => {
                Self::Match(pico::intern_ref(db, matched))
            }
        }
    }

    pub(crate) fn lookup<'db, TProfile: CompilationProfile>(
        &self,
        db: &'db IsographDb<TProfile>,
    ) -> TargetReader<'db> {
        match self {
            Self::RecordSelf(key) => TargetReader::RecordSelf(key.dereference()),
            Self::Fields(fields) => TargetReader::Body(ReaderBody::Fields(fields.lookup(db))),
            Self::Match(matched) => TargetReader::Body(ReaderBody::Match(matched.lookup(db))),
        }
    }
}
