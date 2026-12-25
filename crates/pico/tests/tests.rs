mod absent_source {
    mod garbage_collection;
    mod missing_key;
    mod remove;
    mod try_get;
}

mod garbage_collection {
    mod basic_gc;
    mod inner_retained;
    mod memo_that_panicked;
    mod multiple_calls;
    mod outer_retained;
    mod retain_collected_result;
    mod retained;
    mod retained_and_in_lru;
    mod retained_clear;
    mod retained_memo_that_ran_again;
}

mod params {
    mod memo_ref_never_cloned;
    mod other_param_cloned_on_execute;
    mod source_id_never_cloned;
    mod with_serialize;
}

mod tracking_field {
    mod correctness;
    mod efficiency;
    mod never_written;
}
