//! Finding the columns a chart's flags name, and the errors when they
//! don't, which list the table's columns.

use super::Error;
use super::typed::{TypedColumn, columns_help};

/// A table's columns, as a chart's flags look them up.
pub(crate) struct Columns<'a> {
    chart: &'static str,
    cols: &'a [TypedColumn],
}

impl<'a> Columns<'a> {
    pub(crate) fn new(chart: &'static str, cols: &'a [TypedColumn]) -> Self {
        Columns { chart, cols }
    }

    /// An error for the chart, with help listing the columns.
    pub(crate) fn fail(&self, message: String) -> Error {
        Error {
            chart: self.chart,
            message,
            help: Some(columns_help(self.cols)),
        }
    }

    /// The index of the column a flag names.
    pub(crate) fn find(&self, name: &str) -> Result<usize, Error> {
        self.cols
            .iter()
            .position(|c| c.name == name)
            .ok_or_else(|| self.fail(format!("no column named '{name}'")))
    }

    /// The index of the column a flag names, if it was given.
    pub(crate) fn find_given(&self, name: Option<&str>) -> Result<Option<usize>, Error> {
        name.map(|n| self.find(n)).transpose()
    }

    /// The indexes of the columns a repeated flag names.
    pub(crate) fn find_all(&self, names: &[String]) -> Result<Vec<usize>, Error> {
        names.iter().map(|n| self.find(n)).collect()
    }

    /// Fails if a column is given for more than one role.
    pub(crate) fn given_once(&self, given: impl IntoIterator<Item = usize>) -> Result<(), Error> {
        let mut given: Vec<usize> = given.into_iter().collect();
        given.sort_unstable();
        match given.windows(2).find(|w| w[0] == w[1]) {
            Some(w) => Err(self.fail(format!("'{}' is given twice", self.cols[w[0]].name))),
            None => Ok(()),
        }
    }
}
