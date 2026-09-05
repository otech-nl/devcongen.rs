use yaml_serde::Value;

pub fn merge_yaml_values(left: Value, right: Value) -> Value {
    match (left, right) {
        (Value::Mapping(mut left_map), Value::Mapping(right_map)) => {
            for (key, value) in right_map {
                if left_map.contains_key(&key) {
                    let left = left_map.get(&key).cloned().unwrap_or(Value::Null);
                    let merged = merge_yaml_values(left, value);
                    left_map.insert(key, merged);
                } else {
                    left_map.insert(key, value);
                }
            }
            Value::Mapping(left_map)
        }
        (Value::Sequence(left_values), Value::Sequence(right_values)) => {
            let mut merged = left_values;
            for value in right_values {
                if merged.iter().all(|existing| *existing != value) {
                    merged.push(value);
                }
            }
            Value::Sequence(merged)
        }
        (_, value) => value,
    }
}
