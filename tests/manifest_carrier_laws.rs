//! The manifest round of the plugin registry (factory alpha.10, plugin
//! alpha.9): the chosen carrier of `tehas-plugin.json` held to the
//! component's own [`routes::CARRIED`] table, so manifest and table can
//! not part again. The methods half of the pair stands in
//! `tests/standing_rows_laws.rs` and `tests/test_manifest.py`: every
//! method of the component that holds a route is named by the exact row
//! that holds it, save a route that binds a taken value, which a method
//! may name while its own row answers the credential port.

use github_adapter::routes;
use serde_json::Value;

fn manifest() -> Value {
    serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON")
}

/// (The carrier.) The reach holds exactly one carried chosen row, and it
/// is the table's one path row: the same write route, the same read with
/// its field, the same argument pair, and the variable the figure fills
/// is the path variable the row names. The route of that write holds the
/// variable as the carried figure, and the read the carrier names
/// answers the field it names. No body row of the table rides the
/// manifest: only the host sends the figure of the one remove, the way
/// it holds the send to the call's own reading.
#[test]
fn the_chosen_carrier_is_the_table_path_row() {
    let mapping =
        routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads");
    let document = manifest();
    let chosen = document["adapter"]["reach"]["chosen"]
        .as_array()
        .expect("the reach holds chosen rows");
    // Every chosen row is a rest route of the table, named whole.
    for row in chosen {
        let method = row["method"].as_str().expect("a chosen method");
        let path = row["path"].as_str().expect("a chosen path");
        let matched: Vec<&routes::Route> = mapping
            .routes
            .iter()
            .filter(|r| {
                r.kind == routes::Kind::Rest
                    && r.method.as_deref() == Some(method)
                    && r.path.as_deref() == Some(path)
            })
            .collect();
        assert_eq!(
            matched.len(),
            1,
            "chosen row {method} {path} is no single rest route of the table"
        );
    }
    let carried: Vec<&Value> = chosen
        .iter()
        .filter(|c| c.get("carried").is_some())
        .collect();
    assert_eq!(
        carried.len(),
        1,
        "the reach carries one chosen row, the table's one path row"
    );
    let c = carried[0];
    let path_rows: Vec<&routes::Carrier> = routes::CARRIED
        .iter()
        .filter(|k| matches!(k.position, routes::Position::Path(_)))
        .collect();
    assert_eq!(path_rows.len(), 1, "the table holds its one path row");
    let k = path_rows[0];
    let route = mapping
        .routes
        .iter()
        .find(|r| r.operation == k.write)
        .unwrap_or_else(|| panic!("the table holds no route {}", k.write));
    assert_eq!(
        c["method"].as_str(),
        route.method.as_deref(),
        "the carried row is the write of the path row"
    );
    assert_eq!(
        c["path"].as_str(),
        route.path.as_deref(),
        "the carried row is the route of the path row"
    );
    assert_eq!(
        c["carried"]["read"].as_str(),
        Some(k.read),
        "the carrier names the read of the row"
    );
    assert_eq!(
        c["carried"]["field"].as_str(),
        Some(k.field),
        "the carrier names the field of the row"
    );
    assert_eq!(
        c["carried"]["read_arg"].as_str(),
        Some(k.read_arg),
        "the carrier names the read argument of the row"
    );
    assert_eq!(
        c["carried"]["write_arg"].as_str(),
        Some(k.write_arg),
        "the carrier names the write argument of the row"
    );
    assert_eq!(
        c["carried"]["variable"].as_str(),
        Some(k.position_name()),
        "the carrier fills the path variable the row names"
    );
    // The route of the write holds that very variable as the carried
    // figure: a number the call's own reading gives, never a locator's
    // name and never the component's word.
    assert!(
        route
            .variables
            .iter()
            .any(|v| { v.name == k.position_name() && v.ty == "number" && v.source == "carried" }),
        "the route of the carried write holds no carried figure {}/number/carried",
        k.position_name()
    );
    // The read the carrier names answers the field it names, as the
    // table's own fold reads it.
    assert_eq!(
        routes::read_field(k.read),
        Some(k.field),
        "the carrier reads a field the row's read does not answer"
    );
}
