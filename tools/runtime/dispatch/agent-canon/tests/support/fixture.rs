// @dependency-start
// contract test
// responsibility Restores shared top-level fields in captured test cases.
// upstream implementation ../../src/python_json.rs preserves nonfinite numbers and lone surrogates.
// @dependency-end

use agent_canon::python_json::{canonical_json_ascii_bytes, parse_json, JsonValue};

#[allow(dead_code)]
pub fn cases(source: &str) -> Vec<JsonValue> {
    cases_with_defaults_key(source, "defaults")
}

pub fn cases_with_defaults_key(source: &str, defaults_key: &str) -> Vec<JsonValue> {
    let JsonValue::Object(mut root) = parse_json(source).expect("valid fixture") else {
        panic!("expected a fixture object");
    };
    let mut take = |key: &str| {
        let index = root.0.iter().position(|(k, _)| k.equals_text(key)).unwrap();
        root.0.swap_remove(index).1
    };
    let JsonValue::Object(defaults) = take(defaults_key) else {
        panic!("expected defaults")
    };
    let JsonValue::Array(mut cases) = take("cases") else {
        panic!("expected cases")
    };
    for (key, base) in &defaults.0 {
        let bytes = canonical_json_ascii_bytes(base).unwrap();
        for case in &mut cases.0 {
            let JsonValue::Object(fields) = case else {
                panic!("expected case object")
            };
            let Some((_, JsonValue::Object(fields))) = fields.0.iter_mut().find(|(k, _)| k == key)
            else {
                continue;
            };
            let JsonValue::Object(mut shared) =
                parse_json(std::str::from_utf8(&bytes).unwrap()).unwrap()
            else {
                panic!("expected shared fields")
            };
            shared
                .0
                .retain(|(k, _)| !fields.0.iter().any(|(existing, _)| existing == k));
            fields.0.append(&mut shared.0);
        }
    }
    std::mem::take(&mut cases.0)
}
