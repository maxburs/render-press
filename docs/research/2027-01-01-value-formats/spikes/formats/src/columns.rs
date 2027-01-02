//! A type for each column that the code using it doesn't see: it asks for a
//! row's value, and gets an `Exact`.

use std::cmp::Ordering;

use crate::exact::Exact;
use crate::stores::{Store, count, heap};

/// Which rows have a value.
pub struct Present(Option<Vec<u64>>);

impl Present {
    fn new(rows: impl ExactSizeIterator<Item = bool>) -> Present {
        let mut bits = vec![0u64; rows.len().div_ceil(64)];
        let mut all = true;
        for (r, present) in rows.enumerate() {
            bits[r / 64] |= u64::from(present) << (r % 64);
            all &= present;
        }
        Present((!all).then_some(bits))
    }

    fn has(&self, r: usize) -> bool {
        self.0
            .as_ref()
            .is_none_or(|b| b[r / 64] >> (r % 64) & 1 == 1)
    }

    /// Rows without a value come first, as `None` does.
    fn order(&self, a: usize, b: usize, values: impl Fn() -> Ordering) -> Ordering {
        match (self.has(a), self.has(b)) {
            (true, true) => values(),
            (a, b) => a.cmp(&b),
        }
    }

    fn only<'a, T>(&'a self, values: &'a [T]) -> impl Iterator<Item = &'a T> {
        let rows = values.iter().enumerate();
        rows.filter(|(r, _)| self.has(*r)).map(|(_, v)| v)
    }
}

/// Whole numbers times one power of ten cover integers, decimals with a
/// scale, and times in any unit, as Arrow and databases hold them.
pub enum Values {
    Small(Vec<i64>, i32, Present),
    Wide(Vec<i128>, i32, Present),
    Floats(Vec<f64>, Present),
    /// Values too varied for one power of ten.
    Mixed(Vec<Option<Exact>>),
}

impl Values {
    pub fn get(&self, r: usize) -> Option<Exact> {
        match self {
            Values::Small(v, e, p) => p.has(r).then(|| Exact::new(v[r].into(), *e)),
            Values::Wide(v, e, p) => p.has(r).then(|| Exact::new(v[r], *e)),
            Values::Floats(v, p) => p.has(r).then(|| Exact::from_f64(v[r]))?,
            Values::Mixed(v) => v[r],
        }
    }

    fn len(&self) -> usize {
        match self {
            Values::Small(v, ..) => v.len(),
            Values::Wide(v, ..) => v.len(),
            Values::Floats(v, _) => v.len(),
            Values::Mixed(v) => v.len(),
        }
    }

    /// Adding 0 makes −0 the same bits as 0, as it's the same value.
    fn floats(given: &[f64]) -> Values {
        let finite = given.iter().all(|v| v.is_finite());
        let present = match finite {
            true => Present(None),
            false => Present::new(given.iter().map(|v| v.is_finite())),
        };
        Values::Floats(given.iter().map(|v| v + 0.0).collect(), present)
    }

    /// The narrowest that holds every value.
    pub fn of(values: Vec<Option<Exact>>) -> Values {
        let Some(e) = values.iter().flatten().map(|v| v.parts().1).min() else {
            return Values::Mixed(values);
        };
        let present = || Present::new(values.iter().map(Option::is_some));
        let at = |v: &Option<Exact>| v.map_or(Some(0), |v| v.at(e));
        let small = |v| at(v).and_then(|m| i64::try_from(m).ok());
        if let Some(v) = values.iter().map(small).collect() {
            return Values::Small(v, e, present());
        }
        match values.iter().map(at).collect() {
            Some(v) => Values::Wide(v, e, present()),
            None => Values::Mixed(values),
        }
    }
}

/// `FAST` uses the column's type to sort, count, add and draw. Without it,
/// everything goes through `get`.
pub struct Column<const FAST: bool>(pub Values);

impl<const FAST: bool> Store for Column<FAST> {
    const NAME: &'static str = if FAST {
        "A hidden type per column"
    } else {
        "The same, one value at a time"
    };
    fn read(cells: &[String]) -> Self {
        Column(Values::of(cells.iter().map(|c| Exact::parse(c)).collect()))
    }
    fn same(&self, a: usize, b: usize) -> bool {
        self.order(a, b).is_eq()
    }
    fn order(&self, a: usize, b: usize) -> Ordering {
        match &self.0 {
            Values::Small(v, _, p) if FAST => p.order(a, b, || v[a].cmp(&v[b])),
            Values::Wide(v, _, p) if FAST => p.order(a, b, || v[a].cmp(&v[b])),
            Values::Floats(v, p) if FAST => p.order(a, b, || v[a].total_cmp(&v[b])),
            values => values.get(a).cmp(&values.get(b)),
        }
    }
    fn from(&self, a: usize, start: usize) -> f64 {
        let value = |r| self.0.get(r).unwrap();
        value(a).minus(value(start)).to_f64()
    }
    fn total(&self) -> String {
        if let (true, Values::Small(v, e, _)) = (FAST, &self.0) {
            let sum = v.iter().map(|&v| i128::from(v)).sum();
            return Exact::new(sum, *e).text();
        }
        let values = (0..self.0.len()).filter_map(|r| self.0.get(r));
        values.fold(Exact::ZERO, Exact::plus).text()
    }
    fn digits(&self, r: usize) -> String {
        self.0.get(r).unwrap().text()
    }
    fn distinct(&self) -> usize {
        match &self.0 {
            Values::Small(v, _, p) if FAST => count(p.only(v)),
            Values::Wide(v, _, p) if FAST => count(p.only(v)),
            Values::Floats(v, p) if FAST => count(p.only(v).map(|v| v.to_bits())),
            values => count((0..values.len()).filter_map(|r| values.get(r))),
        }
    }
    fn floats(&self) -> Vec<Option<f64>> {
        match &self.0 {
            Values::Floats(v, p) => (v.iter().enumerate())
                .map(|(r, v)| p.has(r).then_some(*v))
                .collect(),
            values => (0..values.len())
                .map(|r| values.get(r).map(Exact::to_f64))
                .collect(),
        }
    }
    fn heap(&self) -> usize {
        let bits = |p: &Present| p.0.as_ref().map_or(0, heap);
        match &self.0 {
            Values::Small(v, _, p) => heap(v) + bits(p),
            Values::Wide(v, _, p) => heap(v) + bits(p),
            Values::Floats(v, p) => heap(v) + bits(p),
            Values::Mixed(v) => heap(v),
        }
    }
}

/// A column that came with a type, as from Parquet or a database.
pub enum Given {
    Times(Vec<i64>),
    Floats(Vec<f64>),
    Decimals(Vec<i128>, i32),
}

impl Given {
    pub fn exacts(&self) -> Vec<Option<Exact>> {
        match self {
            Given::Times(v) => v.iter().map(|&v| Some(Exact::new(v.into(), -3))).collect(),
            Given::Floats(v) => v.iter().map(|&v| Exact::from_f64(v)).collect(),
            Given::Decimals(v, e) => v.iter().map(|&v| Some(Exact::new(v, *e))).collect(),
        }
    }

    /// Copies, as if from a buffer that the column can't keep.
    pub fn values(&self) -> Values {
        match self {
            Given::Times(v) => Values::Small(v.clone(), -3, Present(None)),
            Given::Floats(v) => Values::floats(v),
            Given::Decimals(v, e) => Values::Wide(v.clone(), *e, Present(None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(20_000))]

        // Hiding the type mustn't change a value, an order or a total.
        #[test]
        fn a_column_answers_as_exact_values_do(
            rows in prop::collection::vec(prop::option::of((any::<i64>(), -12i32..12)), 1..8),
        ) {
            let exact: Vec<_> = rows.iter().map(|r| r.map(|(m, e)| Exact::new(m.into(), e))).collect();
            let (fast, slow) = (Column::<true>(Values::of(exact.clone())), Column::<false>(Values::of(exact.clone())));
            for (a, v) in exact.iter().enumerate() {
                prop_assert_eq!(fast.0.get(a), *v);
                for (b, w) in exact.iter().enumerate() {
                    prop_assert_eq!(fast.order(a, b), v.cmp(w));
                    prop_assert_eq!(slow.order(a, b), v.cmp(w));
                }
            }
            prop_assert_eq!(fast.distinct(), slow.distinct());
        }

        #[test]
        fn a_column_of_floats_answers_as_exact_values_do(
            rows in prop::collection::vec(prop_oneof![any::<f64>(), Just(0.0), Just(-0.0), Just(f64::NAN), Just(f64::INFINITY)], 1..8),
        ) {
            let given = Given::Floats(rows);
            let exact = given.exacts();
            let (fast, slow) = (Column::<true>(given.values()), Column::<false>(Values::Mixed(exact.clone())));
            for (a, v) in exact.iter().enumerate() {
                prop_assert_eq!(fast.0.get(a), *v);
                for (b, w) in exact.iter().enumerate() {
                    prop_assert_eq!(fast.order(a, b), v.cmp(w));
                }
            }
            prop_assert_eq!(fast.distinct(), slow.distinct());
            prop_assert_eq!(fast.total(), slow.total());
            prop_assert_eq!(fast.floats(), slow.floats());
        }
    }
}
