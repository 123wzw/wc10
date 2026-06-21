use serde_json::{Map, Value as JsonValue};

use crate::errors::MergeError;
use crate::loader::{get_value_type, get_nested_value, value_to_string};
use crate::logger::MergeLogger;
use crate::rules::{MergeRules, MergeStrategy};

pub struct Merger<'a> {
    rules: &'a MergeRules,
    logger: &'a mut MergeLogger,
}

impl<'a> Merger<'a> {
    pub fn new(rules: &'a MergeRules, logger: &'a mut MergeLogger) -> Self {
        Self { rules, logger }
    }

    pub fn merge(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
    ) -> Result<JsonValue, MergeError> {
        self.logger
            .info("", "Starting merge process...");
        self.logger.info(
            "",
            &format!(
                "Default strategy: {}",
                self.rules
                    .default_strategy
                    .unwrap_or(MergeStrategy::Override)
            ),
        );

        self.validate_must_merge_fields(base, override_val)?;
        self.validate_forbid_override_fields(base, override_val)?;

        let result = self.merge_value(base, override_val, "")?;

        self.logger
            .info("", "Merge process completed successfully.");
        Ok(result)
    }

    fn validate_must_merge_fields(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
    ) -> Result<(), MergeError> {
        for field in self.rules.must_merge_fields() {
            let in_base = get_nested_value(base, &field).is_some();
            let in_override = get_nested_value(override_val, &field).is_some();
            if !in_base && !in_override {
                self.logger.error_violation(
                    &field,
                    "must_merge field missing from both base and override",
                );
                return Err(MergeError::MustMergeMissing { field });
            }
        }
        Ok(())
    }

    fn validate_forbid_override_fields(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
    ) -> Result<(), MergeError> {
        for field in self.rules.forbid_override_fields() {
            if let (Some(base_v), Some(over_v)) = (
                get_nested_value(base, &field),
                get_nested_value(override_val, &field),
            ) {
                if base_v != over_v {
                    self.logger.error_violation(
                        &field,
                        "forbid_override field has different value in override",
                    );
                    return Err(MergeError::ForbidOverrideViolation { field });
                }
            }
        }
        Ok(())
    }

    fn merge_value(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
    ) -> Result<JsonValue, MergeError> {
        let strategy = if path.is_empty() {
            self.rules.default_strategy.unwrap_or(MergeStrategy::Override)
        } else {
            self.rules.get_strategy(path)
        };

        if base.is_null() && override_val.is_null() {
            self.logger.info(path, "Both base and override are null, keeping null");
            return Ok(JsonValue::Null);
        }

        if base.is_null() && !override_val.is_null() {
            return self.merge_from_null(base, override_val, path, strategy);
        }

        if !base.is_null() && override_val.is_null() {
            return self.merge_to_null(base, override_val, path, strategy);
        }

        match (base, override_val) {
            (JsonValue::Object(b_obj), JsonValue::Object(o_obj)) => {
                self.merge_objects(b_obj, o_obj, path, strategy)
            }
            (JsonValue::Array(b_arr), JsonValue::Array(o_arr)) => {
                self.merge_arrays(b_arr, o_arr, path, strategy)
            }
            _ => self.merge_type_mismatch(base, override_val, path, strategy),
        }
    }

    fn merge_from_null(
        &mut self,
        _base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        match strategy {
            MergeStrategy::ForbidOverride => {
                self.logger.warn_conflict(
                    path,
                    &format!(
                        "Base is null but override is '{}', forbid_override prevents adding new value",
                        get_value_type(override_val)
                    ),
                );
                self.logger.info(path, "Kept null due to forbid_override strategy");
                Ok(JsonValue::Null)
            }
            MergeStrategy::KeepBase => {
                self.logger.info(path, "Kept null (keep_base strategy, base is null)");
                Ok(JsonValue::Null)
            }
            MergeStrategy::Sum => {
                self.logger.warn_conflict(
                    path,
                    &format!(
                        "Cannot sum: base is null but override is '{}', using override value",
                        get_value_type(override_val)
                    ),
                );
                Ok(override_val.clone())
            }
            MergeStrategy::MustMerge | MergeStrategy::Override | MergeStrategy::Append => {
                self.logger.field_added(
                    path,
                    &value_to_string(override_val),
                    "override (base was null)",
                );
                Ok(override_val.clone())
            }
        }
    }

    fn merge_to_null(
        &mut self,
        base: &JsonValue,
        _override_val: &JsonValue,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        match strategy {
            MergeStrategy::ForbidOverride => {
                self.logger.warn_conflict(
                    path,
                    &format!(
                        "Override is null but base is '{}', keeping base due to forbid_override",
                        get_value_type(base)
                    ),
                );
                Ok(base.clone())
            }
            MergeStrategy::KeepBase => {
                self.logger.info(path, &format!("Kept base '{}' value (keep_base strategy)", get_value_type(base)));
                Ok(base.clone())
            }
            MergeStrategy::Sum => {
                self.logger.warn_conflict(
                    path,
                    &format!(
                        "Cannot sum: override is null but base is '{}', keeping base value",
                        get_value_type(base)
                    ),
                );
                Ok(base.clone())
            }
            MergeStrategy::MustMerge | MergeStrategy::Override | MergeStrategy::Append => {
                self.logger.field_overridden(
                    path,
                    strategy,
                    &value_to_string(base),
                    "null",
                );
                Ok(JsonValue::Null)
            }
        }
    }

    fn merge_type_mismatch(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        let base_type = get_value_type(base);
        let override_type = get_value_type(override_val);

        self.logger.warn_type_mismatch(path, base_type, override_type);

        match strategy {
            MergeStrategy::ForbidOverride => {
                self.logger.error_violation(
                    path,
                    &format!(
                        "Type mismatch (base={}, override={}) with forbid_override: cannot reconcile types",
                        base_type, override_type
                    ),
                );
                return Err(MergeError::TypeConflict {
                    field: path.to_string(),
                    base_type: base_type.to_string(),
                    override_type: override_type.to_string(),
                });
            }
            MergeStrategy::KeepBase => {
                self.logger.field_kept_base(path, strategy, &value_to_string(base));
                Ok(base.clone())
            }
            MergeStrategy::Sum => {
                self.logger.error_violation(
                    path,
                    &format!(
                        "Cannot sum incompatible types: base={}, override={}",
                        base_type, override_type
                    ),
                );
                Err(MergeError::TypeConflict {
                    field: path.to_string(),
                    base_type: base_type.to_string(),
                    override_type: override_type.to_string(),
                })
            }
            MergeStrategy::MustMerge | MergeStrategy::Override | MergeStrategy::Append => {
                if self.rules.strict_mode {
                    self.logger.error_violation(
                        path,
                        &format!(
                            "Type conflict in strict mode: base={}, override={}",
                            base_type, override_type
                        ),
                    );
                    return Err(MergeError::TypeConflict {
                        field: path.to_string(),
                        base_type: base_type.to_string(),
                        override_type: override_type.to_string(),
                    });
                }
                self.logger.warn_conflict(
                    path,
                    &format!(
                        "Type mismatch ({} vs {}), using override value in non-strict mode",
                        base_type, override_type
                    ),
                );
                self.logger.field_overridden(
                    path,
                    strategy,
                    &format!("{}:{}", base_type, value_to_string(base)),
                    &format!("{}:{}", override_type, value_to_string(override_val)),
                );
                Ok(override_val.clone())
            }
        }
    }

    fn merge_objects(
        &mut self,
        base_obj: &Map<String, JsonValue>,
        override_obj: &Map<String, JsonValue>,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        let mut result = Map::new();
        let mut all_keys = std::collections::BTreeSet::new();
        all_keys.extend(base_obj.keys().cloned());
        all_keys.extend(override_obj.keys().cloned());

        for key in all_keys {
            let child_path = if path.is_empty() {
                key.clone()
            } else {
                format!("{}.{}", path, key)
            };

            let child_strategy = self.rules.get_strategy(&child_path);

            match (base_obj.get(&key), override_obj.get(&key)) {
                (Some(b_val), Some(o_val)) => {
                    let merged =
                        self.merge_value_with_strategy(b_val, o_val, &child_path, child_strategy)?;
                    result.insert(key, merged);
                }
                (Some(b_val), None) => {
                    result.insert(key.clone(), b_val.clone());
                    self.logger.field_added(
                        &child_path,
                        &value_to_string(b_val),
                        "base (only)",
                    );
                }
                (None, Some(o_val)) => {
                    if matches!(child_strategy, MergeStrategy::ForbidOverride) {
                        self.logger.error_violation(
                            &child_path,
                            "forbid_override field only exists in override",
                        );
                        return Err(MergeError::ForbidOverrideViolation {
                            field: child_path.clone(),
                        });
                    }
                    result.insert(key.clone(), o_val.clone());
                    self.logger.field_added(
                        &child_path,
                        &value_to_string(o_val),
                        "override (only)",
                    );
                }
                (None, None) => {
                    unreachable!("Key '{}' not found in either base or override object", key);
                }
            }
        }

        Ok(JsonValue::Object(result))
    }

    fn merge_arrays(
        &mut self,
        base_arr: &[JsonValue],
        override_arr: &[JsonValue],
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        let effective_strategy = if path.is_empty() {
            strategy
        } else {
            self.rules.get_strategy(path)
        };

        match effective_strategy {
            MergeStrategy::Append => {
                let mut result = base_arr.to_vec();
                result.extend(override_arr.iter().cloned());
                self.logger.field_appended(
                    path,
                    base_arr.len(),
                    override_arr.len(),
                    result.len(),
                );
                Ok(JsonValue::Array(result))
            }
            MergeStrategy::Sum => Err(MergeError::InvalidRuleDefinition {
                message: format!("Sum strategy cannot be applied to arrays at '{}'", path),
            }),
            MergeStrategy::KeepBase | MergeStrategy::ForbidOverride => {
                self.logger.field_kept_base(
                    path,
                    effective_strategy,
                    &format!("[{} items]", base_arr.len()),
                );
                Ok(JsonValue::Array(base_arr.to_vec()))
            }
            MergeStrategy::MustMerge | MergeStrategy::Override => {
                if base_arr.len() == override_arr.len() {
                    let mut result = Vec::with_capacity(base_arr.len());
                    for (i, (b_item, o_item)) in
                        base_arr.iter().zip(override_arr.iter()).enumerate()
                    {
                        let child_path = format!("{}.{}", path, i);
                        let child_strategy = self.rules.get_strategy(&child_path);
                        let merged = self.merge_value_with_strategy(
                            b_item,
                            o_item,
                            &child_path,
                            child_strategy,
                        )?;
                        result.push(merged);
                    }
                    self.logger.field_overridden(
                        path,
                        effective_strategy,
                        &format!("[{} items]", base_arr.len()),
                        &format!("[{} items]", result.len()),
                    );
                    Ok(JsonValue::Array(result))
                } else {
                    self.logger.warn_conflict(
                        path,
                        &format!(
                            "Array lengths differ: base={}, override={}, using override",
                            base_arr.len(),
                            override_arr.len()
                        ),
                    );
                    self.logger.field_overridden(
                        path,
                        effective_strategy,
                        &format!("[{} items]", base_arr.len()),
                        &format!("[{} items]", override_arr.len()),
                    );
                    Ok(JsonValue::Array(override_arr.to_vec()))
                }
            }
        }
    }

    fn merge_value_with_strategy(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        if base.is_null() || override_val.is_null() {
            return self.merge_value(base, override_val, path);
        }

        if base.is_object() && override_val.is_object() {
            return self.merge_value(base, override_val, path);
        }

        if base.is_array() && override_val.is_array() {
            return self.merge_arrays(
                base.as_array().unwrap(),
                override_val.as_array().unwrap(),
                path,
                strategy,
            );
        }

        if (base.is_object() || base.is_array()) || (override_val.is_object() || override_val.is_array()) {
            return self.merge_type_mismatch(base, override_val, path, strategy);
        }

        self.merge_scalars(base, override_val, path, strategy)
    }

    fn merge_scalars(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
        strategy: MergeStrategy,
    ) -> Result<JsonValue, MergeError> {
        let base_type = get_value_type(base);
        let override_type = get_value_type(override_val);
        if base_type != override_type {
            if self.are_types_compatible(base, override_val) {
                self.logger.warn_type_mismatch(path, base_type, override_type);
            } else {
                return self.merge_type_mismatch(base, override_val, path, strategy);
            }
        }

        match strategy {
            MergeStrategy::Sum => self.do_sum(base, override_val, path),
            MergeStrategy::KeepBase => {
                self.logger
                    .field_kept_base(path, strategy, &value_to_string(base));
                Ok(base.clone())
            }
            MergeStrategy::ForbidOverride => {
                if base != override_val {
                    self.logger.error_violation(
                        path,
                        "forbid_override: override value differs from base",
                    );
                    return Err(MergeError::ForbidOverrideViolation {
                        field: path.to_string(),
                    });
                }
                self.logger
                    .field_kept_base(path, strategy, &value_to_string(base));
                Ok(base.clone())
            }
            MergeStrategy::MustMerge => {
                if self.rules.strict_mode && base_type != override_type {
                    self.logger.warn_type_mismatch(path, base_type, override_type);
                    return Err(MergeError::TypeConflict {
                        field: path.to_string(),
                        base_type: base_type.to_string(),
                        override_type: override_type.to_string(),
                    });
                }
                self.logger.field_overridden(
                    path,
                    strategy,
                    &value_to_string(base),
                    &value_to_string(override_val),
                );
                Ok(override_val.clone())
            }
            MergeStrategy::Override | MergeStrategy::Append => {
                if self.rules.strict_mode && base_type != override_type {
                    return Err(MergeError::TypeConflict {
                        field: path.to_string(),
                        base_type: base_type.to_string(),
                        override_type: override_type.to_string(),
                    });
                }
                self.logger.field_overridden(
                    path,
                    strategy,
                    &value_to_string(base),
                    &value_to_string(override_val),
                );
                Ok(override_val.clone())
            }
        }
    }

    fn do_sum(
        &mut self,
        base: &JsonValue,
        override_val: &JsonValue,
        path: &str,
    ) -> Result<JsonValue, MergeError> {
        let (base_num, is_float) = self.extract_number(base, path, true)?;
        let (override_num, over_is_float) = self.extract_number(override_val, path, false)?;
        let result_float = is_float || over_is_float;

        let result = if result_float {
            let sum = base_num + override_num;
            self.logger.field_summed(
                path,
                &base_num.to_string(),
                &override_num.to_string(),
                &sum.to_string(),
            );
            if sum.fract() == 0.0 && sum.abs() < (i64::MAX as f64) {
                JsonValue::from(sum as i64)
            } else {
                JsonValue::from(sum)
            }
        } else {
            let b_int = base_num as i64;
            let o_int = override_num as i64;
            let sum = b_int.saturating_add(o_int);
            self.logger.field_summed(
                path,
                &b_int.to_string(),
                &o_int.to_string(),
                &sum.to_string(),
            );
            JsonValue::from(sum)
        };

        Ok(result)
    }

    fn extract_number(
        &self,
        v: &JsonValue,
        path: &str,
        is_base: bool,
    ) -> Result<(f64, bool), MergeError> {
        match v {
            JsonValue::Number(n) => {
                if let Some(i) = n.as_i64() {
                    Ok((i as f64, false))
                } else if let Some(u) = n.as_u64() {
                    Ok((u as f64, false))
                } else if let Some(f) = n.as_f64() {
                    Ok((f, true))
                } else {
                    if is_base {
                        Err(MergeError::SumBaseNotNumber {
                            field: path.to_string(),
                        })
                    } else {
                        Err(MergeError::SumOverrideNotNumber {
                            field: path.to_string(),
                        })
                    }
                }
            }
            JsonValue::String(s) => {
                if let Ok(i) = s.parse::<i64>() {
                    Ok((i as f64, false))
                } else if let Ok(f) = s.parse::<f64>() {
                    Ok((f, true))
                } else if is_base {
                    Err(MergeError::SumBaseNotNumber {
                        field: path.to_string(),
                    })
                } else {
                    Err(MergeError::SumOverrideNotNumber {
                        field: path.to_string(),
                    })
                }
            }
            _ => {
                if is_base {
                    Err(MergeError::SumBaseNotNumber {
                        field: path.to_string(),
                    })
                } else {
                    Err(MergeError::SumOverrideNotNumber {
                        field: path.to_string(),
                    })
                }
            }
        }
    }

    fn are_types_compatible(&self, a: &JsonValue, b: &JsonValue) -> bool {
        match (a, b) {
            (JsonValue::Number(_), JsonValue::Number(_)) => true,
            (JsonValue::Number(_), JsonValue::String(s)) => s.parse::<f64>().is_ok(),
            (JsonValue::String(s), JsonValue::Number(_)) => s.parse::<f64>().is_ok(),
            (JsonValue::String(s1), JsonValue::String(s2)) => {
                s1.parse::<f64>().is_ok() && s2.parse::<f64>().is_ok()
            }
            (JsonValue::Null, _) => true,
            (_, JsonValue::Null) => true,
            _ => false,
        }
    }
}
