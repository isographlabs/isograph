use std::collections::BTreeSet;

use pico::MemoRef;
use prelude::Postfix;

use crate::field_declaration::{PlanVariable, ReaderBody, ReaderMatch, ReaderSelectionSet};
use crate::{CompilationProfile, IsographDb};

/// The readers of a record, each once, in the order of `Reader`. Steps with
/// the same readers share one plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey(Vec<RecordPlanReader>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum RecordPlanReader {
    /// The reader of a selection without a selection set. It receives the
    /// record itself.
    WholeRecord,
    Fields(MemoRef<ReaderSelectionSet<PlanVariable, (), ()>>),
    Match(MemoRef<ReaderMatch<PlanVariable, (), ()>>),
}

/// A reader of a record, borrowed from the composed selection set that holds
/// it.
pub(crate) type Reader<'a> =
    ReaderBody<&'a ReaderSelectionSet<PlanVariable, (), ()>, &'a ReaderMatch<PlanVariable, (), ()>>;

impl RecordPlanKey {
    /// `None` is the reader of the whole record.
    pub(crate) fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        readers: BTreeSet<Option<Reader<'_>>>,
    ) -> Self {
        Self(
            readers
                .into_iter()
                .map(|reader| {
                    reader.map_or(RecordPlanReader::WholeRecord, |reader| {
                        RecordPlanReader::new(db, reader)
                    })
                })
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
        reader: Reader<'_>,
    ) -> Self {
        match reader {
            ReaderBody::Fields(fields) => Self::Fields(pico::intern_ref(db, fields)),
            ReaderBody::Match(matched) => Self::Match(pico::intern_ref(db, matched)),
        }
    }

    /// `None` is the reader of the whole record.
    pub(crate) fn lookup<'db, TProfile: CompilationProfile>(
        &self,
        db: &'db IsographDb<TProfile>,
    ) -> Option<Reader<'db>> {
        match self {
            Self::WholeRecord => None,
            Self::Fields(fields) => ReaderBody::Fields(fields.lookup(db)).wrap_some(),
            Self::Match(matched) => ReaderBody::Match(matched.lookup(db)).wrap_some(),
        }
    }
}
