//! Helpers of the unit tests: a check of a value against a JSON schema.

use serde_json::Value;

/// Whether a value fits the schema `root`, for the keywords that schemars
/// writes. An unknown keyword fails the test, so that a new kind of schema
/// cannot pass unchecked.
pub fn fits(root: &Value, value: &Value) -> bool {
    fits_in(root, root, value)
}

fn fits_in(root: &Value, schema: &Value, value: &Value) -> bool {
    match schema {
        Value::Bool(b) => *b,
        Value::Object(rules) => rules
            .iter()
            .all(|(key, rule)| keyword(root, rules, key, rule, value)),
        other => panic!("no schema: {other}"),
    }
}

fn keyword(
    root: &Value,
    rules: &serde_json::Map<String, Value>,
    key: &str,
    rule: &Value,
    value: &Value,
) -> bool {
    match key {
        "$ref" => {
            let name = rule.as_str().and_then(|r| r.strip_prefix("#/$defs/"));
            let def = &root["$defs"][name.expect("a reference into $defs")];
            assert!(!def.is_null(), "no definition {rule}");
            fits_in(root, def, value)
        }
        "type" => match rule {
            Value::Array(types) => types.iter().any(|t| has_type(t, value)),
            single => has_type(single, value),
        },
        "const" => value == rule,
        "enum" => all(rule).contains(value),
        "anyOf" => all(rule).iter().any(|s| fits_in(root, s, value)),
        "oneOf" => all(rule).iter().filter(|s| fits_in(root, s, value)).count() == 1,
        "required" => value.as_object().is_none_or(|o| {
            all(rule)
                .iter()
                .all(|k| o.contains_key(k.as_str().unwrap_or_default()))
        }),
        "properties" => value.as_object().is_none_or(|o| {
            o.iter()
                .all(|(k, v)| rule.get(k).is_none_or(|s| fits_in(root, s, v)))
        }),
        "additionalProperties" => value.as_object().is_none_or(|o| {
            let known = |k: &String| rules.get("properties").is_some_and(|p| p.get(k).is_some());
            o.iter().all(|(k, v)| known(k) || fits_in(root, rule, v))
        }),
        "items" => value
            .as_array()
            .is_none_or(|a| a.iter().all(|v| fits_in(root, rule, v))),
        "minItems" | "maxItems" => value.as_array().is_none_or(|a| {
            let len = u64::try_from(a.len()).unwrap_or(u64::MAX);
            let bound = rule.as_u64().expect("a length");
            if key == "minItems" {
                len >= bound
            } else {
                len <= bound
            }
        }),
        "minimum" => value
            .as_f64()
            .is_none_or(|n| n >= rule.as_f64().expect("a number")),
        "description" | "default" | "format" | "$defs" => true,
        other => panic!("the test knows no keyword {other}"),
    }
}

fn all(rule: &Value) -> &Vec<Value> {
    rule.as_array().expect("a list of schemas")
}

fn has_type(name: &Value, value: &Value) -> bool {
    match name.as_str() {
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("string") => value.is_string(),
        Some("number") => value.is_number(),
        Some("integer") => value.is_i64() || value.is_u64(),
        Some("boolean") => value.is_boolean(),
        Some("null") => value.is_null(),
        _ => panic!("no type {name}"),
    }
}
