use std::path::Path;

use localize_domain::Issue;

use crate::error::AppError;
use crate::extraction::scan_report;
use crate::project::open_project;

/// Lance la QA déterministe sur la dernière analyse persistée.
pub fn validate_project(root: &Path) -> Result<Vec<Issue>, AppError> {
    let context = open_project(root)?;
    let report = scan_report(root)?;
    let rules = crate::qa_rules::load(&context.root)?;
    Ok(localize_qa::validate_with_rules(
        &report,
        &context.config,
        &rules,
    ))
}
