//! The committed mapping's text with a word changed, for the laws of
//! what the loader refuses.

use serde_json::Value;

/// The committed text of the mapping with one variable's source word
/// changed on one graphql route: `operation`'s variable `name` takes
/// `source`.
pub fn with_source(operation: &str, name: &str, source: &str) -> String {
    let mut text: Value =
        serde_json::from_str(include_str!("../../src/routes.json")).expect("the mapping is json");
    let route = text["routes"]
        .as_array_mut()
        .expect("the routes")
        .iter_mut()
        .find(|r| r["operation"] == operation)
        .expect("the route");
    let variable = route["variables"]
        .as_array_mut()
        .expect("the variables")
        .iter_mut()
        .find(|v| v["name"] == name)
        .expect("the variable");
    variable["source"] = Value::String(source.to_string());
    text.to_string()
}
