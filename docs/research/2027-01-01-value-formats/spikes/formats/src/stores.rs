//! The candidates, each answering what `render` asks of a column.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::Hash;

use crate::exact::Exact;

/// A column's values. Rows passed to these methods have a value.
pub trait Store {
    const NAME: &'static str;
    /// Reads numbers as written, with an empty cell where there's no value.
    fn read(cells: &[String]) -> Self;
    /// Whether two rows share a place, as repeated x values do.
    fn same(&self, a: usize, b: usize) -> bool;
    fn order(&self, a: usize, b: usize) -> Ordering;
    /// How far a row's value is from another's, as an axis places it from
    /// its start.
    fn from(&self, a: usize, start: usize) -> f64;
    /// The total, as a stack's top or a sorted legend needs it.
    fn total(&self) -> String;
    /// The digits to show for a row, without the cell it was read from.
    fn digits(&self, r: usize) -> String;
    /// How many different values there are.
    fn distinct(&self) -> usize;
    /// Every value as a float, to draw.
    fn floats(&self) -> Vec<Option<f64>>;
    fn heap(&self) -> usize;
}

pub fn count<T: Hash + Eq>(values: impl Iterator<Item = T>) -> usize {
    values.collect::<HashSet<T>>().len()
}

pub fn heap<T>(v: &Vec<T>) -> usize {
    v.capacity() * size_of::<T>()
}

fn parse(cell: &str) -> Option<f64> {
    cell.parse().ok().filter(|v: &f64| v.is_finite())
}

/// What `render` does today.
pub struct Floats(Vec<Option<f64>>);

impl Store for Floats {
    const NAME: &'static str = "Floats (today)";
    fn read(cells: &[String]) -> Floats {
        Floats(cells.iter().map(|c| parse(c)).collect())
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.0[a] == self.0[b]
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        self.0[a].partial_cmp(&self.0[b]).unwrap()
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        match (self.0[a], self.0[start]) {
            (Some(a), Some(b)) => a - b,
            _ => f64::NAN,
        }
    }
    fn total(&self) -> String {
        self.0.iter().flatten().sum::<f64>().to_string()
    }
    fn digits(&self, r: usize) -> String {
        self.0[r].map_or("none".into(), |v| v.to_string())
    }
    fn distinct(&self) -> usize {
        count(self.0.iter().flatten().map(|v| v.to_bits()))
    }
    fn floats(&self) -> Vec<Option<f64>> {
        self.0.clone()
    }
    fn heap(&self) -> usize {
        heap(&self.0)
    }
}

/// Floats, going back to the cell where two are too close to tell apart.
pub struct FloatsAndCells {
    floats: Vec<Option<f64>>,
    cells: Vec<String>,
}

impl FloatsAndCells {
    fn exact(&self, r: usize) -> Exact {
        Exact::parse(&self.cells[r]).unwrap_or(Exact::ZERO)
    }
    /// Whether the floats are so close that rounding could matter.
    fn close(&self, a: usize, b: usize) -> bool {
        match (self.floats[a], self.floats[b]) {
            (Some(a), Some(b)) => (a - b).abs() <= a.abs().max(b.abs()) * 1e-9,
            _ => true,
        }
    }
}

impl Store for FloatsAndCells {
    const NAME: &'static str = "Floats and cells";
    fn read(cells: &[String]) -> FloatsAndCells {
        FloatsAndCells {
            floats: cells.iter().map(|c| parse(c)).collect(),
            cells: cells.to_vec(),
        }
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.order(a, b).is_eq()
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        if self.close(a, b) {
            return self.exact(a).cmp(&self.exact(b));
        }
        self.floats[a].partial_cmp(&self.floats[b]).unwrap()
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        if self.close(a, start) {
            return self.exact(a).minus(self.exact(start)).to_f64();
        }
        self.floats[a].unwrap() - self.floats[start].unwrap()
    }
    fn total(&self) -> String {
        let cells = self.cells.iter().filter_map(|c| Exact::parse(c));
        cells.fold(Exact::ZERO, Exact::plus).text()
    }
    fn digits(&self, r: usize) -> String {
        self.cells[r].clone()
    }
    fn distinct(&self) -> usize {
        count(self.cells.iter().filter_map(|c| Exact::parse(c)))
    }
    fn floats(&self) -> Vec<Option<f64>> {
        self.floats.clone()
    }
    fn heap(&self) -> usize {
        // `render` keeps the cells whichever format it uses.
        heap(&self.floats)
    }
}

/// Floats counted from an exact number, the column's first value, if they'd
/// be rounded otherwise.
pub struct Offsets {
    start: Exact,
    floats: Vec<Option<f64>>,
}

impl Store for Offsets {
    const NAME: &'static str = "Floats from a start";
    fn read(cells: &[String]) -> Offsets {
        let values: Vec<Option<Exact>> = cells.iter().map(|c| Exact::parse(c)).collect();
        let fits = |v: &Exact| Exact::from_f64(v.to_f64()) == Some(*v);
        let start = if values.iter().flatten().all(fits) {
            Exact::ZERO
        } else {
            values.iter().flatten().copied().next().unwrap()
        };
        Offsets {
            start,
            floats: (values.iter())
                .map(|v| v.map(|v| v.minus(start).to_f64()))
                .collect(),
        }
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.floats[a] == self.floats[b]
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        self.floats[a].partial_cmp(&self.floats[b]).unwrap()
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        self.floats[a].unwrap() - self.floats[start].unwrap()
    }
    fn total(&self) -> String {
        let sum: f64 = self.floats.iter().flatten().sum();
        let n = self.floats.iter().flatten().count() as i64;
        let starts = self.start.scaled(n, 1).unwrap();
        Exact::from_f64(sum).map_or("none".into(), |s| s.plus(starts).text())
    }
    fn digits(&self, r: usize) -> String {
        let offset = self.floats[r].and_then(Exact::from_f64);
        offset.map_or("none".into(), |v| v.plus(self.start).text())
    }
    fn distinct(&self) -> usize {
        count(self.floats.iter().flatten().map(|v| v.to_bits()))
    }
    fn floats(&self) -> Vec<Option<f64>> {
        let start = self.start.to_f64();
        self.floats.iter().map(|v| v.map(|v| v + start)).collect()
    }
    fn heap(&self) -> usize {
        heap(&self.floats)
    }
}

/// A type for each column: the narrowest that holds every value exactly, or
/// floats if none does.
pub enum Typed {
    Int(Vec<Option<i64>>),
    /// Whole numbers, and how many of their digits are after the point.
    Decimal(Vec<Option<i128>>, u32),
    Float(Vec<Option<f64>>),
}

/// The fewest decimal places that hold every value of up to 38 digits.
fn decimals(cells: &[String]) -> Option<(Vec<Option<i128>>, u32)> {
    let places = |c: &String| {
        if c.contains(['e', 'E']) {
            return None;
        }
        Some(c.split_once('.').map_or(0, |(_, f)| f.len() as u32))
    };
    let scale = cells.iter().map(places).collect::<Option<Vec<u32>>>()?;
    let scale = scale.into_iter().max()?;
    let values = cells.iter().map(|c| {
        if c.is_empty() {
            return Some(None);
        }
        let digits: String = c.chars().filter(|&c| c != '.').collect();
        let up = 10i128.checked_pow(scale - places(c)?)?;
        let whole = digits.parse::<i128>().ok()?.checked_mul(up)?;
        (whole.unsigned_abs() < 10u128.pow(38)).then_some(Some(whole))
    });
    Some((values.collect::<Option<Vec<_>>>()?, scale))
}

impl Store for Typed {
    const NAME: &'static str = "A type per column";
    fn read(cells: &[String]) -> Typed {
        let int = |c: &String| match c.as_str() {
            "" => Some(None),
            c => c.parse().ok().map(Some),
        };
        if let Some(ints) = cells.iter().map(int).collect() {
            return Typed::Int(ints);
        }
        match decimals(cells) {
            Some((values, scale)) => Typed::Decimal(values, scale),
            None => Typed::Float(cells.iter().map(|c| parse(c)).collect()),
        }
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.order(a, b).is_eq()
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        match self {
            Typed::Int(v) => v[a].cmp(&v[b]),
            Typed::Decimal(v, _) => v[a].cmp(&v[b]),
            Typed::Float(v) => v[a].partial_cmp(&v[b]).unwrap(),
        }
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        match self {
            Typed::Int(v) => (i128::from(v[a].unwrap()) - i128::from(v[start].unwrap())) as f64,
            Typed::Decimal(v, scale) => {
                Exact::new(v[a].unwrap() - v[start].unwrap(), -(*scale as i32)).to_f64()
            }
            Typed::Float(v) => match (v[a], v[start]) {
                (Some(a), Some(b)) => a - b,
                _ => f64::NAN,
            },
        }
    }
    fn total(&self) -> String {
        match self {
            Typed::Int(v) => v
                .iter()
                .flatten()
                .map(|&v| i128::from(v))
                .sum::<i128>()
                .to_string(),
            Typed::Decimal(v, scale) => {
                let sum = v
                    .iter()
                    .flatten()
                    .try_fold(0i128, |sum, &v| sum.checked_add(v));
                sum.map_or("overflow".into(), |s| {
                    Exact::new(s, -(*scale as i32)).text()
                })
            }
            Typed::Float(v) => v.iter().flatten().sum::<f64>().to_string(),
        }
    }
    fn digits(&self, r: usize) -> String {
        match self {
            Typed::Int(v) => v[r].unwrap().to_string(),
            Typed::Decimal(v, scale) => Exact::new(v[r].unwrap(), -(*scale as i32)).text(),
            Typed::Float(v) => v[r].map_or("none".into(), |v| v.to_string()),
        }
    }
    fn distinct(&self) -> usize {
        match self {
            Typed::Int(v) => count(v.iter().flatten()),
            Typed::Decimal(v, _) => count(v.iter().flatten()),
            Typed::Float(v) => count(v.iter().flatten().map(|v| v.to_bits())),
        }
    }
    fn floats(&self) -> Vec<Option<f64>> {
        match self {
            Typed::Int(v) => v.iter().map(|v| v.map(|v| v as f64)).collect(),
            Typed::Decimal(v, scale) => {
                let places = -(*scale as i32);
                let float = |v: i128| Exact::new(v, places).to_f64();
                v.iter().map(|v| v.map(float)).collect()
            }
            Typed::Float(v) => v.clone(),
        }
    }
    fn heap(&self) -> usize {
        match self {
            Typed::Int(v) => heap(v),
            Typed::Decimal(v, _) => heap(v),
            Typed::Float(v) => heap(v),
        }
    }
}

/// An exact decimal for every value.
pub struct Exacts(pub Vec<Option<Exact>>);

impl Store for Exacts {
    const NAME: &'static str = "An exact number per value";
    fn read(cells: &[String]) -> Exacts {
        Exacts(cells.iter().map(|c| Exact::parse(c)).collect())
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.0[a] == self.0[b]
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        self.0[a].cmp(&self.0[b])
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        self.0[a].unwrap().minus(self.0[start].unwrap()).to_f64()
    }
    fn total(&self) -> String {
        let values = self.0.iter().flatten().copied();
        values.fold(Exact::ZERO, Exact::plus).text()
    }
    fn digits(&self, r: usize) -> String {
        self.0[r].unwrap().text()
    }
    fn distinct(&self) -> usize {
        count(self.0.iter().flatten())
    }
    fn floats(&self) -> Vec<Option<f64>> {
        self.0.iter().map(|v| v.map(Exact::to_f64)).collect()
    }
    fn heap(&self) -> usize {
        heap(&self.0)
    }
}

#[cfg(feature = "fastnum")]
pub use decimals::Decimals;

#[cfg(feature = "fastnum")]
mod decimals {
    use fastnum::D128;
    use fastnum::decimal::Context;

    use super::*;

    /// fastnum's 128-bit decimal, as a crate in place of `Exact`.
    pub struct Decimals(Vec<Option<D128>>);

    /// In the same notation as the other candidates.
    fn written(v: D128) -> String {
        Exact::parse(&v.to_string()).unwrap().text()
    }

    impl Store for Decimals {
        const NAME: &'static str = "fastnum's D128";
        fn read(cells: &[String]) -> Decimals {
            let exact = |c: &str| D128::from_str(c, Context::default().without_traps()).ok();
            // It refuses more digits than it holds, rather than rounding.
            let rounded = |c: &str| exact(&format!("{:e}", parse(c)?));
            let read = |c: &String| exact(c).or_else(|| rounded(c));
            Decimals(cells.iter().map(read).collect())
        }
        fn same(&self, a: usize, b: usize) -> bool {
            self.0[a] == self.0[b]
        }
        fn order(&self, a: usize, b: usize) -> Ordering {
            self.0[a].cmp(&self.0[b])
        }
        fn from(&self, a: usize, start: usize) -> f64 {
            (self.0[a].unwrap() - self.0[start].unwrap()).to_f64()
        }
        fn total(&self) -> String {
            let values = self.0.iter().flatten().copied();
            written(values.fold(D128::ZERO, |a, b| a + b))
        }
        fn digits(&self, r: usize) -> String {
            written(self.0[r].unwrap())
        }
        fn distinct(&self) -> usize {
            count(self.0.iter().flatten())
        }
        fn floats(&self) -> Vec<Option<f64>> {
            self.0.iter().map(|v| v.map(|v| v.to_f64())).collect()
        }
        fn heap(&self) -> usize {
            heap(&self.0)
        }
    }
}

#[cfg(feature = "arrow")]
pub use arrow::Arrow;

#[cfg(feature = "arrow")]
mod arrow {
    use arrow_array::{
        Array, Decimal128Array, Decimal256Array, Float64Array, Int64Array, UInt64Array,
    };
    use arrow_buffer::i256;

    use super::*;

    /// Arrow's arrays, with the narrowest type that holds every value.
    pub enum Arrow {
        Int(Int64Array),
        Unsigned(UInt64Array),
        Decimal(Decimal128Array),
        Wide(Decimal256Array),
        Float(Float64Array),
    }

    fn wide(cells: &[String]) -> Option<Decimal256Array> {
        if cells.iter().any(|c| c.contains(['e', 'E'])) {
            return None;
        }
        let places = |c: &String| c.split_once('.').map_or(0, |(_, f)| f.len());
        let scale = cells.iter().map(places).max()?;
        let values = cells.iter().map(|c| {
            if c.is_empty() {
                return Some(None);
            }
            let digits: String = c.chars().filter(|&c| c != '.').collect();
            i256::from_string(&format!("{digits}{}", "0".repeat(scale - places(c)))).map(Some)
        });
        let values = values.collect::<Option<Vec<_>>>()?;
        let scale = i8::try_from(scale).ok()?;
        let array = Decimal256Array::from(values)
            .with_precision_and_scale(76, scale)
            .ok()?;
        array.validate_decimal_precision(76).ok()?;
        Some(array)
    }

    fn all<T: std::str::FromStr>(cells: &[String]) -> Option<Vec<Option<T>>> {
        let read = |c: &String| match c.as_str() {
            "" => Some(None),
            c => c.parse().ok().map(Some),
        };
        cells.iter().map(read).collect()
    }

    /// The same question of whichever array it is.
    macro_rules! each {
        ($self:expr, $a:ident => $then:expr) => {
            match $self {
                Arrow::Int($a) => $then,
                Arrow::Unsigned($a) => $then,
                Arrow::Decimal($a) => $then,
                Arrow::Wide($a) => $then,
                Arrow::Float($a) => $then,
            }
        };
    }

    impl Store for Arrow {
        const NAME: &'static str = "Arrow arrays";
        fn read(cells: &[String]) -> Arrow {
            if let Some(v) = all::<i64>(cells) {
                return Arrow::Int(v.into());
            }
            if let Some(v) = all::<u64>(cells) {
                return Arrow::Unsigned(v.into());
            }
            if let Some((v, scale)) = decimals(cells)
                && let Ok(scale) = i8::try_from(scale)
                && let Ok(v) = Decimal128Array::from(v).with_precision_and_scale(38, scale)
            {
                return Arrow::Decimal(v);
            }
            if let Some(v) = wide(cells) {
                return Arrow::Wide(v);
            }
            Arrow::Float(cells.iter().map(|c| parse(c)).collect())
        }
        fn same(&self, a: usize, b: usize) -> bool {
            self.order(a, b).is_eq()
        }
        fn order(&self, a: usize, b: usize) -> Ordering {
            each!(self, v => {
                v.is_valid(a).cmp(&v.is_valid(b))
                    .then_with(|| v.value(a).partial_cmp(&v.value(b)).unwrap())
            })
        }
        fn from(&self, a: usize, start: usize) -> f64 {
            match self {
                Arrow::Int(v) => (i128::from(v.value(a)) - i128::from(v.value(start))) as f64,
                Arrow::Unsigned(v) => (i128::from(v.value(a)) - i128::from(v.value(start))) as f64,
                Arrow::Decimal(v) => {
                    Exact::new(v.value(a) - v.value(start), -i32::from(v.scale())).to_f64()
                }
                Arrow::Wide(v) => {
                    let whole = v.value(a).wrapping_sub(v.value(start)).to_string();
                    format!("{whole}e{}", -i32::from(v.scale()))
                        .parse()
                        .unwrap()
                }
                Arrow::Float(v) if v.is_null(a) || v.is_null(start) => f64::NAN,
                Arrow::Float(v) => v.value(a) - v.value(start),
            }
        }
        fn total(&self) -> String {
            match self {
                Arrow::Int(v) => v.iter().flatten().map(i128::from).sum::<i128>().to_string(),
                Arrow::Unsigned(v) => v.iter().flatten().map(i128::from).sum::<i128>().to_string(),
                Arrow::Decimal(v) => {
                    let sum = v
                        .iter()
                        .flatten()
                        .try_fold(0i128, |sum, v| sum.checked_add(v));
                    let places = -i32::from(v.scale());
                    sum.map_or("overflow".into(), |s| Exact::new(s, places).text())
                }
                Arrow::Wide(v) => {
                    let sum = v
                        .iter()
                        .flatten()
                        .try_fold(i256::ZERO, |sum, v| sum.checked_add(v));
                    sum.map_or("overflow".into(), |s| format!("{s}e-{}", v.scale()))
                }
                Arrow::Float(v) => v.iter().flatten().sum::<f64>().to_string(),
            }
        }
        fn digits(&self, r: usize) -> String {
            match self {
                Arrow::Int(v) => v.value(r).to_string(),
                Arrow::Unsigned(v) => v.value(r).to_string(),
                Arrow::Decimal(v) => Exact::new(v.value(r), -i32::from(v.scale())).text(),
                Arrow::Wide(v) => v.value_as_string(r),
                Arrow::Float(v) if v.is_null(r) => "none".into(),
                Arrow::Float(v) => v.value(r).to_string(),
            }
        }
        fn distinct(&self) -> usize {
            match self {
                Arrow::Int(v) => count(v.iter().flatten()),
                Arrow::Unsigned(v) => count(v.iter().flatten()),
                Arrow::Decimal(v) => count(v.iter().flatten()),
                Arrow::Wide(v) => count(v.iter().flatten()),
                Arrow::Float(v) => count(v.iter().flatten().map(f64::to_bits)),
            }
        }
        fn floats(&self) -> Vec<Option<f64>> {
            match self {
                Arrow::Int(v) => v.iter().map(|v| v.map(|v| v as f64)).collect(),
                Arrow::Unsigned(v) => v.iter().map(|v| v.map(|v| v as f64)).collect(),
                Arrow::Decimal(v) => {
                    let places = -i32::from(v.scale());
                    let float = |v: i128| Exact::new(v, places).to_f64();
                    v.iter().map(|v| v.map(float)).collect()
                }
                Arrow::Wide(v) => {
                    let float = |r: usize| v.value_as_string(r).parse().unwrap();
                    (0..v.len())
                        .map(|r| v.is_valid(r).then(|| float(r)))
                        .collect()
                }
                Arrow::Float(v) => v.iter().collect(),
            }
        }
        fn heap(&self) -> usize {
            each!(self, v => v.get_buffer_memory_size())
        }
    }
}
