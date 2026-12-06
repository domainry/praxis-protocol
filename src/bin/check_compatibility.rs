use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const IGNORED_KEYS: &[&str] = &["title", "description", "examples", "$comment"];

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let baseline = root.join("compatibility/v2");
    let current = root.join("schemas/v2");
    let mut violations = Vec::new();

    let baseline_files = schema_files(&baseline);
    if baseline_files.is_empty() {
        eprintln!("compatibility baseline is empty: {}", baseline.display());
        std::process::exit(1);
    }

    for baseline_file in baseline_files {
        let name = baseline_file.file_name().unwrap();
        let current_file = current.join(name);
        if !current_file.exists() {
            violations.push(format!("removed schema {}", name.to_string_lossy()));
            continue;
        }

        let old = read_json(&baseline_file);
        let new = read_json(&current_file);
        compare(
            &old,
            &new,
            &format!("{}#", name.to_string_lossy()),
            &mut violations,
        );
    }

    if violations.is_empty() {
        println!("v2 protocol is compatible with the committed baseline");
        return;
    }

    eprintln!("v2 protocol contains breaking changes:");
    for violation in violations {
        eprintln!("- {violation}");
    }
    std::process::exit(1);
}

fn schema_files(directory: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(
        &fs::read(path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display())),
    )
    .unwrap_or_else(|error| panic!("invalid JSON {}: {error}", path.display()))
}

fn compare(old: &Value, new: &Value, path: &str, violations: &mut Vec<String>) {
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => compare_objects(old, new, path, violations),
        (Value::Array(old), Value::Array(new)) => {
            if old.len() != new.len() {
                violations.push(format!("{path} changed array length"));
                return;
            }
            for (index, (old, new)) in old.iter().zip(new).enumerate() {
                compare(old, new, &format!("{path}/{index}"), violations);
            }
        }
        _ if old != new => violations.push(format!("{path} changed from {old} to {new}")),
        _ => {}
    }
}

fn compare_objects(
    old: &Map<String, Value>,
    new: &Map<String, Value>,
    path: &str,
    violations: &mut Vec<String>,
) {
    for (key, old_value) in old {
        if IGNORED_KEYS.contains(&key.as_str()) {
            continue;
        }
        let Some(new_value) = new.get(key) else {
            violations.push(format!("{path}/{key} was removed"));
            continue;
        };

        match key.as_str() {
            "properties" | "$defs" => {
                compare_named_entries(old_value, new_value, path, key, violations)
            }
            "required" | "enum" => compare_sets(old_value, new_value, path, key, violations),
            _ => compare(old_value, new_value, &format!("{path}/{key}"), violations),
        }
    }

    for (key, value) in new {
        if old.contains_key(key) || IGNORED_KEYS.contains(&key.as_str()) {
            continue;
        }
        if matches!(key.as_str(), "properties" | "$defs") && value.as_object().is_some() {
            continue;
        }
        if is_validation_keyword(key) {
            violations.push(format!("{path}/{key} added a validation constraint"));
        }
    }
}

fn compare_named_entries(
    old: &Value,
    new: &Value,
    path: &str,
    key: &str,
    violations: &mut Vec<String>,
) {
    let (Some(old), Some(new)) = (old.as_object(), new.as_object()) else {
        compare(old, new, &format!("{path}/{key}"), violations);
        return;
    };
    for (name, old_value) in old {
        let Some(new_value) = new.get(name) else {
            violations.push(format!("{path}/{key}/{name} was removed"));
            continue;
        };
        compare(
            old_value,
            new_value,
            &format!("{path}/{key}/{name}"),
            violations,
        );
    }
}

fn compare_sets(old: &Value, new: &Value, path: &str, key: &str, violations: &mut Vec<String>) {
    let to_set = |value: &Value| -> Option<BTreeSet<String>> {
        value
            .as_array()
            .map(|items| items.iter().map(Value::to_string).collect::<BTreeSet<_>>())
    };
    if to_set(old) != to_set(new) {
        violations.push(format!("{path}/{key} changed"));
    }
}

fn is_validation_keyword(key: &str) -> bool {
    matches!(
        key,
        "type"
            | "const"
            | "enum"
            | "required"
            | "oneOf"
            | "anyOf"
            | "allOf"
            | "not"
            | "pattern"
            | "format"
            | "minimum"
            | "maximum"
            | "minLength"
            | "maxLength"
            | "minItems"
            | "maxItems"
            | "additionalProperties"
    )
}
