use serde_json::Value as JsonValue;
use yaml_serde::Value;

pub fn json_to_yaml(value: JsonValue) -> Value {
    match value {
        JsonValue::Null => Value::Null,
        JsonValue::Bool(value) => Value::Bool(value),
        JsonValue::Number(value) =>
        {
            #[allow(clippy::option_if_let_else)]
            if let Some(number) = value.as_i64() {
                Value::Number(number.into())
            } else if let Some(number) = value.as_u64() {
                Value::Number(number.into())
            } else if let Some(number) = value.as_f64() {
                Value::Number(yaml_serde::Number::from(number))
            } else {
                Value::Null
            }
        }
        JsonValue::String(value) => Value::String(value),
        JsonValue::Array(values) => Value::Sequence(values.into_iter().map(json_to_yaml).collect()),
        JsonValue::Object(mapping) => {
            let mut object = yaml_serde::Mapping::new();
            for (key, value) in mapping {
                let key = Value::String(key);
                object.insert(key, json_to_yaml(value));
            }
            Value::Mapping(object)
        }
    }
}
