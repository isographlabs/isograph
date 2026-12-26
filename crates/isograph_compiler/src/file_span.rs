use common_lang_types::FileSpan;
use span::WithGenericLocation;

pub type WithFileSpan<T> = WithGenericLocation<T, FileSpan>;
