//! How much memory and time reading a table takes, with today's cells and
//! with a smaller type of our own: `cells today|ours FILE`.
//!
//! `ours` keeps a JSON number's text, so it loses no digits, and reads each
//! field straight into its column, without making a map of each record.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::fmt;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::{Value, value::RawValue};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = LIVE.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[derive(Clone, Debug, PartialEq)]
enum Cell {
    Null,
    Bool(bool),
    Number(Box<str>),
    Text(Box<str>),
    Nested(Box<Value>),
}

#[derive(Default)]
struct Table {
    columns: Vec<(String, Vec<Cell>)>,
    places: HashMap<String, usize>,
    rows: usize,
}

impl Table {
    fn put(&mut self, name: &str, cell: Cell) {
        let i = match self.places.get(name) {
            Some(&i) => i,
            None => {
                self.places.insert(name.into(), self.columns.len());
                self.columns.push((name.into(), Vec::new()));
                self.columns.len() - 1
            }
        };
        let cells = &mut self.columns[i].1;
        cells.resize(self.rows, Cell::Null);
        cells.push(cell);
    }
}

fn cell(raw: &str) -> Result<Cell, serde_json::Error> {
    Ok(match raw.as_bytes()[0] {
        b'n' => Cell::Null,
        b't' => Cell::Bool(true),
        b'f' => Cell::Bool(false),
        b'"' if !raw.contains('\\') => Cell::Text(raw[1..raw.len() - 1].into()),
        b'"' => Cell::Text(serde_json::from_str::<String>(raw)?.into()),
        b'{' | b'[' => Cell::Nested(Box::new(serde_json::from_str(raw)?)),
        _ => Cell::Number(raw.into()),
    })
}

struct Record<'a>(&'a mut Table);

impl<'de> DeserializeSeed<'de> for Record<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<(), D::Error> {
        from.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Record<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a record")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(name) = map.next_key::<std::borrow::Cow<str>>()? {
            let raw: &RawValue = map.next_value()?;
            self.0.put(&name, cell(raw.get()).map_err(A::Error::custom)?);
        }
        self.0.rows += 1;
        Ok(())
    }
}

struct Records(Table);

impl<'de> Visitor<'de> for Records {
    type Value = Table;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a list of records")
    }
    fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<Table, A::Error> {
        while seq.next_element_seed(Record(&mut self.0))?.is_some() {}
        Ok(self.0)
    }
}

fn read(text: &str) -> Table {
    let mut table = if text.starts_with('[') {
        serde_json::Deserializer::from_str(text)
            .deserialize_seq(Records(Table::default()))
            .unwrap()
    } else {
        let mut reader = csv::Reader::from_reader(text.as_bytes());
        let names = reader.headers().unwrap().clone();
        let mut table = Table::default();
        let mut record = csv::StringRecord::new();
        while reader.read_record(&mut record).unwrap() {
            for (name, field) in names.iter().zip(&record) {
                table.put(name, Cell::Text(field.into()));
            }
            table.rows += 1;
        }
        table
    };
    for (_, cells) in &mut table.columns {
        cells.resize(table.rows, Cell::Null);
        cells.shrink_to_fit();
    }
    table
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&args[2]).unwrap();
    let input = LIVE.load(Relaxed);
    let start = Instant::now();
    let (size, rows) = if args[1] == "today" {
        let table = black_box(render_press::kit::table::read(&bytes).ok().unwrap());
        report(input, start);
        (size_of::<Value>(), table.rows)
    } else {
        let table = black_box(read(std::str::from_utf8(&bytes).unwrap()));
        report(input, start);
        (size_of::<Cell>(), table.rows)
    };
    println!("{size} bytes a cell, {rows} rows");
}

fn report(input: usize, start: Instant) {
    let ms = start.elapsed().as_millis();
    let mb = |bytes: usize| (bytes - input) / 1_000_000;
    println!(
        "{ms} ms; cells {} MB, peak {} MB, without the input",
        mb(LIVE.load(Relaxed)),
        mb(PEAK.load(Relaxed))
    );
}
