use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::models::{SearchKind, SearchLog};

#[laravel::query]
#[derive(Serialize)]
pub struct LogFilters {
    #[default]
    zero_results: bool,
}

pub async fn index(Query(filters): Query<LogFilters>) -> laravel::Result<View> {
    let logs = SearchLog::query()
        .when(filters.zero_results, |query| {
            // An outage says nothing about what the menu lacks, so it isn't a zero-result search...
            query.filter(
                SearchLog::like_count.eq(0)
                    & SearchLog::semantic_count.eq(0)
                    & SearchLog::kind.ne(SearchKind::SemanticUnavailable),
            )
        })
        .order_by(SearchLog::created_at.desc())
        .order_by(SearchLog::id.desc())
        .paginate(25)
        .await?
        .appends(&filters);

    Ok(view("admin.search_logs", data! { logs, filters }))
}
