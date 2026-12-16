//! Choose strategies using execution observations. The evaluator owns
//! values, validity checks, execution and fallback.
mod adaptive_index;
pub(super) use adaptive_index::AdaptiveIndex;

pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        matches!(
            std::env::var("RBEL_BUILD_MODE").as_deref(),
            Ok("combined" | "planner")
        )
    })
}

mod repeated_search;
pub(super) use repeated_search::RepeatedSearch;
