//! Picking a chart's columns: those its flags name, then the best of the
//! rest for each role, by rules in order of preference.

use super::report::{ColumnUse, Role};
use super::types::{Kind, TypedColumn, left_out, spelled};
use super::{Error, names};

/// The kinds that can be plotted as values.
pub(crate) const MEASURES: &[Kind] = &[Kind::Number, Kind::Duration, Kind::Filesize, Kind::Percent];
/// The kinds whose cells can be names: everything but lists and records.
pub(crate) const LABELS: &[Kind] = &[
    Kind::Empty,
    Kind::Datetime,
    Kind::Number,
    Kind::Percent,
    Kind::Duration,
    Kind::Filesize,
    Kind::Bool,
    Kind::String,
    Kind::Mixed,
];

/// Why a column that nothing else rules out is ignored. The flags given may
/// have made it unnecessary, so charts needn't mention it unless asked.
pub(crate) const NOT_NEEDED: &str = "not needed";

/// The columns a flag names for a role, and what the role takes.
pub(crate) struct Flag<R> {
    role: R,
    name: &'static str,
    columns: Vec<String>,
    takes: Option<(&'static [Kind], &'static str)>,
    as_written: bool,
    shared: bool,
}

impl<R: Role> Flag<R> {
    /// The role's flag. It takes any column, unless [`Flag::takes`] says
    /// otherwise.
    pub(crate) fn new(role: R, columns: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        Flag {
            name: role.flag().expect("a column a flag names is used"),
            role,
            columns: (columns.into_iter())
                .map(|c| c.as_ref().to_owned())
                .collect(),
            takes: None,
            as_written: false,
            shared: false,
        }
    }

    /// Takes only columns of these kinds. `what` ends the error for any
    /// other: `a datetime` in `--start name is a string column, not a
    /// datetime`.
    pub(crate) fn takes(mut self, kinds: &'static [Kind], what: &'static str) -> Self {
        self.takes = Some((kinds, what));
        self
    }

    /// Reads the column's cells as they're written, so one with values that
    /// don't fit its kind is as good as text, as is text that was read as
    /// durations, sizes or percents, such as `5m`.
    #[expect(clippy::wrong_self_convention, reason = "it's a builder's step")]
    pub(crate) fn as_written(mut self) -> Self {
        self.as_written = true;
        self
    }

    /// Lets another role have the flag's columns too, whether a flag names
    /// them for it or a rule picks them. They're reported under both.
    pub(crate) fn shared(mut self) -> Self {
        self.shared = true;
        self
    }

    /// Whether it names `column` for `role`.
    pub(crate) fn gives(&self, role: &R, column: &str) -> bool {
        self.role == *role && self.columns.iter().any(|c| c == column)
    }

    /// Whether it keeps `column` from other roles.
    pub(crate) fn reserves(&self, column: &str) -> bool {
        !self.shared && self.columns.iter().any(|c| c == column)
    }
}

#[derive(Clone)]
enum Test {
    Named(fn(&str) -> bool),
    UnlessNamed(fn(&str) -> bool),
    That(fn(&TypedColumn) -> bool),
}

/// What a column must be for a role to pick it, and the words that say so
/// in `--explain`.
#[derive(Clone)]
pub(crate) struct Rule<R> {
    kinds: &'static [Kind],
    words: String,
    tests: Vec<Test>,
    as_written: bool,
    leaving: Option<(R, Box<Rule<R>>)>,
}

impl<R> Rule<R> {
    /// A column of one of these kinds whose values all fit it. `words`
    /// describe a column that matches the whole rule, but for its name: `a
    /// measure`.
    pub(crate) fn of(kinds: &'static [Kind], words: &str) -> Self {
        Rule {
            kinds,
            words: words.to_owned(),
            tests: Vec::new(),
            as_written: false,
            leaving: None,
        }
    }

    /// Only if its name is like `what`: `a time`, so that the words become
    /// `a datetime named like a time`.
    pub(crate) fn named(mut self, like: fn(&str) -> bool, what: &str) -> Self {
        self.words = format!("{} named like {what}", self.words);
        self.tests.push(Test::Named(like));
        self
    }

    pub(crate) fn unless_named(mut self, like: fn(&str) -> bool) -> Self {
        self.tests.push(Test::UnlessNamed(like));
        self
    }

    pub(crate) fn that(mut self, is: fn(&TypedColumn) -> bool) -> Self {
        self.tests.push(Test::That(is));
        self
    }

    /// Reads the column's cells as they're written, so one with values that
    /// don't fit its kind is as good as text, as is text that was read as
    /// durations, sizes or percents, such as `5m`.
    #[expect(clippy::wrong_self_convention, reason = "it's a builder's step")]
    pub(crate) fn as_written(mut self) -> Self {
        self.as_written = true;
        self
    }

    /// Only if another column is left for `role`: one its flag names or
    /// that's free, and that matches `rule`.
    pub(crate) fn leaving(mut self, role: R, rule: &Rule<R>) -> Self
    where
        R: Clone,
    {
        self.leaving = Some((role, Box::new(rule.clone())));
        self
    }
}

/// Picks a chart's columns: those its flags name, then the best of the rest
/// for each role, as the chart asks for them.
pub(crate) struct Picker<'a, R> {
    chart: &'static str,
    cols: &'a [TypedColumn],
    /// Each flag's role, the columns it names, and whether it shares them.
    given: Vec<(R, Vec<usize>, bool)>,
    /// What each column is used for; one no role took is free.
    taken: Vec<Option<Taken<R>>>,
    /// The columns a rule would have picked if all their values fit.
    skipped: Vec<bool>,
}

/// The role that took a column, and why it was picked, unless a flag named
/// it.
#[derive(Clone)]
struct Taken<R> {
    role: R,
    why: Option<String>,
    /// Another role, if a shared flag named it for that too.
    also: Option<R>,
}

impl<R> Taken<R> {
    fn new(role: R, why: Option<String>) -> Self {
        let also = None;
        Taken { role, why, also }
    }
}

impl<'a, R: Role> Picker<'a, R> {
    /// Fails if a flag names a column that isn't there, is named twice, or
    /// isn't what its role takes, or whose values don't all fit.
    pub(crate) fn new(
        chart: &'static str,
        cols: &'a [TypedColumn],
        flags: &[Flag<R>],
    ) -> Result<Self, Error> {
        let mut pick = Picker {
            chart,
            cols,
            given: Vec::new(),
            taken: vec![None; cols.len()],
            skipped: vec![false; cols.len()],
        };
        for flag in flags {
            let columns: Result<_, _> = flag.columns.iter().map(|name| pick.find(name)).collect();
            pick.given.push((flag.role.clone(), columns?, flag.shared));
        }
        let given = pick.given.iter().filter(|(_, _, shared)| !shared);
        let mut once: Vec<usize> = given.flat_map(|(_, columns, _)| columns).copied().collect();
        once.sort_unstable();
        if let Some(twice) = once.windows(2).find(|w| w[0] == w[1]) {
            let name = &cols[twice[0]].name;
            return Err(pick.fail(format!("'{name}' is given twice")));
        }
        for (flag, (_, columns, _)) in flags.iter().zip(&pick.given) {
            let Some((kinds, what)) = flag.takes else {
                continue;
            };
            let takes = |c: &TypedColumn| {
                reads(kinds, flag.as_written, c)
                    || (flag.as_written && kinds.contains(&Kind::String) && c.can_be_read_as_text())
            };
            let clock = |c: &'a TypedColumn| {
                c.unclear_clock()
                    .filter(|_| !flag.as_written && kinds.contains(&Kind::Datetime))
            };
            let mut named = columns.iter().map(|&i| &cols[i]);
            if let Some(c) = named.find(|c| !takes(c) || clock(c).is_some()) {
                let mut message =
                    format!("--{} {} is {}, not {what}", flag.name, c.name, a_kind(c));
                if let Some(unix) = c.unix_by_size()
                    && kinds.contains(&Kind::Datetime)
                {
                    let fix = spelled(&c.name, unix);
                    if c.asked {
                        message
                            .push_str(&format!("; for Unix times, replace its --type with {fix}"));
                    } else {
                        message.push_str(&format!("; for Unix times, add {fix}"));
                    }
                } else if let Some(clock) = clock(c) {
                    let (name, fix) = (flag.name, spelled(&c.name, "datetime"));
                    message = format!(
                        "--{name} {} has times with no date, as in {clock}; \
                         if they're times of day, add {fix}",
                        c.name
                    );
                    if kinds.contains(&Kind::Duration) {
                        let fix = spelled(&c.name, "duration");
                        message.push_str(&format!("; if durations, {fix}"));
                    }
                } else if c.is_undated() && kinds.contains(&Kind::Duration) {
                    let fix = spelled(&c.name, "duration");
                    message.push_str(&format!("; if its values are durations, add {fix}"));
                } else if c.kind == Kind::Number && kinds.contains(&Kind::Duration) {
                    let flag = spelled(&c.name, c.likely_unit());
                    message.push_str(&format!("; give its unit, as in {flag}"));
                }
                return Err(pick.fail(message));
            }
        }
        for (flag, (_, columns, _)) in flags.iter().zip(&pick.given) {
            let misfit = (columns.iter().map(|&i| &cols[i]))
                .find(|c| !c.fits() && c.caveats.misfits.is_some());
            if let Some(c) = misfit
                && let Some(misfits) = &c.caveats.misfits
                && !flag.as_written
            {
                let (name, that) = (flag.name, misfits.that(c.kind));
                let fix = misfits.fix(&c.name, c.kind);
                let place = misfits.place();
                return Err(Error {
                    help: fix.map(|(what, fix)| format!("{what}, add {fix}")),
                    ..Error::new(chart, format!("--{name} {} has {that}, {place}", c.name))
                });
            }
        }
        for (role, columns, _) in pick.given.iter().filter(|(_, _, shared)| !shared) {
            for &i in columns {
                pick.taken[i] = Some(Taken::new(role.clone(), None));
            }
        }
        Ok(pick)
    }

    fn find(&self, name: &str) -> Result<usize, Error> {
        (self.cols.iter())
            .position(|c| c.name == name)
            .ok_or_else(|| self.fail(format!("no column named '{name}'")))
    }

    /// The columns a flag named for this role.
    pub(crate) fn given(&self, role: R) -> &[usize] {
        (self.given.iter())
            .find(|(given, ..)| *given == role)
            .map_or(&[], |(_, columns, _)| columns)
    }

    /// The flag's column, or the first free one the earliest rule matches.
    pub(crate) fn first(&mut self, role: R, rules: &[Rule<R>]) -> Option<usize> {
        self.first_where(role, rules.iter().map(|rule| (rule, |_| true)))
    }

    /// Like `first`, with table-dependent tests applied before a rule can
    /// pick a column or report that bad values kept it from picking one.
    pub(crate) fn first_where<'b, F: Fn(usize) -> bool>(
        &mut self,
        role: R,
        rules: impl IntoIterator<Item = (&'b Rule<R>, F)>,
    ) -> Option<usize>
    where
        R: 'b,
    {
        if let Some(&i) = self.given(role.clone()).first() {
            return Some(i);
        }
        for (rule, allows) in rules {
            for i in 0..self.cols.len() {
                if allows(i) && self.reaches(rule, i) {
                    self.take(role, i, rule.words.clone());
                    return Some(i);
                }
            }
        }
        None
    }

    /// The flag's columns, or every free one the earliest rule matches.
    pub(crate) fn all(&mut self, role: R, rules: &[Rule<R>]) -> Vec<usize> {
        let given = self.given(role.clone());
        if !given.is_empty() {
            return given.to_vec();
        }
        for rule in rules {
            let mut columns = Vec::new();
            for i in 0..self.cols.len() {
                if self.reaches(rule, i) {
                    self.take(role.clone(), i, rule.words.clone());
                    columns.push(i);
                }
            }
            if !columns.is_empty() {
                return columns;
            }
        }
        Vec::new()
    }

    /// Whether a rule matches a column. If only the column's values keep the
    /// rule from it, the chart warns that it was left out.
    fn reaches(&mut self, rule: &Rule<R>, column: usize) -> bool {
        let matches = self.matches(rule, column);
        if !matches && self.free(column) && self.would_match(rule, column) {
            self.skipped[column] = true;
        }
        matches
    }

    /// Warns that a column was left out for its values, if nothing takes it.
    pub(crate) fn skip(&mut self, column: usize) {
        self.skipped[column] = self.free(column);
    }

    /// The free columns a rule matches, for a chart to choose among. Those
    /// left out for their values get no warning, so a rule for these should
    /// read cells as written.
    pub(crate) fn matching(&self, rule: &Rule<R>) -> Vec<usize> {
        (0..self.cols.len())
            .filter(|&i| self.matches(rule, i))
            .collect()
    }

    /// The columns of `kind` that a flag could still name, whatever they've
    /// been picked for.
    pub(crate) fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &TypedColumn> {
        let named =
            |i: usize| (self.given.iter()).any(|(_, cols, shared)| !shared && cols.contains(&i));
        let free = move |&(i, c): &(usize, &TypedColumn)| c.kind == kind && c.fits() && !named(i);
        self.cols.iter().enumerate().filter(free).map(|(_, c)| c)
    }

    /// Whether a column's values kept a rule from picking it.
    pub(crate) fn skipped(&self, column: usize) -> bool {
        self.skipped[column]
    }

    /// Takes a free column the chart chose, with the reason for
    /// `--explain`.
    pub(crate) fn take(&mut self, role: R, column: usize, why: String) {
        debug_assert!(self.free(column), "a column has one role");
        self.taken[column] = Some(Taken::new(role, Some(why)));
    }

    /// An error for this chart. Its help lists the table's columns, and says
    /// how to draw unused times of day as durations. It warns of columns a
    /// rule would have picked that were left out.
    pub(crate) fn fail(&self, message: String) -> Error {
        let mut error = Error::about(self.cols, self.chart, message);
        for (i, c) in self.cols.iter().enumerate().filter(|(i, _)| self.free(*i)) {
            if self.skipped[i] {
                (error.warnings).extend(left_out(&c.name, c.kind, &c.caveats));
            }
            let asked_for = self.given.iter().any(|(_, given, _)| given.contains(&i));
            if c.is_undated() && c.caveats.doubt.is_some() && !asked_for {
                let fix = spelled(&c.name, "duration");
                let hint = format!("\nIf {}'s values are durations, add {fix}", c.name);
                error.help.get_or_insert_default().push_str(&hint);
            }
        }
        error
    }

    /// Ends picking, so the plan can change the columns.
    pub(crate) fn done(mut self) -> Picked<R> {
        for (role, columns, _) in self.given.iter().filter(|(_, _, shared)| *shared) {
            for &i in columns {
                match &mut self.taken[i] {
                    Some(taken) => taken.also = Some(role.clone()),
                    free => *free = Some(Taken::new(role.clone(), None)),
                }
            }
        }
        Picked {
            failure: self.fail(String::new()),
            taken: self.taken,
            skipped: self.skipped,
        }
    }

    /// Whether no flag or rule has taken a column.
    pub(crate) fn free(&self, column: usize) -> bool {
        self.taken[column].is_none()
    }

    fn matches(&self, rule: &Rule<R>, column: usize) -> bool {
        self.free(column) && self.fits(rule, column)
    }

    fn fits(&self, rule: &Rule<R>, column: usize) -> bool {
        let c = &self.cols[column];
        reads(rule.kinds, rule.as_written, c)
            && (rule.as_written || c.fits())
            && self.passes(rule, column)
    }

    /// Whether a rule would match a column if its values were all one kind:
    /// most are, or Nushell typed it as a mix of kinds. Clocks that may be
    /// times of day would be datetimes.
    fn would_match(&self, rule: &Rule<R>, column: usize) -> bool {
        const NATIVE: [Kind; 3] = [Kind::Datetime, Kind::Duration, Kind::Filesize];
        let c = &self.cols[column];
        let clocks = c.caveats.time_of_day.is_some() && rule.kinds.contains(&Kind::Datetime);
        let kind = if c.caveats.mix {
            NATIVE.iter().any(|kind| rule.kinds.contains(kind))
        } else {
            !c.fits() && (rule.kinds.contains(&c.kind) || clocks)
        };
        kind && self.passes(rule, column)
    }

    /// Whether a column passes all of a rule but its kinds.
    fn passes(&self, rule: &Rule<R>, column: usize) -> bool {
        let c = &self.cols[column];
        rule.tests.iter().all(|test| match test {
            Test::Named(like) => like(&c.name),
            Test::UnlessNamed(like) => !like(&c.name),
            Test::That(is) => is(c),
        }) && rule.leaving.as_ref().is_none_or(|(role, rule)| {
            let given = self.given(role.clone());
            (0..self.cols.len())
                .filter(|&i| i != column && (self.free(i) || given.contains(&i)))
                .any(|i| self.fits(rule, i))
        })
    }
}

/// The columns a chart picked, once it's free to change them.
pub(crate) struct Picked<R> {
    /// An error for the chart, all but its message.
    failure: Error,
    taken: Vec<Option<Taken<R>>>,
    skipped: Vec<bool>,
}

impl<R: Role> Picked<R> {
    pub(crate) fn chart(&self) -> &'static str {
        self.failure.chart
    }

    /// Ignores a column and says why, such as a line past the limit.
    pub(crate) fn leave_out(&mut self, column: usize, why: &str) {
        self.taken[column] = Some(Taken::new(R::ignoring(why.to_owned()), None));
    }

    /// How every column was used, once the plan is done with them.
    pub(crate) fn report(self, cols: &[TypedColumn]) -> Vec<ColumnUse<R>> {
        (cols.iter().zip(self.taken).zip(self.skipped))
            .map(|((c, taken), skipped)| match taken {
                Some(Taken { role, why, also }) => ColumnUse {
                    also,
                    ..ColumnUse::new(c, role, why)
                },
                None => ColumnUse {
                    skipped,
                    ..ColumnUse::new(c, R::ignoring(why_ignored(c)), None)
                },
            })
            .collect()
    }

    /// An error for this chart, as [`Picker::fail`] gives.
    pub(crate) fn fail(&self, message: String) -> Error {
        Error {
            message,
            ..self.failure.clone()
        }
    }
}

/// Whether a column is one of these kinds, or if its cells are read as
/// written, is as good as text.
fn reads(kinds: &[Kind], as_written: bool, c: &TypedColumn) -> bool {
    let text = || kinds.contains(&Kind::String) && (!c.fits() || c.text_quantity());
    kinds.contains(&c.kind) || (as_written && text())
}

/// `a datetime column`, `an empty column`: what a column holds, for errors.
fn a_kind(c: &TypedColumn) -> String {
    match c.kind {
        Kind::Empty => "an empty column".to_owned(),
        kind => format!("a {} column", kind.name()),
    }
}

/// Why a column no role took was left out, unless the chart says.
fn why_ignored(c: &TypedColumn) -> String {
    if names::is_id(&c.name) && c.kind != Kind::String {
        return "named like an ID".to_owned();
    }
    if let Some(misfits) = &c.caveats.misfits
        && !c.fits()
    {
        return misfits.why(c.kind);
    }
    if !c.fits() {
        return "may be times of day".to_owned();
    }
    let why = match c.kind {
        Kind::String if c.unique() => "unique labels",
        Kind::String if c.distinct == 1 => "one value",
        Kind::Datetime => "another datetime",
        Kind::Nested | Kind::Mixed | Kind::Empty => c.kind.name(),
        _ => NOT_NEEDED,
    };
    why.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input;
    use crate::plan::Options;
    use crate::plan::types::{LeavesOut, type_table};

    #[derive(Debug, Clone, PartialEq)]
    enum Role {
        X,
        Y,
        By,
        Color,
        Ignored(String),
    }

    impl super::Role for Role {
        fn ignoring(why: String) -> Self {
            Role::Ignored(why)
        }

        fn ignored(&self) -> Option<&str> {
            match self {
                Role::Ignored(why) => Some(why),
                _ => None,
            }
        }

        fn flag(&self) -> Option<&'static str> {
            match self {
                Role::X => Some("x"),
                Role::Y => Some("y"),
                Role::By => Some("by"),
                Role::Color => Some("color"),
                Role::Ignored(_) => None,
            }
        }

        fn is_time(&self) -> bool {
            false
        }

        fn leaves_out(&self) -> LeavesOut {
            LeavesOut::Nothing
        }
    }

    fn columns(table: &str) -> Vec<TypedColumn> {
        let table = input::read(table.as_bytes()).unwrap();
        let table = type_table(table, "chart", false, &Options::default()).unwrap();
        table.columns
    }

    fn picker<'a>(cols: &'a [TypedColumn], flags: &[Flag<Role>]) -> Picker<'a, Role> {
        Picker::new("chart", cols, flags).unwrap_or_else(|e| panic!("{e}"))
    }

    fn error(cols: &[TypedColumn], flags: &[Flag<Role>]) -> String {
        match Picker::new("chart", cols, flags) {
            Ok(_) => panic!("the flags are fine"),
            Err(e) => e.to_string(),
        }
    }

    fn roles(pick: Picker<Role>, cols: &[TypedColumn]) -> Vec<Role> {
        let report = pick.done().report(cols);
        report.into_iter().map(|c| c.role).collect()
    }

    /// Each column not used, and why.
    fn ignored(columns: &[ColumnUse<Role>]) -> Vec<(&str, &str)> {
        (columns.iter())
            .filter_map(|c| Some((c.column.as_str(), super::Role::ignored(&c.role)?)))
            .collect()
    }

    fn measure() -> Rule<Role> {
        Rule::of(MEASURES, "a measure").unless_named(names::is_id)
    }

    #[test]
    fn an_earlier_rule_beats_an_earlier_column() {
        let cols = columns("seen,date,due\n2026-01-01,2026-01-01,2026-01-01\n");
        let any = || Rule::of(&[Kind::Datetime], "a datetime");
        let time = || any().named(names::is_time, "a time");
        let mut pick = picker(&cols, &[]);
        assert_eq!(pick.first(Role::X, &[time(), any()]), Some(1));
        // Then the first in the table, and a column is only picked once.
        assert_eq!(pick.first(Role::Y, &[time(), any()]), Some(0));
        assert_eq!(pick.first(Role::By, &[any()]), Some(2));
        assert_eq!(pick.first(Role::Color, &[any()]), None);
        assert_eq!(roles(pick, &cols), [Role::Y, Role::X, Role::By]);
    }

    #[test]
    fn a_flag_beats_every_rule_and_keeps_its_columns() {
        let cols = columns("free,a,b,c\n1,2,3,4\n");
        let flags = [
            Flag::new(Role::X, Some("b")),
            Flag::new(Role::By, ["c", "a"]),
        ];
        let mut pick = picker(&cols, &flags);
        assert_eq!(pick.given(Role::By), [3, 1]);
        assert!(pick.given(Role::Y).is_empty());
        assert_eq!(pick.first(Role::X, &[measure()]), Some(2));
        assert_eq!(pick.all(Role::By, &[measure()]), [3, 1]);
        assert_eq!(pick.all(Role::Y, &[measure()]), [0]);
        assert_eq!(roles(pick, &cols), [Role::Y, Role::By, Role::X, Role::By]);
    }

    #[test]
    fn a_shared_flags_column_can_have_another_role() {
        let cols = columns("a,b\n1,2\n");
        let color = |column| Flag::new(Role::Color, Some(column)).shared();
        let mut pick = picker(&cols, &[color("a")]);
        assert_eq!(pick.first(Role::X, &[measure()]), Some(0));
        assert_eq!(pick.first(Role::Color, &[]), Some(0));
        let ignored = || Role::Ignored(NOT_NEEDED.to_owned());
        assert_eq!(roles(pick, &cols), [Role::X, ignored()]);
        let flags = [Flag::new(Role::X, Some("b")), color("b")];
        let pick = picker(&cols, &flags);
        assert_eq!(pick.given(Role::Color), [1]);
        assert_eq!(roles(pick, &cols), [ignored(), Role::X]);
        let pick = picker(&cols, &[color("b")]);
        assert_eq!(roles(pick, &cols), [ignored(), Role::Color]);
    }

    #[test]
    fn all_takes_every_match_of_the_earliest_rule_with_one() {
        let cols = columns("n,up,run_id,m,on\n1,true,3,4,false\n");
        let rules = [measure(), Rule::of(&[Kind::Bool], "a bool")];
        assert_eq!(picker(&cols, &[]).all(Role::Y, &rules), [0, 3]);
        // With the measures taken, the next rule has its turn.
        let mut pick = picker(&cols, &[Flag::new(Role::X, Some("m"))]);
        pick.take(Role::By, 0, String::new());
        assert_eq!(pick.all(Role::Y, &rules), [1, 4]);
        assert!(pick.all(Role::Color, &rules).is_empty());
    }

    #[test]
    fn a_chart_can_choose_among_the_free_matches() {
        let cols = columns("a,b,c\nx,x,x\nx,y,x\n");
        let text = Rule::of(&[Kind::String], "text");
        let unique = text.clone().that(TypedColumn::unique);
        let mut pick = picker(&cols, &[]);
        assert_eq!(pick.matching(&text), [0, 1, 2]);
        assert_eq!(pick.matching(&unique), [1]);
        pick.take(Role::X, 1, String::new());
        assert_eq!(pick.matching(&text), [0, 2]);
        assert!(pick.matching(&unique).is_empty());
    }

    #[test]
    fn leaving_needs_another_column_for_the_role() {
        let x = |cols: &[TypedColumn], flags: &[Flag<Role>]| {
            let rule = measure().leaving(Role::Y, &measure());
            picker(cols, flags).first(Role::X, &[rule])
        };
        let one = columns("a,run_id\n1,2\n");
        let two = columns("a,b\n1,2\n");
        assert_eq!(x(&two, &[]), Some(0));
        // Not the column being tried, nor one that doesn't match.
        assert_eq!(x(&one, &[]), None);
        // One the role's flag names, but only if it matches.
        let y = |column| Flag::new(Role::Y, Some(column));
        assert_eq!(x(&two, &[y("b")]), Some(0));
        assert_eq!(x(&one, &[y("run_id")]), None);
        // Not one another role has.
        assert_eq!(x(&two, &[Flag::new(Role::By, Some("b"))]), None);
        let rule = measure().leaving(Role::Y, &measure());
        assert_eq!(picker(&two, &[]).all(Role::X, &[rule]), [0]);
    }

    /// `bad` is a number but for one value.
    const BAD: &str = "bad,n,m\n1,1,1\n2,2,2\nx,3,3\n";

    fn skipped(pick: Picker<Role>, cols: &[TypedColumn]) -> Vec<String> {
        let report = pick.done().report(cols).into_iter();
        report.filter(|c| c.skipped).map(|c| c.column).collect()
    }

    #[test]
    fn a_column_whose_values_dont_fit_is_passed_over() {
        let cols = columns(BAD);
        let mut pick = picker(&cols, &[]);
        assert_eq!(pick.first(Role::X, &[measure()]), Some(1));
        assert_eq!(pick.all(Role::Y, &[measure()]), [2]);
        assert_eq!(skipped(pick, &cols), ["bad"]);
        // Only if a rule reaches it.
        let mut pick = picker(&cols, &[Flag::new(Role::X, Some("n"))]);
        assert_eq!(pick.first(Role::X, &[measure()]), Some(1));
        assert_eq!(pick.matching(&measure()), [2]);
        assert!(skipped(pick, &cols).is_empty());
        // Nor is it left for another role.
        let two = columns("bad,n\n1,1\n2,2\nx,3\n");
        let mut pick = picker(&two, &[]);
        let leaving = measure().leaving(Role::Y, &measure());
        assert_eq!(pick.first(Role::X, &[leaving]), None);
        assert_eq!(skipped(pick, &two), ["bad"]);
    }

    #[test]
    fn a_rule_or_flag_can_take_cells_as_written() {
        let cols = columns(BAD);
        let written = || measure().as_written();
        let mut pick = picker(&cols, &[]);
        assert_eq!(pick.matching(&written()), [0, 1, 2]);
        // One rule passes over the column, then another takes it.
        assert_eq!(pick.first(Role::X, &[measure()]), Some(1));
        assert_eq!(pick.first(Role::Color, &[written()]), Some(0));
        assert!(skipped(pick, &cols).is_empty());
        let flag = || Flag::new(Role::Y, Some("bad")).takes(MEASURES, "a number");
        assert_eq!(
            error(&cols, &[flag()]),
            "render chart: --y bad has 1 value that isn't a number, on line 4: x\n\
             help: to draw the rest, add --type bad=number"
        );
        let mut pick = picker(&cols, &[flag().as_written()]);
        assert_eq!(pick.first(Role::Y, &[]), Some(0));
    }

    #[test]
    fn mistakes_in_flags() {
        let cols = columns(
            r#"[{"name": "a", "n": 1, "none": null}, {"name": "b", "n": 2, "none": null}]"#,
        );
        let help = "help: columns: name (string), n (number), none (empty)";
        let x = |column| Flag::new(Role::X, Some(column));
        let y = |columns: &[&str]| {
            Flag::new(Role::Y, columns).takes(MEASURES, "a number, and never will be")
        };
        for (flags, message) in [
            (vec![x("nope")], "no column named 'nope'"),
            (vec![x("n"), y(&["n"])], "'n' is given twice"),
            (vec![y(&["n", "n"])], "'n' is given twice"),
            (
                vec![y(&["n", "name"])],
                "--y name is a string column, not a number, and never will be",
            ),
            (
                vec![y(&["none"])],
                "--y none is an empty column, not a number, and never will be",
            ),
        ] {
            assert_eq!(
                error(&cols, &flags),
                format!("render chart: {message}\n{help}")
            );
        }
        let pick = picker(&cols, &[]);
        let message = format!("render chart: no name\n{help}");
        assert_eq!(pick.fail("no name".to_owned()).to_string(), message);
        let picked = pick.done();
        assert_eq!(picked.fail("no name".to_owned()).to_string(), message);
    }

    #[test]
    fn reasons_for_picking_a_column() {
        let cols = columns("n,date,seen,up,m,k\n1,2026-01-01,2026-01-01,true,2,3\n");
        let flags = [
            Flag::new(Role::By, Some("n")),
            Flag::new(Role::Color, Some("m")).shared(),
        ];
        let mut pick = picker(&cols, &flags);
        let datetime = Rule::of(&[Kind::Datetime], "a datetime");
        let time = datetime.clone().named(names::is_time, "a time");
        let bools = Rule::of(&[Kind::Bool], "a bool").unless_named(names::is_id);
        pick.first(Role::By, &[measure()]);
        pick.first(Role::X, &[time, datetime]);
        pick.all(Role::Y, &[measure(), bools]);
        pick.take(Role::Color, 3, "chosen by the chart".to_owned());
        let mut picked = pick.done();
        picked.leave_out(5, "one too many");
        let report = picked.report(&cols);
        let why: Vec<_> = report.iter().map(|c| c.picked.as_deref()).collect();
        assert_eq!(
            why,
            [
                None, // named by a flag
                Some("a datetime named like a time"),
                None, // ignored
                Some("chosen by the chart"),
                Some("a measure"), // though --color shares it
                None,              // left out after it was picked
            ]
        );
    }

    #[test]
    fn reasons_for_ignoring_a_column() {
        let cols = columns(
            r#"[{"run_id": 1, "host": "a", "host_id": "c", "env": "x", "task": "t", "date": "2026-01-01", "tags": [1], "code": 1, "none": null, "up": true, "n": 1, "m": 1},
                {"run_id": 2, "host": "b", "host_id": "d", "env": "x", "task": "u", "date": "2026-01-01", "tags": [2], "code": "x", "none": null, "up": true, "n": 1, "m": 1},
                {"run_id": 3, "host": "c", "host_id": "e", "env": "x", "task": "t", "date": "2026-01-01", "tags": [3], "code": "x", "none": null, "up": true, "n": 1, "m": 1}]"#,
        );
        let mut picked = picker(&cols, &[]).done();
        picked.leave_out(cols.len() - 1, "one too many");
        assert_eq!(
            ignored(&picked.report(&cols)),
            [
                ("run_id", "named like an ID"),
                ("host", "unique labels"),
                ("host_id", "unique labels"),
                ("env", "one value"),
                ("task", "not needed"),
                ("date", "another datetime"),
                ("tags", "nested"),
                ("code", "mixed"),
                ("none", "empty"),
                ("up", "not needed"),
                ("n", "not needed"),
                ("m", "one too many"),
            ]
        );
    }

    #[test]
    fn leaving_out_a_column_a_role_took() {
        let cols = columns("a,b\n1,2\n");
        let mut pick = picker(&cols, &[]);
        pick.all(Role::Y, &[measure()]);
        let mut picked = pick.done();
        picked.leave_out(0, "over the limit");
        let report = picked.report(&cols);
        assert_eq!(ignored(&report), [("a", "over the limit")]);
        assert_eq!(report[1].role, Role::Y);
    }
}
