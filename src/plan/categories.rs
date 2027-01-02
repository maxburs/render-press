//! Picking and ordering summarized tables for charts with categories.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::pick::{Flag, LABELS, MEASURES, Picker, Rule};
use super::report::{self, ColumnUse};
use super::times::{Calendar, DAY_US, Grid, StepUnit};
use super::types::{Kind, NO_VALUE, TypedColumn, TypedTable, is_empty, label, spelled_flag};
use super::xy::{Role, repeating_times, telling_apart};
use super::{Error, names};

const MAX_BARS: usize = 10;
const MAX_ROWS: usize = 24;
const MAX_COLUMNS: usize = 100;
pub(crate) const OVER_LIMIT: &str = "over the bar limit";
const TEXT: &[Kind] = &[Kind::String, Kind::Bool];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Direction {
    Horizontal,
    Vertical,
}

impl Direction {
    pub(crate) fn chart(self) -> &'static str {
        match self {
            Self::Horizontal => "barchart",
            Self::Vertical => "columnchart",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Category {
    pub(crate) label: String,
    /// Datetimes in milliseconds, numbers and other measures in base units.
    pub(crate) position: Option<f64>,
    /// The order seen in the input, for the layout's width cap.
    pub(crate) first: usize,
    /// Values in series-major, measure-minor order, in base units.
    pub(crate) values: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Series {
    pub(crate) label: String,
    pub(crate) state: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Categories {
    pub(crate) x: usize,
    pub(crate) y: Vec<usize>,
    pub(crate) by: Vec<usize>,
    pub(crate) groups: Vec<Category>,
    pub(crate) series: Vec<Series>,
    pub(crate) calendar: Calendar,
    pub(crate) dates_only: bool,
    pub(crate) columns: Vec<ColumnUse<Role>>,
    pub(crate) warnings: Vec<String>,
    pub(crate) category_cap: Option<CategoryCap>,
    pub(crate) summarized: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CategoryCap {
    pub(crate) count: usize,
    pub(crate) warning_index: usize,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Number(u64),
    Text(Option<String>),
}

fn written(cell: &Value) -> Option<String> {
    (!is_empty(cell)).then(|| label(cell))
}

fn numeric(kind: Kind) -> bool {
    kind == Kind::Datetime || MEASURES.contains(&kind)
}

fn key(x: &TypedColumn, row: usize, as_written: bool) -> Option<Key> {
    if !as_written && numeric(x.kind) && x.fits() {
        x.values[row].map(|v| Key::Number(if v == 0.0 { 0 } else { v.to_bits() }))
    } else {
        Some(Key::Text(written(&x.cells[row])))
    }
}

fn binned(c: &TypedColumn) -> bool {
    if c.kind != Kind::Datetime {
        return false;
    }
    let mut times: Vec<i64> = c.values.iter().flatten().map(|&v| v as i64).collect();
    times.sort_unstable();
    times.dedup();
    if times.is_empty() {
        return false;
    }
    let dates = c.calendar.has_dates();
    let utc = dates && times.iter().all(|&t| t % DAY_US == 0);
    let local = (times.iter()).all(|&t| c.calendar.starts_day(t as f64 / 1000.0));
    // Times of day that repeat are slots, as 09:00, 12:00 and 15:00 in each
    // region are.
    let slots = c.is_undated() && c.distinct * 2 <= c.present;
    utc || local
        || slots
        || Grid::of(&times, c.calendar.zone())
            .is_some_and(|grid| grid.unit == StepUnit::Months || grid.step % 60_000_000 == 0)
}

fn is_row_id(c: &TypedColumn, rows: usize) -> bool {
    names::is_id(&c.name)
        && c.present == rows
        && c.kind != Kind::Nested
        && c.cells.iter().map(label).collect::<HashSet<_>>().len() == rows
}

fn different(c: &TypedColumn) -> bool {
    if c.kind == Kind::Datetime {
        let mut times = c.values.iter().flatten();
        times.next().is_some_and(|first| times.any(|t| t != first))
    } else {
        written_varies(c)
    }
}

fn split(groups: &[Option<usize>], col: &TypedColumn) -> (Vec<Option<usize>>, usize) {
    let mut ids = HashMap::new();
    let rows = groups
        .iter()
        .zip(&col.cells)
        .map(|(group, cell)| {
            let next = ids.len();
            group.map(|g| *ids.entry((g, written(cell))).or_insert(next))
        })
        .collect();
    (rows, ids.len())
}

fn sharing(groups: &[Option<usize>]) -> Vec<Vec<usize>> {
    let mut shared: HashMap<usize, Vec<usize>> = HashMap::new();
    for (row, group) in groups.iter().enumerate() {
        if let Some(group) = group {
            shared.entry(*group).or_default().push(row);
        }
    }
    shared.into_values().filter(|rows| rows.len() > 1).collect()
}

pub(crate) fn plan(
    direction: Direction,
    table: &TypedTable,
    x: Option<&str>,
    y: &[String],
    by: &[String],
) -> Result<Categories, Error> {
    let (cols, rows) = (&table.columns, table.rows);
    let flags = [
        Flag::new(Role::X, "x", x)
            .takes(LABELS, "a category")
            .as_written(),
        Flag::new(Role::Y, "y", y).takes(MEASURES, "a number, percent, duration or file size"),
        Flag::new(Role::By, "by", by)
            .takes(LABELS, "a category")
            .as_written(),
    ];
    let mut pick = Picker::new(direction.chart(), cols, &flags)?;
    let varied = |c: &TypedColumn| different(c) || rows == 1;
    let bins = Rule::of(&[Kind::Datetime], "a binned datetime");
    let dated_bins = bins.clone().that(|c| !c.is_undated());
    let times = Rule::of(&[Kind::Datetime], "a time of day").that(TypedColumn::is_undated);
    let text = Rule::of(TEXT, "a category");
    let ids = Rule::of(TEXT, "an identifier used as a category");
    let measure = Rule::of(MEASURES, "a measure")
        .unless_named(names::is_id)
        .unless_named(names::is_state);
    let text_category = Rule::of(LABELS, "a category read as text")
        .as_written()
        .that(TypedColumn::can_be_read_as_text)
        .leaving(Role::Y, &measure);
    let is_binned: Vec<_> = cols.iter().map(binned).collect();
    let datetime = |i: usize| varied(&cols[i]) && is_binned[i];
    let category = |i: usize| varied(&cols[i]) && !is_row_id(&cols[i], rows);
    // Where text names every row, its time of day says something about it, as
    // each store's opening time does.
    let named_rows = (pick.matching(&text).into_iter())
        .any(|i| category(i) && cols[i].present == rows && cols[i].unique());
    let slot = |i: usize| datetime(i) && !named_rows;
    let identifier = |i: usize| varied(&cols[i]);
    let written_category = |i: usize| rows == 1 || written_varies(&cols[i]);
    let x_given = x.is_some();
    let x = pick
        .first_where(
            Role::X,
            [
                (&dated_bins, &datetime as &dyn Fn(usize) -> bool),
                (&bins, &slot),
                (&text, &category),
                (&ids, &identifier),
                (&times, &identifier),
                (&text_category, &written_category),
            ],
        )
        .ok_or_else(|| pick.fail("nothing to draw: no category column; use --x".into()))?;
    let cat = &cols[x];
    let category_as_written = cat.can_be_read_as_text();
    let mut lookup = HashMap::new();
    let mut first_rows = Vec::new();
    let cat_of: Vec<_> = (0..rows)
        .map(|r| {
            let key = key(cat, r, category_as_written)?;
            Some(*lookup.entry(key).or_insert_with(|| {
                first_rows.push(r);
                first_rows.len() - 1
            }))
        })
        .collect();
    let present = cat_of.iter().flatten().count();
    if present == 0 {
        return Err(pick.fail(format!(
            "nothing to draw: {} has no usable categories",
            cat.name
        )));
    }
    let mut row_groups = cat_of.clone();
    let mut distinct = first_rows.len();
    let repeated = distinct < present;
    let by_given = !by.is_empty();
    let mut by = pick.given(Role::By).to_vec();
    let series = Rule::of(TEXT, "a repeated category")
        .as_written()
        .that(|c| {
            let mut seen = HashSet::new();
            (TEXT.contains(&c.kind)
                || (!c.fits() && names::is_id(&c.name) && c.distinct > 1 && !c.unique()))
                && c.cells.iter().any(|cell| !seen.insert(written(cell)))
                && different(c)
        });
    let state = Rule::of(LABELS, "a state")
        .named(names::is_state, "a state")
        .as_written();
    let states = pick.matching(&state);
    if !by_given {
        let repeats: HashSet<_> = pick.matching(&series).into_iter().collect();
        let states: HashSet<_> = states.iter().copied().collect();
        by = (0..cols.len())
            .filter(|&i| repeats.contains(&i) || (states.contains(&i) && written_varies(&cols[i])))
            .filter(|&i| {
                let (groups, count) = split(&row_groups, &cols[i]);
                if count <= distinct {
                    return false;
                }
                pick.take(Role::By, i, "splits rows that share a category".to_owned());
                row_groups = groups;
                distinct = count;
                true
            })
            .collect();
        // Then numbers with a few words, such as devices 1, 2 and A, or times
        // of day beside dates, if they tell apart the rows that share a
        // category, as in a line chart.
        let words = Rule::of(&[Kind::String], "a repeated category")
            .as_written()
            .that(|c| !c.fits() && c.distinct > 1 && !c.unique());
        let shared = sharing(&row_groups);
        let words = (pick.matching(&words).into_iter())
            .chain(pick.matching(&repeating_times()))
            .filter(|&i| !pick.skipped(i))
            .collect();
        if let Some(i) = telling_apart(cols, words, &shared) {
            pick.take(
                Role::By,
                i,
                "tells apart rows that share a category".to_owned(),
            );
            (row_groups, distinct) = split(&row_groups, &cols[i]);
            by.push(i);
        }
        let quantities = Rule::of(
            &[Kind::Duration, Kind::Filesize, Kind::Percent],
            "a repeated quantity",
        )
        .that(TypedColumn::label_like);
        let y_given = pick.given(Role::Y).to_vec();
        let measures = pick.matching(&measure);
        let candidates = pick
            .matching(&quantities)
            .into_iter()
            .filter(|&i| y_given.iter().any(|&y| y != i) || measures.iter().any(|&y| y != i))
            .collect();
        let shared = sharing(&row_groups);
        if let Some(i) = telling_apart(cols, candidates, &shared) {
            pick.take(
                Role::By,
                i,
                "quantity that tells apart rows sharing a category".to_owned(),
            );
            (row_groups, distinct) = split(&row_groups, &cols[i]);
            by.push(i);
        }
    } else {
        for &i in &by {
            (row_groups, distinct) = split(&row_groups, &cols[i]);
        }
    }
    let y_given = pick.given(Role::Y).to_vec();
    let mut y = pick.all(Role::Y, &[measure]);
    y.sort_unstable();
    let mut picked = pick.done();
    let events: Vec<_> = if repeated && !by_given {
        (cols.iter().enumerate())
            .filter(|&(i, c)| {
                (c.kind == Kind::Datetime && different(c) && !is_binned[i] && i != x)
                    || is_row_id(c, rows)
            })
            .map(|(_, c)| c.name.as_str())
            .collect()
    } else {
        Vec::new()
    };
    if !events.is_empty() {
        let mut keys = vec![cat.name.as_str()];
        keys.extend(states.first().map(|&i| cols[i].name.as_str()));
        return Err(picked.fail(format!(
            "the {rows} rows look like events: {} repeats, and the table has unbinned times or unique IDs ({}). Count them first:\n{}",
            cat.name, events.join(", "), summarize(&keys, None)
        )));
    }
    if y.is_empty() {
        return Err(picked.fail(format!(
            "nothing to plot: no number, percent, duration or file-size measure. \
             Count the rows first:\n{}",
            summarize(&[&cat.name], None)
        )));
    }
    if distinct < present {
        let suggested = (cols.iter().enumerate()).find(|&(i, c)| {
            i != x
                && !by.contains(&i)
                && !y_given.contains(&i)
                && ((c.fits() && LABELS.contains(&c.kind)) || (!c.fits() && names::is_id(&c.name)))
                && (y.len() > 1 || y[0] != i)
                && split(&row_groups, c).1 == present
        });
        let suggestion = suggested.map_or_else(String::new, |(i, c)| {
            let names: Vec<_> = by
                .iter()
                .chain(&[i])
                .map(|&i| cols[i].name.as_str())
                .collect();
            let argument = names.join(",");
            let quoted = if names.iter().all(|n| bare(n)) {
                argument
            } else {
                shell_quote(&argument)
            };
            format!(" If {} names a series, try --by {quoted}.", c.name)
        });
        let sum = y
            .iter()
            .filter(|&&i| suggested.is_none_or(|(suggested, _)| i != suggested))
            .map(|&i| &cols[i])
            .find(|c| adds_up(c));
        let what = sum.map_or_else(|| "count the rows".into(), |c| format!("add up {}", c.name));
        // Adding up the same time on different days would be wrong.
        let midnight = cat.caveats.midnight_warning(&cat.name);
        let midnight = midnight.map_or_else(String::new, |warning| format!(" {warning}."));
        return Err(picked.fail(format!(
            "rows share a {}, and nothing tells them apart.{suggestion}{midnight} To {what} by {}:\n{}",
            cat.name,
            cat.name,
            summarize(&[&cat.name], sum)
        )));
    }

    let dates = cat.kind == Kind::Datetime && cat.fits();
    let calendar = match dates {
        true => cat.calendar.clone(),
        false => Calendar::default(),
    };
    let dates_only = dates
        && first_rows
            .iter()
            .all(|&r| calendar.starts_day(cat.values[r].unwrap() / 1000.0));
    let mut warnings = Vec::new();
    if !cat.fits()
        && let Some(m) = &cat.caveats.misfits
    {
        let warning = format!(
            "{} is drawn as text, in the table's order: {}, {}",
            cat.name,
            m.why(cat.kind),
            m.place()
        );
        warnings.push(match m.fix(&cat.name, cat.kind) {
            Some((_, fix)) => {
                let fix = if x_given {
                    fix
                } else {
                    format!("{} {fix}", spelled_flag("--x", &cat.name))
                };
                format!("{warning}. To draw the rest in order: {fix}")
            }
            None => warning,
        });
    }
    let missing = (0..rows)
        .filter(|&r| cat_of[r].is_none() && !cat.misfit(r))
        .count();
    let already_reported = cat.caveats.missing.as_ref().map_or(0, |m| m.count);
    if missing > already_reported {
        warnings.push(format!(
            "left out {} rows with no {}",
            missing - already_reported,
            cat.name
        ));
    }
    let mut left = Vec::new();
    if y.len() > MAX_BARS {
        for i in y.split_off(MAX_BARS) {
            picked.leave_out(i, OVER_LIMIT);
            left.push(cols[i].name.clone());
        }
    }
    let series_cap = MAX_BARS / y.len();
    let mut series_ids = HashMap::new();
    let mut series = Vec::new();
    let series_of: Vec<_> = cat_of
        .iter()
        .enumerate()
        .map(|(r, cat)| {
            (*cat)?;
            let parts: Vec<_> = by.iter().map(|&i| written(&cols[i].cells[r])).collect();
            let next = series_ids.len();
            let index = *series_ids.entry(parts).or_insert_with_key(|parts| {
                let label = parts
                    .iter()
                    .map(|p| p.as_deref().unwrap_or(NO_VALUE))
                    .collect::<Vec<_>>()
                    .join(" · ");
                if next < series_cap {
                    let state = (by.len() == 1 && names::is_state(&cols[by[0]].name))
                        .then(|| label.clone());
                    series.push(Series { label, state });
                } else {
                    left.push(label);
                }
                next
            });
            (index < series_cap).then_some(index)
        })
        .collect();
    let bars = y.len() * series.len();
    let cap = match direction {
        Direction::Horizontal => MAX_ROWS,
        Direction::Vertical => MAX_COLUMNS / bars,
    };
    if !left.is_empty() {
        let names = left[..left.len().min(5)].join(", ");
        let more = match left.len().saturating_sub(5) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        warnings.push(format!(
            "left out {names}{more} to draw at most {MAX_BARS} bars per category"
        ));
    }
    let category_cap = if first_rows.len() > cap {
        let count = first_rows.len() - cap;
        let warning_index = warnings.len();
        warnings.push(cap_warning(count, dates));
        Some(CategoryCap {
            count,
            warning_index,
        })
    } else {
        None
    };
    let mut groups: Vec<_> = first_rows
        .into_iter()
        .take(cap)
        .enumerate()
        .map(|(first, r)| {
            let position = (!category_as_written && numeric(cat.kind) && cat.fits())
                .then(|| cat.values[r].unwrap());
            let label = if dates {
                calendar.text(position.unwrap() as i64)
            } else {
                label(&cat.cells[r])
            };
            Category {
                label,
                position: position.map(|v| if dates { v / 1000.0 } else { v }),
                first,
                values: vec![None; bars],
            }
        })
        .collect();
    for (r, (cat, series)) in cat_of.into_iter().zip(series_of).enumerate() {
        if let Some(group) = cat.and_then(|i| groups.get_mut(i))
            && let Some(s) = series
        {
            for (m, &i) in y.iter().enumerate() {
                let value = &mut group.values[s * y.len() + m];
                debug_assert!(value.is_none(), "each row has bars of its own");
                *value = cols[i].values[r];
            }
        }
    }
    if !category_as_written && numeric(cat.kind) && cat.fits() {
        groups.sort_by(|a, b| a.position.unwrap().total_cmp(&b.position.unwrap()));
    }
    let mut columns = picked.report(cols);
    if category_as_written {
        columns[x].kind = Kind::String;
        columns[x].caveats = Default::default();
        columns[x].converted = false;
        columns[x].given = None;
    }
    warnings.extend(report::column_warnings(
        &table.warnings,
        &calendar,
        &columns,
    ));
    let summarized = if repeated {
        "x and the series tell every row apart"
    } else {
        "x tells every row apart"
    };
    Ok(Categories {
        x,
        y,
        by,
        groups,
        series,
        calendar,
        dates_only,
        columns,
        warnings,
        category_cap,
        summarized,
    })
}

fn written_varies(c: &TypedColumn) -> bool {
    let mut cells = c.cells.iter().map(written);
    cells
        .next()
        .is_some_and(|first| cells.any(|cell| cell != first))
}

pub(crate) fn cap_warning(count: usize, dates: bool) -> String {
    let fix = if dates {
        "filter the table or bin dates by a longer step"
    } else {
        "filter the table"
    };
    format!("left out {count} categories to fit the chart; {fix}")
}

fn adds_up(c: &TypedColumn) -> bool {
    if c.kind == Kind::Percent {
        return false;
    }
    let name = c
        .named
        .as_ref()
        .and_then(|n| n.title.as_deref())
        .unwrap_or(&c.name);
    !names::words(name).iter().any(|w| {
        matches!(
            w.as_str(),
            "rate"
                | "ratio"
                | "avg"
                | "average"
                | "mean"
                | "median"
                | "percentile"
                | "min"
                | "minimum"
                | "max"
                | "maximum"
                | "percent"
                | "percentage"
        ) || w
            .strip_prefix('p')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

fn bare(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn summarize(keys: &[&str], sum: Option<&TypedColumn>) -> String {
    let literal = |name: &str| serde_json::to_string(name).expect("a string serializes");
    let nu = |name: &str| {
        if bare(name) {
            name.to_owned()
        } else {
            literal(name)
        }
    };
    let jq_field = |name: &str| {
        let field = nu(name);
        if field == name {
            format!(".{field}")
        } else {
            format!(".[{field}]")
        }
    };
    let mut jq: Vec<_> = keys
        .iter()
        .map(|&k| format!("{}: .[0]{}", literal(k), jq_field(k)))
        .collect();
    let group = keys
        .iter()
        .map(|&k| jq_field(k))
        .collect::<Vec<_>>()
        .join(", ");
    let select = keys.iter().map(|&k| nu(k)).collect::<Vec<_>>().join(" ");
    let mut note = String::new();
    let pipeline = match sum {
        Some(c) => {
            let y = &c.name;
            if c.cells
                .iter()
                .filter_map(Value::as_str)
                .any(|s| s.parse::<f64>().is_err())
            {
                note = format!(
                    "\n  First convert {y}'s text values to numbers in a common unit, and replace missing words with null."
                );
            }
            jq.push(format!(
                "{}: (map({} | select(. != null) | tonumber) | add)",
                literal(y),
                jq_field(y)
            ));
            format!(
                "group-by {select} --to-table | update items {{ let values = ($in | get {}? | compact); if ($values | is-empty) {{ null }} else {{ let values = if (($values | first | describe) == 'string') {{ $values | into float }} else {{ $values }}; $values | math sum }} }} | rename {select} {}",
                nu(y),
                nu(y)
            )
        }
        None => {
            let count = ["count", "rows", "row_count"]
                .into_iter()
                .find(|k| !keys.contains(k))
                .unwrap();
            jq.push(format!("{count}: length"));
            let rename = if count == "count" {
                String::new()
            } else {
                format!(" | rename value {count}")
            };
            format!("select {select} | uniq --count{rename} | flatten")
        }
    };
    let jq = shell_quote(&format!("group_by({group}) | map({{{}}})", jq.join(", ")));
    format!("  {pipeline}\n  jq {jq}{note}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::types::type_table;
    use crate::{input, plan::Options};

    fn read(data: &str, chart: Direction) -> TypedTable {
        type_table(
            input::read(data.as_bytes()).unwrap(),
            chart.chart(),
            false,
            &Options::default(),
        )
        .unwrap()
    }

    fn bars(data: &str, x: Option<&str>, y: &[&str], by: &[&str]) -> Result<Categories, Error> {
        let direction = Direction::Horizontal;
        let table = read(data, direction);
        let names = |fields: &[&str]| fields.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        plan(direction, &table, x, &names(y), &names(by))
    }

    #[test]
    fn summarized_pipelines_keep_input_order_and_state_series() {
        let p = bars(
            "pipeline,status,runs,ignored_id\nz,200,11,1\nz,error,5,1\na,500,3,1",
            None,
            &[],
            &[],
        )
        .unwrap();
        assert_eq!((p.x, p.y, p.by), (0, vec![2], vec![1]));
        assert_eq!(
            p.groups
                .iter()
                .map(|g| g.label.as_str())
                .collect::<Vec<_>>(),
            ["z", "a"]
        );
        assert_eq!(p.groups[1].values, [None, None, Some(3.0)]);
        assert_eq!(p.series[1].state.as_deref(), Some("error"));
        assert_eq!(p.summarized, "x and the series tell every row apart");
        assert!(
            p.columns[1]
                .picked
                .as_ref()
                .unwrap()
                .contains("share a category")
        );
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn binned_days_win_over_text_and_sort_after_the_cap() {
        let mut data = "pipeline,day,runs\n".to_owned();
        for day in (1..=28).rev() {
            data.push_str(&format!(
                "{},2026-02-{day:02},1\n",
                if day % 2 == 0 { "test" } else { "build" }
            ));
        }
        let p = bars(&data, None, &[], &[]).unwrap();
        assert_eq!(p.x, 1);
        assert!(p.dates_only);
        assert_eq!(p.calendar, Calendar::Written);
        assert_eq!(p.groups.len(), 24);
        assert_eq!(p.groups[0].label, "2026-02-05");
        assert_eq!(p.groups[23].first, 0);
        assert!(p.warnings.join("\n").contains("left out 4 categories"));
    }

    #[test]
    fn times_even_in_months_or_local_time_are_binned() {
        let zone = crate::plan::Zone::named("America/Los_Angeles").unwrap();
        // Monthly at 06:00 UTC, and daily at 06:00 in Los Angeles, where
        // clocks go back on 2026-11-01.
        for days in [
            [
                "2026-01-01T06",
                "2026-02-01T06",
                "2026-03-01T06",
                "2026-04-01T06",
            ],
            [
                "2026-10-30T13",
                "2026-10-31T13",
                "2026-11-01T14",
                "2026-11-02T14",
            ],
        ] {
            let rows: String = days
                .iter()
                .map(|d| format!("a{d},{d}:00:00Z,1\n"))
                .collect();
            let table = input::read(format!("pipeline,at,runs\n{rows}").as_bytes()).unwrap();
            let options = Options {
                zone: zone.clone(),
                ..Options::default()
            };
            let direction = Direction::Vertical;
            let table = type_table(table, direction.chart(), false, &options).unwrap();
            assert_eq!(
                plan(direction, &table, None, &[], &[]).unwrap().x,
                1,
                "{days:?}"
            );
        }
    }

    #[test]
    fn dates_with_bad_values_warn_when_skipped_or_named() {
        let data = "day,pipeline,runs\n2026-02-02,a,3\n2026-02-01,b,4\n2026-13-45,c,5";
        let auto = bars(data, None, &[], &[]).unwrap();
        assert_eq!(auto.x, 1);
        assert!(auto.warnings.join("\n").contains("--type day=datetime"));
        let explicit = bars(data, Some("day"), &[], &[]).unwrap();
        assert_eq!(explicit.columns[explicit.x].kind, Kind::String);
        assert_eq!(explicit.groups[0].label, "2026-02-02");
        assert!(explicit.warnings[0].contains("drawn as text"));
        assert!(explicit.warnings[0].contains("2026-13-45"));
        assert!(explicit.warnings[0].contains("--type day=datetime"));
        let err = bars(&data.replace(",b,", ",a,"), None, &[], &[])
            .unwrap_err()
            .to_string();
        assert!(!err.contains("--by"), "{err}");
        assert!(err.ends_with("--type day=datetime"), "{err}");
    }

    #[test]
    fn a_bad_binned_date_cannot_become_a_series() {
        let data = "day,city,temp\n\
                    2026-01-01,a,10\n\
                    2026-01-01,b,20\n\
                    2026-01-02,a,11\n\
                    2026-01-02,b,21\n\
                    2026-01-03,a,12\n\
                    2026-01-03,b,22\n\
                    2026-13-45,a,13\n\
                    2026-13-45,b,23";
        let error = bars(data, None, &[], &[]).unwrap_err().to_string();
        assert!(error.contains("rows share a city"), "{error}");
        assert!(error.contains("day was left out"), "{error}");
        assert!(error.contains("--type day=datetime"), "{error}");
        assert!(!error.contains("by=day"), "{error}");
    }

    #[test]
    fn only_bad_measures_the_chart_would_take_warn() {
        let data = "pipeline,runs,retries,run_id\na,3,1,1\nb,4,0,2\nc,about 40,2,bad";
        let p = bars(data, None, &[], &[]).unwrap();
        assert_eq!(p.y, [2]);
        let warning = p.warnings.join("\n");
        assert!(warning.contains("--type runs=number"), "{warning}");
        assert!(!warning.contains("run_id"), "{warning}");
        let err = bars(data, None, &["runs"], &[]).unwrap_err().to_string();
        assert!(err.contains("about 40"), "{err}");
    }

    #[test]
    fn raw_events_fail_even_if_series_could_split_them() {
        let data = "pipeline,result,started_at,run_id,runs\n\
                            build,failed,2026-02-01T10:01:01Z,1,1\n\
                            build,passed,2026-02-01T10:03:02Z,2,1\n\
                            test,passed,oops,3,1";
        let err = bars(data, None, &[], &[]).unwrap_err().to_string();
        for part in [
            "look like events",
            "(started_at, run_id)",
            "select pipeline result | uniq --count | flatten",
            "group_by(.pipeline, .result)",
        ] {
            assert!(err.contains(part), "{err}");
        }
        assert!(bars(data, None, &[], &["result"]).is_ok());
    }

    #[test]
    fn duplicate_rows_suggest_only_a_series_that_preserves_a_measure() {
        let data = "region,code,min_took_ms,took_min\na,11,20,2\na,22,20,3\nb,11,10,1";
        let err = bars(data, None, &[], &[]).unwrap_err().to_string();
        assert!(err.contains("--by code"), "{err}");
        assert!(err.contains("add up took_min"), "{err}");
        assert!(err.contains("map(.took_min | select"), "{err}");
        let err = bars("region,code\na,11\na,22", Some("region"), &[], &[])
            .unwrap_err()
            .to_string();
        assert!(!err.contains("--by"), "{err}");
    }

    #[test]
    fn numbers_with_a_few_words_split_series_as_in_a_line_chart() {
        let mut data = "day,device_id,readings\n".to_owned();
        for day in 1..=2 {
            for device in ["1", "2", "3", "A"] {
                data.push_str(&format!("2026-02-0{day},{device},{day}\n"));
            }
        }
        for name in ["device_id", "device"] {
            let p = bars(&data.replace("device_id", name), None, &[], &[]).unwrap();
            assert_eq!((p.x, p.by.as_slice()), (0, &[1][..]), "{name}");
            let series: Vec<_> = p.series.iter().map(|s| s.label.as_str()).collect();
            assert_eq!(series, ["1", "2", "3", "A"], "{name}");
        }
        let err = bars(
            &data.replace(",3,", ",1,").replace("device_id", "device"),
            None,
            &[],
            &[],
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("nothing tells them apart"), "{err}");
        let mut blanks = "day,device_id,readings\n".to_owned();
        for (day, device) in [(1, "1"), (1, "2"), (1, ""), (2, "A"), (2, "3"), (2, "")] {
            blanks.push_str(&format!("2026-02-0{day},{device},1\n"));
        }
        let err = bars(&blanks, None, &[], &[]).unwrap_err().to_string();
        assert!(err.contains("nothing tells them apart"), "{err}");
        assert!(err.contains("try --by device_id"), "{err}");
    }

    #[test]
    fn written_quantities_can_be_categories_without_changing_their_labels() {
        for (values, text) in [
            (
                ["6G", "4G", "4GB"],
                "file sizes, including equivalent spellings",
            ),
            (["1m", "5m", "10m"], "durations"),
            (["45%", "75%", "100%"], "percents"),
            (["1,234", "2,345", "3,456"], "grouped numbers"),
            (["10:30:00", "11:30:00", "12:30:00"], "clock-like durations"),
        ] {
            let data = format!(
                "plan,users\n\"{}\",3\n\"{}\",4\n\"{}\",5",
                values[0], values[1], values[2]
            );
            let p = bars(&data, None, &[], &[]).unwrap();
            assert_eq!((p.x, p.y.as_slice()), (0, &[1][..]), "{text}");
            assert_eq!(
                p.groups
                    .iter()
                    .map(|group| group.label.as_str())
                    .collect::<Vec<_>>(),
                values,
                "{text}"
            );
            assert_eq!(p.columns[p.x].kind, Kind::String, "{text}");
            assert!(p.warnings.is_empty(), "{text}: {:?}", p.warnings);
        }
        let explicit = bars("plan,users\n4G,3\n5G,4\n6G,5", Some("plan"), &[], &[]).unwrap();
        assert_eq!(explicit.groups[0].label, "4G");
        assert!(explicit.warnings.is_empty(), "{:?}", explicit.warnings);
        let error = bars("plan\n4G\n5G", None, &[], &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains("no category column; use --x"), "{error}");
    }

    #[test]
    fn columns_with_bad_values_can_be_fallback_categories_read_as_text() {
        for (data, category, labels, fix) in [
            (
                "bucket,count\n10ms,1\n100ms,2\n+Inf,3",
                "bucket",
                ["10ms", "100ms", "+Inf"],
                "--type bucket=duration",
            ),
            (
                "tier,users\n4G,1\n5G,2\nlegacy,3",
                "tier",
                ["4G", "5G", "legacy"],
                "--type tier=filesize",
            ),
            (
                "day,users\n2026-01-02,1\n2026-01-01,2\n2026-13-45,3",
                "day",
                ["2026-01-02", "2026-01-01", "2026-13-45"],
                "--type day=datetime",
            ),
            (
                "size,users\n38,1\n40,2\nM,3",
                "size",
                ["38", "40", "M"],
                "--type size=number",
            ),
        ] {
            let plan = bars(data, None, &[], &[]).unwrap();
            assert_eq!(plan.columns[plan.x].column, category);
            assert_eq!(plan.columns[plan.x].kind, Kind::String);
            assert_eq!(
                plan.groups
                    .iter()
                    .map(|group| group.label.as_str())
                    .collect::<Vec<_>>(),
                labels
            );
            let warning = plan.warnings.join("\n");
            assert!(warning.contains("is drawn as text"), "{warning}");
            assert!(warning.contains(labels[2]), "{warning}");
            assert!(
                warning.contains(&format!("--x {category} {fix}")),
                "{warning}"
            );
        }
        let error = bars("bucket\n10ms\n100ms\n+Inf", None, &[], &[])
            .unwrap_err()
            .to_string();
        assert!(error.contains("no category column; use --x"), "{error}");
    }

    #[test]
    fn bad_datetime_categories_can_vary_only_as_written() {
        let data = "day,users\n\
                    2026-01-01T00:00:00Z,1\n\
                    2025-12-31T19:00:00-05:00,2\n\
                    2026-01-01T00:00:00+00:00,3\n\
                    2026-13-45,4\n\
                    2026-02-31,5";
        let plan = bars(data, None, &[], &[]).unwrap();
        assert_eq!(plan.columns[plan.x].kind, Kind::String);
        assert_eq!(
            plan.groups
                .iter()
                .map(|group| group.label.as_str())
                .collect::<Vec<_>>(),
            [
                "2026-01-01T00:00:00Z",
                "2025-12-31T19:00:00-05:00",
                "2026-01-01T00:00:00+00:00",
                "2026-13-45",
                "2026-02-31",
            ]
        );
        assert!(plan.warnings.join("\n").contains("2026-13-45"));
    }

    #[test]
    fn written_quantities_split_rows_that_share_a_category() {
        for (values, text) in [
            (["4G", "5G"], "file sizes"),
            (["1m", "5m"], "durations"),
            (["45%", "75%"], "percents"),
        ] {
            let data = format!(
                "region,plan,users\neast,{},3\neast,{},4\nwest,{},5\nwest,{},6",
                values[0], values[1], values[0], values[1]
            );
            let p = bars(&data, None, &[], &[]).unwrap();
            assert_eq!(
                (p.x, p.by.as_slice(), p.y.as_slice()),
                (0, &[1][..], &[2][..]),
                "{text}"
            );
            assert_eq!(
                p.series
                    .iter()
                    .map(|series| series.label.as_str())
                    .collect::<Vec<_>>(),
                values,
                "{text}"
            );
        }
    }

    #[test]
    fn a_quantity_that_does_not_tell_categories_apart_is_not_a_series() {
        let data = "region,plan,users\neast,4G,3\neast,4G,4\nwest,5G,5\nwest,4G,6";
        let error = bars(data, None, &[], &[]).unwrap_err().to_string();
        assert!(error.contains("nothing tells them apart"), "{error}");
        assert!(!error.contains("try --by plan"), "{error}");
    }

    #[test]
    fn percents_are_not_suggested_for_aggregation() {
        let data = "region,load,requests\neast,45%,3\neast,45%,3\nwest,75%,4\nwest,75%,4";
        let error = bars(data, None, &[], &[]).unwrap_err().to_string();
        assert!(error.contains("add up requests"), "{error}");
        assert!(!error.contains("add up load"), "{error}");
        let data = "region,load\neast,45%\neast,45%\nwest,75%\nwest,75%";
        let error = bars(data, None, &[], &[]).unwrap_err().to_string();
        assert!(error.contains("count the rows"), "{error}");
        assert!(!error.contains("add up load"), "{error}");
    }

    #[test]
    fn missing_and_literal_none_categories_are_not_the_same() {
        let p = bars("region,count\n,3\n(none),7\nunknown,12", None, &[], &[]).unwrap();
        assert_eq!(p.groups[0].label, "(none)");
        assert_eq!(p.groups[1].label, "(none)");
        assert_eq!(p.groups[2].label, "unknown");
        assert_eq!(p.groups[1].values, [Some(7.0)]);
    }

    #[test]
    fn requires_a_category_and_measure_and_rejects_nested_flags() {
        let err = bars("x,y\n1,4\n2,5", None, &[], &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("no category column; use --x"), "{err}");
        let err = bars("region\na\nb", None, &[], &[])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("select region | uniq --count | flatten"),
            "{err}"
        );
        let err = bars(r#"[{"nested":[1],"count":3}]"#, Some("nested"), &[], &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("not a category"), "{err}");
    }

    #[test]
    fn a_warning_names_only_the_first_few_series_left_out() {
        let rows: String = (0..40).map(|i| format!("a,s{i},3\n")).collect();
        let direction = Direction::Horizontal;
        let table = read(&format!("team,user,runs\n{rows}"), direction);
        let p = plan(direction, &table, Some("team"), &[], &["user".to_owned()]).unwrap();
        assert_eq!(
            p.warnings[0],
            "left out s10, s11, s12, s13, s14 and 25 more to draw at most 10 bars per category"
        );
    }

    #[test]
    fn first_series_and_measures_count_toward_the_column_cap() {
        let mut data = "day,status,runs,retries\n".to_owned();
        for day in (1..=12).rev() {
            for state in 0..6 {
                data.push_str(&format!("2026-02-{day:02},s{state},3,4\n"));
            }
        }
        let direction = Direction::Vertical;
        let p = plan(direction, &read(&data, direction), None, &[], &[]).unwrap();
        assert_eq!(p.series.len(), 5);
        assert_eq!(p.groups.len(), 10);
        assert_eq!(p.groups[0].label, "2026-02-03");
        assert_eq!(p.groups[0].values.len(), 10);
        assert!(p.warnings[0].starts_with("left out s5"));
        assert!(p.warnings[1].starts_with("left out 2 categories"));
    }
}
