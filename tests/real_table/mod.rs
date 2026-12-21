//! The real-table judge of tehas-app/tehas-plugin-github#305: one read
//! of the generated table and the law every reader send of the unit's
//! operations stands under, judged outside the fake site against the
//! table itself. A send carries an operation and the words the
//! component gave with it. The law holds, for the entry that serves
//! the send: the operation stands in the entry's operations; every
//! word the component gave is a word of the route the adapter may
//! give, of the type the table names for it; and no word of the
//! argument or of the instance is ever given by the component, the
//! host filling those alone. A cursor of a walk's first page is the
//! one adapter word a send may leave unwritten: the next page answers
//! it, not the first.

use std::collections::BTreeSet;

use github_adapter::routes;
use serde_json::Value;

/// The generated table, as committed.
pub fn table() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("the committed table is JSON")
}

/// The route of `operation` in `table`, whole.
pub fn route_of(table: &Value, operation: &str) -> Value {
    table["routes"]
        .as_array()
        .expect("the routes")
        .iter()
        .find(|r| r["operation"] == operation)
        .cloned()
        .unwrap_or_else(|| panic!("the table holds no route {operation}"))
}

/// The operations the served entry `method` sends, from the table.
pub fn entry_operations_of(table: &Value, method: &str) -> BTreeSet<String> {
    table["methods"][method]["operations"]
        .as_array()
        .unwrap_or_else(|| panic!("the table names no entry {method}"))
        .iter()
        .map(|v| v.as_str().expect("an operation word").to_string())
        .collect()
}

/// One send as the law judges it: what the component gave with the
/// question, split the way the call carries it.
pub struct Send<'a> {
    /// The template words the call filled, as (name, word).
    pub arguments: &'a [(String, String)],
    /// The query pairs the call named, as (name, word).
    pub query: &'a [(String, String)],
    /// The document variables the call carried, as (name, word).
    pub variables: &'a [(String, String)],
}

/// The words of the route, sorted by who may give them: the words of
/// the adapter (name and kind), the query keys (name and kind), and
/// the names the host fills alone.
struct Shape {
    adapter: Vec<(String, String)>,
    keys: Vec<(String, String)>,
    host_named: BTreeSet<String>,
}

/// The words of the route, by source.
fn shape(route: &Value) -> Shape {
    let mut adapter = Vec::new();
    let mut host_named = BTreeSet::new();
    for v in route["variables"].as_array().unwrap_or(&Vec::new()) {
        let name = v["name"].as_str().expect("a name").to_string();
        let ty = v["ty"].as_str().expect("a kind").to_string();
        match v["source"].as_str().expect("a source") {
            "adapter" => adapter.push((name, ty)),
            _ => {
                host_named.insert(name);
            }
        }
    }
    let mut keys = Vec::new();
    for k in route["keys"].as_array().unwrap_or(&Vec::new()) {
        keys.push((
            k[0].as_str().expect("a key name").to_string(),
            k[1].as_str().expect("a key kind").to_string(),
        ));
    }
    Shape {
        adapter,
        keys,
        host_named,
    }
}

/// The real-table law over one send, against `table`: the operation
/// stands in the entry's operations, every given word is a word the
/// adapter may give and stands of its type, no word of the argument
/// or the instance is given, and every adapter word of the route
/// stands in the send, the walk's cursor alone excepted. The label word
/// of a marked road is no exception: the read that asks the marked
/// document speaks it, and one name is all the road carries. `Err`
/// names the breach in the law's own words.
pub fn judge(table: &Value, method: &str, operation: &str, send: &Send) -> Result<(), String> {
    let entry = entry_operations_of(table, method);
    if !entry.contains(operation) {
        return Err(format!(
            "{operation}: the entry {method} sends no such operation"
        ));
    }
    let route = route_of(table, operation);
    let Shape {
        adapter,
        keys,
        host_named,
    } = shape(&route);
    let given = |words: &[(String, String)], allowed: &[(String, String)]| -> Result<(), String> {
        for (name, word) in words {
            if host_named.contains(name) {
                return Err(format!(
                    "{operation}: the component gave the host's own word {name}"
                ));
            }
            let (_, ty) = allowed
                .iter()
                .find(|(n, _)| n == name)
                .ok_or_else(|| format!("{operation}: {name} is no word of the adapter"))?;
            routes::check_value(ty, word)
                .map_err(|_| format!("{operation}: {name} is no {}", ty))?;
        }
        Ok(())
    };
    given(send.arguments, &adapter)?;
    given(send.query, &keys)?;
    given(send.variables, &adapter)?;
    let written: BTreeSet<&str> = send
        .arguments
        .iter()
        .chain(send.variables.iter())
        .map(|(name, _)| name.as_str())
        .collect();
    for (name, ty) in &adapter {
        if ty == "cursor" {
            continue;
        }
        if !written.contains(name.as_str()) {
            return Err(format!(
                "{operation}: the adapter word {name} of the route stands unwritten"
            ));
        }
    }
    Ok(())
}
