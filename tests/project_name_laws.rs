//! The laws of the project's name (tehas-app/tehas-plugin-github#310).
//! GitHub allows a repository name that begins with a dot, as
//! `.github`, and one that ends in `.lock`. Five routes put the name of
//! the project into their path, filled by the host from the instance.
//! The kind those routes give it must take both names, so the host
//! fills the row that asks for the App's installation and the mint gets
//! a token; the lone dot, its double and a name with a slash stay
//! refused. The rows here are read as the vendored ports read them, and
//! the edge renders them with the host's own rule. Names and shapes
//! alone: no value of any credential stands in this file.

use github_adapter::routes;
use serde_json::Value;
use tehas_ports::reach::edge::{Taken, Values};
use tehas_ports::{Reach, Scope};

/// The owner of every project here.
const OWNER: &str = "acme";

/// Names GitHub allows for a repository that a git tag refuses.
const ALLOWED: [&str; 3] = [".github", "x.lock", ".dotfiles.lock"];

/// Names no repository has: the folder itself, the one above it, and
/// a name that would make a second part of the path.
const REFUSED: [&str; 3] = [".", "..", "a/b"];

/// The five routes whose path holds the project's name as the host
/// fills it from the instance.
const NAMED_ROUTES: [&str; 5] = [
    "credentials.installation",
    "identity.standing_permission",
    "blueprints.repo_asset",
    "blueprints.repo_file",
    "code_host.commit_archive",
];

fn manifest() -> Value {
    serde_json::from_str(include_str!("../tehas-plugin.json")).expect("the manifest is JSON")
}

fn reach() -> Reach {
    serde_json::from_value(manifest()["adapter"]["reach"].clone())
        .expect("the reach reads as the ports read it")
}

fn values(name: &str) -> Values {
    Values {
        project: format!("{OWNER}/{name}"),
        scope: Some(Scope::Read),
        code: None,
        back: None,
        name: None,
        client: None,
    }
}

/// The host renders the row by its path and method.
fn render(reach: &Reach, path: &str, name: &str, taken: &Taken) -> Result<String, String> {
    let row = reach
        .exact
        .iter()
        .find(|r| r.path == path)
        .unwrap_or_else(|| panic!("the reach holds no row {path}"));
    row.render(reach, &values(name), taken).map(|r| r.path)
}

/// The kind each of the five routes gives `name` in the table, and the
/// kind the reach row of the same path gives it in the manifest.
fn named_kinds() -> Vec<(String, String)> {
    let m = routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads");
    let rows = manifest()["adapter"]["reach"]["exact"]
        .as_array()
        .expect("the reach holds exact rows")
        .clone();
    let mut out = Vec::new();
    for op in NAMED_ROUTES {
        let route = m
            .route(op)
            .unwrap_or_else(|| panic!("the table holds no route {op}"));
        let var = route
            .variables
            .iter()
            .find(|v| v.name == "name" && v.source == "instance")
            .unwrap_or_else(|| panic!("{op}: the instance fills no name"));
        let path = route.path.clone().expect("a rest route has a path");
        assert!(
            path.split('/').any(|s| s == "{name}"),
            "{op}: the name stands in the path"
        );
        out.push((format!("{op} in the table"), var.ty.clone()));
        for row in rows.iter().filter(|r| r["path"] == path.as_str()) {
            let ty = row["vars"]["name"]["ty"]
                .as_str()
                .unwrap_or_else(|| panic!("{op}: the row names no kind of name"));
            out.push((format!("{op} in the reach"), ty.to_string()));
        }
    }
    out
}

/// A project named `.github` or `x.lock` gets its installation asked
/// and its token minted: the host fills the name into the path of the
/// installation row and into the body of the mint.
#[test]
fn a_project_named_dot_github_or_x_lock_gets_a_token() {
    let reach = reach();
    for name in ALLOWED {
        let path = render(
            &reach,
            "/repos/{owner}/{name}/installation",
            name,
            &Taken::default(),
        )
        .unwrap_or_else(|e| panic!("{name}: the installation row is not filled: {e}"));
        assert_eq!(path, format!("/repos/{OWNER}/{name}/installation"));
        let mut taken = Taken::default();
        taken.seed("grant", "7");
        render(
            &reach,
            "/app/installations/{grant}/access_tokens",
            name,
            &taken,
        )
        .unwrap_or_else(|e| panic!("{name}: the mint is not filled: {e}"));
    }
}

/// The same names read the standing permission of an account on the
/// project.
#[test]
fn a_project_named_dot_github_or_x_lock_reads_a_standing() {
    let reach = reach();
    let template = "/repos/{owner}/{name}/collaborators/{account-login}/permission";
    for name in ALLOWED {
        let mut taken = Taken::default();
        taken.seed("account-login", "octocat");
        let path = render(&reach, template, name, &taken)
            .unwrap_or_else(|e| panic!("{name}: the standing row is not filled: {e}"));
        assert_eq!(
            path,
            format!("/repos/{OWNER}/{name}/collaborators/octocat/permission")
        );
    }
}

/// The lone dot, its double and a name with a slash fill no row: the
/// installation is not asked and no token is minted.
#[test]
fn a_dot_folder_or_a_slash_in_the_name_gets_no_token() {
    let reach = reach();
    for name in REFUSED {
        assert!(
            render(
                &reach,
                "/repos/{owner}/{name}/installation",
                name,
                &Taken::default()
            )
            .is_err(),
            "{name:?}: the installation row was filled"
        );
        let mut taken = Taken::default();
        taken.seed("account-login", "octocat");
        assert!(
            render(
                &reach,
                "/repos/{owner}/{name}/collaborators/{account-login}/permission",
                name,
                &taken
            )
            .is_err(),
            "{name:?}: the standing row was filled"
        );
    }
}

/// On each of the five routes, in the table and in the reach, the kind
/// of `name` takes every name GitHub allows here and refuses the dot
/// folders and the slash, by the host's own rule of a kind.
#[test]
fn the_kind_of_the_name_holds_the_names_github_allows() {
    let kinds = named_kinds();
    assert!(
        kinds.len() >= NAMED_ROUTES.len() * 2,
        "each named route stands in the table and in the reach: {kinds:?}"
    );
    for (at, ty) in &kinds {
        for name in ALLOWED {
            assert!(
                tehas_ports::reach::kind_holds_value(ty, name),
                "{at}: the kind {ty} refuses the project name {name}"
            );
        }
        for name in REFUSED {
            assert!(
                !tehas_ports::reach::kind_holds_value(ty, name),
                "{at}: the kind {ty} takes {name:?}"
            );
        }
    }
}
