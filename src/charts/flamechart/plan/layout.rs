//! Laying spans out in rows: each level below its parent, and overlapping
//! siblings in bands of their own; and the colors' keys.

use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap, HashMap};

use crate::plan::spans::{self, Key, Meaning, PALETTE, natural_cmp};

use super::nesting::Kept;
use super::{Band, Node};

pub(super) fn depths(kept: &Kept) -> Vec<usize> {
    let mut depth = vec![0; kept.parent.len()];
    for &v in &kept.order {
        depth[v] = kept.parent[v].map_or(0, |p| depth[p] + 1);
    }
    depth
}

/// Where each span goes when `levels` levels are drawn.
pub(super) struct Layout {
    /// The rows needed.
    pub(super) rows: usize,
    pub(super) row: Vec<usize>,
    /// Each span's children, in the order they're packed.
    pub(super) kids: Vec<Vec<usize>>,
    pub(super) roots: Vec<usize>,
    /// Bands of parents with more than one, and of roots, if more than one.
    pub(super) bands: Vec<(Option<usize>, Band)>,
}

pub(super) fn lay_out(kept: &Kept, times: &[(f64, f64)], depth: &[usize], levels: usize) -> Layout {
    let n = times.len();
    let shown = |v: usize| depth[v] < levels;
    let mut extent = times.to_vec();
    let mut height = vec![1; n];
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); n];
    // Each child's band, and each parent's bands' rows below its own.
    let mut band = vec![0; n];
    let mut offsets: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
    let sort = |list: &mut Vec<usize>, extent: &[(f64, f64)]| {
        list.sort_by(|&a, &b| extent[a].0.total_cmp(&extent[b].0).then(a.cmp(&b)));
    };
    for &v in kept.order.iter().rev() {
        if !shown(v) {
            continue;
        }
        let mut list: Vec<usize> = kept.kids[v].iter().copied().filter(|&k| shown(k)).collect();
        for &k in &list {
            extent[v] = (extent[v].0.min(extent[k].0), extent[v].1.max(extent[k].1));
        }
        sort(&mut list, &extent);
        let (bands, sizes) = pack(&list, &extent, &height);
        let mut below = 0;
        for size in sizes {
            offsets[v].push((below, size));
            below += size;
        }
        height[v] = 1 + below;
        for (&k, b) in list.iter().zip(bands) {
            band[k] = b;
        }
        kids[v] = list;
    }
    let mut roots: Vec<usize> = kept.roots.iter().copied().filter(|&v| shown(v)).collect();
    sort(&mut roots, &extent);
    let (root_bands, sizes) = pack(&roots, &extent, &height);
    let mut tops = Vec::new();
    let mut rows = 0;
    for size in sizes {
        tops.push((rows, size));
        rows += size;
    }

    let mut row = vec![usize::MAX; n];
    let mut bands = Vec::new();
    if tops.len() > 1 {
        bands.extend(tops.iter().map(|&(row, rows)| {
            (
                None,
                Band {
                    parent: None,
                    row,
                    rows,
                },
            )
        }));
    }
    for (&v, &b) in roots.iter().zip(&root_bands) {
        row[v] = tops[b].0;
    }
    for &v in &kept.order {
        if !shown(v) {
            continue;
        }
        for &k in &kids[v] {
            row[k] = row[v] + 1 + offsets[v][band[k]].0;
        }
        if offsets[v].len() > 1 {
            bands.extend(offsets[v].iter().map(|&(below, rows)| {
                let band = Band {
                    parent: None,
                    row: row[v] + 1 + below,
                    rows,
                };
                (Some(v), band)
            }));
        }
    }
    Layout {
        rows,
        row,
        kids,
        roots,
        bands,
    }
}

/// Puts spans, sorted by start, into bands where none overlap in time,
/// each in the first band free by its start. Returns each span's band and
/// each band's rows: the most any span in it needs.
fn pack(list: &[usize], extent: &[(f64, f64)], height: &[usize]) -> (Vec<usize>, Vec<usize>) {
    debug_assert!(
        list.is_sorted_by(|&a, &b| extent[a].0 <= extent[b].0),
        "spans are in order"
    );
    struct Time(f64);
    impl PartialEq for Time {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }
    impl Eq for Time {}
    impl PartialOrd for Time {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Time {
        fn cmp(&self, other: &Self) -> Ordering {
            self.0.total_cmp(&other.0)
        }
    }
    let mut busy: BinaryHeap<Reverse<(Time, usize)>> = BinaryHeap::new();
    let mut free: BTreeSet<usize> = BTreeSet::new();
    let mut sizes: Vec<usize> = Vec::new();
    let mut bands = Vec::with_capacity(list.len());
    for &v in list {
        let (start, end) = extent[v];
        while let Some(Reverse((Time(until), b))) = busy.peek()
            && *until <= start
        {
            free.insert(*b);
            busy.pop();
        }
        let b = free.pop_first().unwrap_or_else(|| {
            sizes.push(0);
            sizes.len() - 1
        });
        sizes[b] = sizes[b].max(height[v]);
        busy.push(Reverse((Time(end), b)));
        bands.push(b);
    }
    (bands, sizes)
}

/// The colors' keys, and each span's key: by state, ordered as timelines
/// order them, or by name, so every span with a name has its color. Names
/// take the palette's colors in turn by their total time, so the longest
/// seven differ.
pub(super) fn color_keys(
    order: &[usize],
    nodes: &[Node],
    times: &[(f64, f64)],
    values: &[String],
    by_state: bool,
) -> (Vec<Key>, Vec<Option<usize>>) {
    let mut key = vec![None; nodes.len()];
    if by_state {
        let mut totals: HashMap<usize, f64> = HashMap::new();
        for &v in order {
            if let Some(value) = nodes[v].value {
                *totals.entry(value).or_default() += times[v].1 - times[v].0;
            }
        }
        let (keys, index) = spans::order_keys(&totals, values);
        for &v in order {
            key[v] = nodes[v].value.map(|value| index[&value]);
        }
        return (keys, key);
    }
    let mut totals: HashMap<&str, f64> = HashMap::new();
    for &v in order {
        *totals.entry(&nodes[v].name).or_default() += times[v].1 - times[v].0;
    }
    let mut names: Vec<&str> = totals.keys().copied().collect();
    names.sort_by(|a, b| {
        totals[b]
            .total_cmp(&totals[a])
            .then_with(|| natural_cmp(a, b))
    });
    let index: HashMap<&str, usize> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();
    for &v in order {
        key[v] = Some(index[nodes[v].name.as_str()]);
    }
    let keys = names
        .iter()
        .enumerate()
        .map(|(i, &name)| Key {
            value: name.to_owned(),
            meaning: Meaning::Palette(i % PALETTE),
        })
        .collect();
    (keys, key)
}
