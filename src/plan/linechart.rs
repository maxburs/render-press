//! Line charts: which columns are x, y and by, which lines are kept, which
//! measures share an axis, and where lines break or step.

use serde::{Deserialize, Serialize};

use super::{Error, Options};
use crate::input::Table;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinePlan {
    pub(crate) rows: usize,
}

pub(super) fn plan(
    _table: &Table,
    _x: Option<&str>,
    _y: &[String],
    _by: &[String],
    _options: Options,
) -> Result<LinePlan, Error> {
    todo!("line chart rules")
}

impl LinePlan {
    pub(super) fn explain(&self) -> serde_json::Value {
        todo!()
    }

    pub(super) fn summary(&self) -> String {
        todo!()
    }

    pub(super) fn notes(&self) -> Option<String> {
        todo!()
    }
}
