// Build-time only. Keep lookup allocation-free and let format! type-check the arguments.
use serde::de::{Deserializer, MapAccess, Visitor};
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

type Messages = BTreeMap<String, String>;

struct UniqueKeys;

impl<'de> Visitor<'de> for UniqueKeys {
    type Value = Messages;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a JSON object of translated strings")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Messages, A::Error> {
        let mut messages = Messages::new();
        while let Some((key, value)) = map.next_entry::<String, String>()? {
            if messages.insert(key.clone(), value).is_some() {
                return Err(serde::de::Error::custom(format!("duplicate key: {key}")));
            }
        }
        Ok(messages)
    }
}

fn read(path: &Path) -> serde_json::Result<Messages> {
    let input = fs::read(path).unwrap();
    let mut json = serde_json::Deserializer::from_slice(&input);
    let result = json.deserialize_map(UniqueKeys)?;
    json.end()?;
    Ok(result)
}

fn placeholders(value: &str) -> Vec<&str> {
    let mut args: Vec<_> = value
        .split('{')
        .skip(1)
        .map(|part| part.split_once('}').expect("unclosed placeholder").0)
        .collect();
    args.sort_unstable();
    args
}

pub fn generate() {
    let root = Path::new("../../locales");
    println!("cargo:rerun-if-changed={}", root.display());
    println!("cargo:rerun-if-changed=translations.rs");
    let mut catalogs = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "json") {
            continue;
        }
        let code = path.file_stem().unwrap().to_str().unwrap().to_lowercase();
        assert!(
            code.len() <= 32
                && code
                    .split('-')
                    .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric())),
            "Invalid locale: {code}"
        );
        let messages = read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            messages
                .get("locale.name")
                .is_some_and(|s| !s.trim().is_empty()),
            "{code}: missing locale.name"
        );
        assert!(
            catalogs.insert(code.clone(), messages).is_none(),
            "duplicate locale: {code}"
        );
    }
    let reference = &catalogs["en"];
    let mut codes: Vec<_> = catalogs.keys().collect();
    // Preserve the existing sidebar order.
    codes.sort_by_key(|code| match code.as_str() {
        "ru" => 0,
        "en" => 1,
        _ => 2,
    });
    let names: Vec<_> = codes
        .iter()
        .map(|code| &catalogs[*code]["locale.name"])
        .collect();
    let mut missing = Vec::new();
    for (code, messages) in &catalogs {
        for (key, value) in messages {
            let original = reference
                .get(key)
                .unwrap_or_else(|| panic!("{code}: unknown key {key}"));
            assert!(!value.trim().is_empty(), "{code}: blank translation {key}");
            assert_eq!(
                placeholders(value),
                placeholders(original),
                "{code}: invalid placeholders for {key}"
            );
        }
    }

    let mut out = format!(
        "pub const CODES: &[&str] = &{codes:?};\npub const NAMES: &[&str] = &{names:?};\nmacro_rules! tr {{\n"
    );
    for (key, original) in reference {
        let texts: Vec<_> = codes
            .iter()
            .map(|code| {
                catalogs[*code].get(key).unwrap_or_else(|| {
                    missing.push(format!("{code}:{key}"));
                    original
                })
            })
            .collect();
        if original.contains('{') {
            writeln!(
                out,
                "({key:?}, $($arg:expr),+ $(,)?) => {{ match $crate::language::current() {{"
            )
            .unwrap();
            for (index, text) in texts.iter().enumerate() {
                writeln!(out, "{index} => format!({text:?}, $($arg),+),").unwrap();
            }
            out.push_str("_ => unreachable!(), } };\n");
        } else {
            writeln!(
                out,
                "({key:?}) => {{ {texts:?}[$crate::language::current()] }};"
            )
            .unwrap();
        }
    }
    writeln!(
        out,
        "}}\n#[cfg(test)] const MISSING: &[&str] = &{missing:?};"
    )
    .unwrap();
    let glyphs: std::collections::BTreeSet<_> = catalogs
        .values()
        .flat_map(|strings| strings.values())
        .flat_map(|s| s.chars())
        .collect();
    let glyphs: String = glyphs.into_iter().collect();
    writeln!(out, "#[cfg(test)] pub const GLYPHS: &str = {glyphs:?};").unwrap();
    let dir = std::env::var_os("OUT_DIR").unwrap();
    fs::write(Path::new(&dir).join("translations.rs"), out).unwrap();
}
