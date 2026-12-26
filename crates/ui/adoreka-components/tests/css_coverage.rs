//! Verifies zero orphaned `[data-slot="..."]` CSS selectors and 100% primitive slot coverage.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use adoreka_components::{CORE_CSS, DATA_CSS, ENTERPRISE_CSS, NAVIGATION_CSS, TOKENS_CSS};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("tests") {
                continue;
            }
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn extract_emitted_slots(src: &str) -> BTreeSet<String> {
    let mut slots = BTreeSet::new();
    let needle = "\"data-slot\"";
    let mut rest = src;
    while let Some(pos) = rest.find(needle) {
        let after = rest[pos + needle.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val = after_colon.trim_start();
            if let Some(after_quote) = val.strip_prefix('"')
                && let Some(end) = after_quote.find('"')
            {
                let slot = &after_quote[..end];
                if !slot.is_empty() && !slot.contains('{') {
                    slots.insert(slot.to_owned());
                }
            }
        }
        rest = &rest[pos + needle.len()..];
    }
    slots
}

fn extract_css_slots(css: &str) -> BTreeSet<String> {
    let mut slots = BTreeSet::new();
    let needle = "[data-slot=\"";
    let mut rest = css;
    while let Some(pos) = rest.find(needle) {
        let after = &rest[pos + needle.len()..];
        if let Some(end) = after.find("\"]") {
            slots.insert(after[..end].to_owned());
            rest = &after[end + 2..];
        } else {
            break;
        }
    }
    slots
}

#[test]
fn every_css_data_slot_matches_emitted_rust_and_covers_all_modules() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ui_root = manifest_dir.parent().expect("crates/ui dir");

    let mut files = Vec::new();
    collect_rs_files(&ui_root.join("adoreka-headless").join("src").join("primitives"), &mut files);
    collect_rs_files(&manifest_dir.join("src"), &mut files);

    let mut by_module: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut all_emitted = BTreeSet::new();

    for path in files {
        let rel =
            path.strip_prefix(ui_root).expect("relative path").to_string_lossy().replace('\\', "/");
        let src = fs::read_to_string(&path).expect("read rs");
        let slots = extract_emitted_slots(&src);
        if slots.is_empty() {
            continue;
        }
        let module = if let Some(after) = rel.split("/primitives/").nth(1) {
            format!("primitives/{}", after.split('/').next().unwrap_or(after))
        } else {
            rel
        };
        all_emitted.extend(slots.iter().cloned());
        by_module.entry(module).or_default().extend(slots);
    }

    let mut css_slots = BTreeSet::new();
    for sheet in [TOKENS_CSS, CORE_CSS, NAVIGATION_CSS, DATA_CSS, ENTERPRISE_CSS] {
        css_slots.extend(extract_css_slots(sheet));
    }

    let orphans: Vec<_> = css_slots.difference(&all_emitted).cloned().collect();
    assert!(orphans.is_empty(), "orphaned [data-slot] CSS selectors: {orphans:?}");

    let unstyled_slots: Vec<_> = all_emitted.difference(&css_slots).cloned().collect();
    assert!(
        unstyled_slots.is_empty(),
        "emitted data-slot(s) missing CSS coverage: {unstyled_slots:?}"
    );

    let unstyled_modules: Vec<_> = by_module
        .iter()
        .filter(|(_, slots)| slots.iter().any(|s| !css_slots.contains(s)))
        .map(|(m, _)| m.clone())
        .collect();
    assert!(unstyled_modules.is_empty(), "modules with unstyled data-slots: {unstyled_modules:?}");
}
