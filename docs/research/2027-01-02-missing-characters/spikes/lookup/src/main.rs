//! Times ways to find a font on this computer for characters Inter lacks.
//!
//!   lookup <coretext|fontique|fontdb|fc-match|none> <text>...
//!
//! Each text is one lookup. Prints how long each took, in the order done, and
//! whether skrifa, which resvg draws with, can draw the font's glyphs.

use std::path::{Path, PathBuf};
use std::time::Instant;

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

fn main() {
    let mut args = std::env::args().skip(1);
    let how = args.next().expect("how to look fonts up");
    let texts: Vec<String> = args.collect();
    match how.as_str() {
        "none" => {}
        #[cfg(target_os = "macos")]
        "coretext" => coretext::run(&texts),
        "fontique" => with_fontique(&texts),
        "fontdb" => with_fontdb(&texts),
        "fc-match" => with_fc_match(&texts),
        "covers" => covers(&texts),
        "faces" => faces(&texts),
        #[cfg(target_os = "macos")]
        "cascade" => coretext::cascade(&texts),
        _ => panic!("unknown way: {how}"),
    }
}

fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

struct Pen(usize);

impl OutlinePen for Pen {
    fn move_to(&mut self, _: f32, _: f32) {
        self.0 += 1;
    }
    fn line_to(&mut self, _: f32, _: f32) {
        self.0 += 1;
    }
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
        self.0 += 1;
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
        self.0 += 1;
    }
    fn close(&mut self) {}
}

/// What skrifa makes of the first character of `text` in a font.
fn glyph(data: &[u8], index: u32, text: &str) -> String {
    let Ok(font) = FontRef::from_index(data, index) else {
        return "not a font skrifa reads".into();
    };
    let c = text.chars().next().unwrap();
    let Some(id) = font.charmap().map(c) else {
        return "no such character".into();
    };
    if font.color_glyphs().get(id).is_some() {
        return "COLR".into();
    }
    if font
        .bitmap_strikes()
        .glyph_for_size(Size::unscaled(), id)
        .is_some()
    {
        return "bitmap".into();
    }
    let mut pen = Pen(0);
    match font.outline_glyphs().get(id) {
        Some(outline) => {
            let settings = DrawSettings::unhinted(Size::new(24.0), LocationRef::default());
            match outline.draw(settings, &mut pen) {
                Ok(_) => format!("outline, {} points", pen.0),
                Err(e) => format!("outline error: {e}"),
            }
        }
        None => "no outline".into(),
    }
}

fn report(text: &str, path: &Path, index: Option<u32>, name: &str, took: f64) {
    let start = Instant::now();
    let file = std::fs::File::open(path).expect("the font opens");
    let data = unsafe { memmap2::Mmap::map(&file).expect("the font maps") };
    let index = index.unwrap_or_else(|| {
        // Which face of a collection has this PostScript name.
        let fonts = skrifa::raw::FileRef::new(&data).expect("a font file").fonts();
        let named = |font: FontRef| {
            font.localized_strings(skrifa::string::StringId::POSTSCRIPT_NAME)
                .any(|n| n.chars().eq(name.chars()))
        };
        (fonts.enumerate())
            .find(|(_, font)| font.clone().is_ok_and(named))
            .map_or(u32::MAX, |(i, _)| i as u32)
    });
    let what = glyph(&data, index, text);
    println!(
        "{text}\t{took:.2} ms\topen and draw {:.2} ms\t{what}\t{name}\t{}#{index}\t{:.1} MB",
        ms(start),
        path.display(),
        data.len() as f64 / 1e6
    );
}

fn with_fontique(texts: &[String]) {
    use fontique::{Collection, CollectionOptions, Script, SourceCache};
    let start = Instant::now();
    let mut all = Collection::new(CollectionOptions::default());
    println!("fontique's collection\t{:.2} ms", ms(start));
    let mut cache = SourceCache::default();
    for text in texts {
        let start = Instant::now();
        let script = match text.chars().next().unwrap() as u32 {
            0x0590..0x0600 => *b"Hebr",
            0x0600..0x0700 => *b"Arab",
            0x0900..0x0980 => *b"Deva",
            0x0e00..0x0e80 => *b"Thai",
            0x3040..0x3100 => *b"Jpan",
            0x4e00..0xa000 => *b"Hani",
            0xac00..0xd7b0 => *b"Kore",
            0x1f000..0x20000 => *b"Zsye",
            _ => *b"Zyyy",
        };
        let ids: Vec<_> = all.fallback_families(Script::from_bytes(script)).collect();
        let Some(family) = ids.first().and_then(|&id| all.family(id)) else {
            println!("{text}\t{:.2} ms\tnothing", ms(start));
            continue;
        };
        let font = family.default_font().unwrap().clone();
        let blob = font.load(Some(&mut cache)).unwrap();
        let what = glyph(blob.as_ref(), font.index(), text);
        println!("{text}\t{:.2} ms\t{what}\t{}", ms(start), family.name());
    }
}

fn with_fontdb(texts: &[String]) {
    let start = Instant::now();
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    println!("fontdb's scan\t{:.2} ms\t{} faces", ms(start), db.len());
    for text in texts {
        let start = Instant::now();
        let c = text.chars().next().unwrap();
        // As usvg's resolver does: the first face that has the character.
        let found = db.faces().find(|face| {
            db.with_face_data(face.id, |data, index| {
                FontRef::from_index(data, index).is_ok_and(|f| f.charmap().map(c).is_some())
            })
            .unwrap_or(false)
        });
        match found {
            Some(face) => println!("{text}\t{:.2} ms\t{}", ms(start), face.post_script_name),
            None => println!("{text}\t{:.2} ms\tnothing", ms(start)),
        }
    }
}

fn with_fc_match(texts: &[String]) {
    for text in texts {
        let start = Instant::now();
        let c = text.chars().next().unwrap() as u32;
        let out = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n%{index}\n%{postscriptname}", &format!("sans-serif:charset={c:x}")])
            .output()
            .expect("fc-match runs");
        let took = ms(start);
        let out = String::from_utf8(out.stdout).unwrap();
        let mut lines = out.lines();
        let Some(path) = lines.next().filter(|l| !l.is_empty()) else {
            println!("{text}\t{took:.2} ms\tnothing");
            continue;
        };
        let index = lines.next().unwrap().parse().unwrap();
        report(text, &PathBuf::from(path), Some(index), lines.next().unwrap_or(""), took);
    }
}

#[cfg(target_os = "macos")]
mod coretext {
    use super::*;
    use objc2_core_foundation::{CFRange, CFRetained, CFString, CFURL, CFURLPathStyle};
    use objc2_core_text::{CTFont, CTFontUIFontType, kCTFontURLAttribute};

    /// Every font CoreText would try, in order, for each language given.
    pub fn cascade(languages: &[String]) {
        use objc2_core_foundation::CFArray;
        use objc2_core_text::{CTFontDescriptor, kCTFontNameAttribute};
        let base = unsafe { CTFont::new_ui_font_for_language(CTFontUIFontType::System, 12.0, None).unwrap() };
        for language in languages {
            let start = Instant::now();
            let langs = CFArray::from_retained_objects(&[CFString::from_str(language)]);
            let list = unsafe { base.default_cascade_list_for_languages(Some(langs.as_opaque())) }.unwrap();
            let list: CFRetained<CFArray<CTFontDescriptor>> = unsafe { CFRetained::cast_unchecked(list) };
            println!("{language}\t{:.2} ms\t{} fonts", ms(start), list.len());
            for font in list.iter().take(60) {
                let name = unsafe { font.attribute(kCTFontNameAttribute) }.and_then(|n| n.downcast::<CFString>().ok());
                let url = unsafe { font.attribute(kCTFontURLAttribute) }.and_then(|u| u.downcast::<CFURL>().ok());
                let path = url.and_then(|u| u.file_system_path(CFURLPathStyle::CFURLPOSIXPathStyle));
                println!("  {}\t{}", name.map_or(String::new(), |n| n.to_string()), path.map_or(String::new(), |p| p.to_string()));
            }
        }
    }

    pub fn run(texts: &[String]) {
        let start = Instant::now();
        let base: CFRetained<CTFont> = unsafe {
            CTFont::new_ui_font_for_language(CTFontUIFontType::System, 12.0, None).unwrap()
        };
        println!("base font\t{:.2} ms", ms(start));
        for text in texts {
            let start = Instant::now();
            let string = CFString::from_str(text);
            let range = CFRange { location: 0, length: string.length() };
            let (name, path) = unsafe {
                let font = base.for_string(&string, range);
                let url = font.attribute(kCTFontURLAttribute);
                let path = url
                    .and_then(|url| url.downcast::<CFURL>().ok())
                    .and_then(|url| url.file_system_path(CFURLPathStyle::CFURLPOSIXPathStyle));
                (font.post_script_name().to_string(), path)
            };
            let took = ms(start);
            match path {
                Some(path) => report(text, Path::new(&path.to_string()), None, &name, took),
                None => println!("{text}\t{took:.2} ms\t{name} has no file"),
            }
        }
    }
}

/// The faces in each font file, with their tables.
fn faces(paths: &[String]) {
    for path in paths {
        let data = std::fs::read(path).expect("the font opens");
        for (i, font) in skrifa::raw::FileRef::new(&data).unwrap().fonts().enumerate() {
            let font = font.unwrap();
            let name = font
                .localized_strings(skrifa::string::StringId::POSTSCRIPT_NAME)
                .english_or_first()
                .map(|n| n.to_string());
            let tables: Vec<String> =
                (font.table_directory().table_records().iter()).map(|t| t.tag().to_string()).collect();
            let axes = font.axes().len();
            println!("{path}#{i}\t{name:?}\t{axes} axes\t{}", tables.join(" "));
        }
    }
}

/// Every family with an upright regular face that has all of each text's
/// characters, with how many characters the face has.
fn covers(texts: &[String]) {
    let start = Instant::now();
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    println!("{:.1} ms to read {} faces", ms(start), db.len());
    for text in texts {
        let start = Instant::now();
        let mut found: Vec<String> = Vec::new();
        for face in db.faces() {
            if face.style != fontdb::Style::Normal || face.weight != fontdb::Weight::NORMAL {
                continue;
            }
            db.with_face_data(face.id, |data, index| {
                let Ok(font) = FontRef::from_index(data, index) else { return };
                let map = font.charmap();
                if text.chars().all(|c| map.map(c).is_some_and(|g| g.to_u32() != 0)) {
                    let family = face.families.first().map_or("", |f| f.0.as_str());
                    found.push(format!("{family} ({}, {})", map.mappings().count(), glyph(data, index, text)));
                }
            });
        }
        found.dedup();
        println!("{text}\t{:.1} ms\t{}\t{}", ms(start), found.len(), found.join("; "));
    }
}
