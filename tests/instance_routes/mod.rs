//! The one law of the requests that both write realms of the code host
//! send, over what a fake host was asked.

use github_adapter::routes::Mapping;
use github_adapter::transport::Outbound;

/// Every request `asked` is one of `operations`, the realm's own, a
/// route of the mapping on the instance's repository with the factory's
/// credential, on the api origin, with no word of the host's in it
/// (law g).
pub fn only_the_instances_routes(m: &Mapping, asked: &[(String, Outbound)], operations: &[&str]) {
    for (op, request) in asked {
        assert!(operations.contains(&op.as_str()), "asked {op}");
        let route = m.route(op).expect("a route");
        assert_eq!(route.credential, "factory", "{op}");
        assert_eq!(request.origin, "api", "{op}");
        assert!(
            request.path == "/repos/{owner}/{repo}"
                || request.path.starts_with("/repos/{owner}/{repo}/"),
            "{op}: {}",
            request.path
        );
        for (name, _) in &request.args {
            assert!(name != "owner" && name != "repo", "{op}: {name}");
        }
    }
}
