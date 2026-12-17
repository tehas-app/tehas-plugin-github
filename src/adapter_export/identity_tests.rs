use super::recorded_transport::{answer_of, Form};
use super::tests::{served_of, through};
use super::*;
use crate::bindings::exports::tehas::adapter::credential as wit_credential;
use crate::transport::{Answer, Error};
use wit_site::GuestIdentity;

/// The recorded answer `name` of `tests/recorded/reads_identity`, as the
/// fake host's 2xx answer.
fn recording(name: &str) -> Result<Answer, Error> {
    Ok(answer_of(name, Form::Body))
}

/// A 2xx answer of no header and this body.
fn answered(body: Vec<u8>) -> Result<Answer, Error> {
    Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body,
    })
}

/// The host's answer of this status and no body.
fn status_of(status: u16) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: Vec::new(),
    })
}

/// An outcome held by its debug text: the world's records answer
/// `Debug` and not `PartialEq`, so a whole outcome is held by its text.
fn word(outcome: &wit_site::Outcome) -> String {
    format!("{outcome:?}")
}

/// The ports' outcome, in the world's words, to compare against.
fn worlds(outcome: Outcome) -> String {
    word(&crate::bindings::outcome_to_world(outcome))
}

/// The served reads, whole: the two rest reads, the viewer read,
/// the persisted code host reads, the ticket realm's reads, the
/// blueprint realm's edits and the board's files, each named beside the
/// port and method it answers and the operation of the mapping it
/// calls. A read joins [`SERVED_READS`] only when the component
/// answers it whole: its method gives the call (a persisted read
/// gives no word, the host fills every variable of a persisted
/// operation), the mapping names its route, its document stands in
/// the corpus, and a typed reader reads its answer into the ports'
/// value. This law is the list the registration must match.
#[test]
fn the_served_reads_are_the_reads_the_component_answers() {
    let want: Vec<(&str, &str, &str)> = vec![
        ("identity", "me", "Viewer"),
        ("identity", "standing", "identity.user_by_id"),
        (
            "identity",
            "standing-permission",
            "identity.standing_permission",
        ),
        ("identity", "account-by-login", "identity.user_by_login"),
        ("identity", "assignable", "identity.user_by_id"),
        ("identity", "assignable-check", "identity.assignee_check"),
    ];
    let got = served_of("identity");
    assert_eq!(got, want);
}

/// The standing read through the bound fake host: the account read
/// of the id asks `/user/{id}` with the one word, and the permission
/// read follows on the standing route, whole and wordless: its three
/// words are the host's, the instance pair and the login of the
/// account whose credential the call took (tehas-plugin-github#244);
/// Bob's grant, `write` by role and word alike, answers `Write`.
#[test]
fn the_standing_read_asks_the_account_then_the_permission_of_its_login() {
    let (got, asked) = through(
        vec![
            recording("reads_identity/user-102.json"),
            recording("reads_identity/permission-Bob.json"),
        ],
        || Identity::default().standing("102".to_string()),
    );
    assert_eq!(got.expect("Bob writes"), wit_site::Standing::Write);
    assert_eq!(asked.len(), 2, "the account read, then the permission");
    assert_eq!(asked[0].path, "/user/{id}");
    assert_eq!(asked[0].args, vec![("id".to_string(), "102".to_string())]);
    assert_eq!(
        asked[1].path,
        "/repos/{owner}/{name}/collaborators/{account-login}/permission"
    );
    assert!(
        asked[1].args.is_empty(),
        "the standing permission call carries no word of the caller: the taken login is the call's own"
    );
}

/// The account of a login through the bound fake host: the one read
/// of `/users/{who}` with the login as given, the account read back
/// whole; a bot is asked by its whole `<slug>[bot]` and its account
/// comes back without it.
#[test]
fn the_login_read_asks_once_and_round_trips_the_login() {
    let (got, asked) = through(vec![recording("reads_identity/login-alice.json")], || {
        Identity::default().account_by_login("alice".to_string())
    });
    let account = got.expect("the account of alice");
    assert_eq!(account.login, "alice");
    assert_eq!(account.id.as_deref(), Some("101"));
    assert_eq!(account.kind, world::AccountKind::Person);
    assert_eq!(account.realm, wit_site::Realm::CodeHost);
    assert_eq!(asked.len(), 1, "one read answers the login");
    assert_eq!(asked[0].path, "/users/{who}");
    assert_eq!(
        asked[0].args,
        vec![("who".to_string(), "alice".to_string())]
    );
    let (got, asked) = through(vec![recording("reads_identity/login-mirror.json")], || {
        Identity::default().account_by_login("mirror[bot]".to_string())
    });
    let account = got.expect("the bot mirror");
    assert_eq!(account.login, "mirror", "the bot answers without its [bot]");
    assert_eq!(account.kind, world::AccountKind::Bot);
    assert_eq!(
        asked[0].args,
        vec![("who".to_string(), "mirror[bot]".to_string())]
    );
}

/// The assignee check through the bound fake host: the account read
/// of the id, then the check of its login, `true` where the check
/// answers and `false` where it finds nothing twice under one login;
/// a bot is never an assignee, and no check is asked for it.
#[test]
fn the_assignable_read_checks_the_login_the_account_has_now() {
    let (got, asked) = through(
        vec![
            recording("reads_identity/user-102.json"),
            answered(Vec::new()),
        ],
        || Identity::default().assignable("102".to_string()),
    );
    assert!(got.expect("Bob may be assigned"), "the check answered");
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].path, "/user/{id}");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/assignees/{login}");
    assert_eq!(
        asked[1].args,
        vec![("login".to_string(), "Bob".to_string())]
    );
    let (got, asked) = through(
        vec![
            recording("reads_identity/user-102.json"),
            status_of(404),
            recording("reads_identity/user-102.json"),
        ],
        || Identity::default().assignable("102".to_string()),
    );
    assert!(
        !got.expect("Bob holds no assignment"),
        "the check found nothing"
    );
    assert_eq!(
        asked.len(),
        3,
        "the login read again settles the same login false, with no fourth ask"
    );
    let (got, asked) = through(vec![recording("reads_identity/user-900.json")], || {
        Identity::default().assignable("900".to_string())
    });
    assert!(
        !got.expect("a bot is no assignee"),
        "no check is asked for a bot"
    );
    assert_eq!(asked.len(), 1, "no check is asked for a bot");
}

/// The input rules hold at the port before any request: an account
/// number that is no whole id and a login GitHub never gives both
/// answer `Refused(Invalid)` with the host unasked.
#[test]
fn the_input_rules_refuse_at_the_port_before_any_request() {
    for id in ["", "0", "01", "+7", "7x"] {
        let replies = vec![recording("reads_identity/user-102.json")];
        let (got, asked) = through(replies.clone(), || {
            Identity::default().standing(id.to_string())
        });
        assert_eq!(
            word(&got.unwrap_err()),
            worlds(Outcome::Refused(Refusal::Invalid)),
            "{id:?}"
        );
        assert!(asked.is_empty(), "{id:?}: the host was still asked");
        let (got, asked) = through(replies.clone(), || {
            Identity::default().assignable(id.to_string())
        });
        assert_eq!(
            word(&got.unwrap_err()),
            worlds(Outcome::Refused(Refusal::Invalid)),
            "{id:?}"
        );
        assert!(asked.is_empty(), "{id:?}: the host was still asked");
    }
    for login in ["", "-", "a--b", &"a".repeat(40)] {
        let (got, asked) = through(vec![recording("reads_identity/login-alice.json")], || {
            Identity::default().account_by_login(login.to_string())
        });
        assert_eq!(
            word(&got.unwrap_err()),
            worlds(Outcome::Refused(Refusal::Invalid)),
            "{login:?}"
        );
        assert!(asked.is_empty(), "{login:?}: the host was still asked");
    }
}

/// A failure answers the port's way: the outcome crosses whole and
/// writes one row on the handle's tally, drained by `take_reports`
/// and never written twice. The permission answer naming another
/// account is `Unread(Inconsistent)` made once more and refused; the
/// permission finding nothing twice under one login is `NotFound`.
#[test]
fn a_failure_crosses_whole_and_writes_one_row_on_the_tally() {
    let identity = Identity::default();
    let (got, asked) = through(
        vec![recording("reads_identity/user-102.json"), status_of(403)],
        || identity.standing("102".to_string()),
    );
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::Forbidden));
    assert_eq!(
        asked.len(),
        2,
        "the refusal stops the read at the permission"
    );
    let reports = identity.take_reports();
    assert_eq!(reports.len(), 1, "one outcome, one row");
    assert_eq!(reports[0].port, world::PortName::Identity);
    assert_eq!(word(&reports[0].outcome), worlds(Outcome::Forbidden));
    assert_eq!(reports[0].calls, 1);
    assert!(
        identity.take_reports().is_empty(),
        "the tally drains: the host reads each outcome once"
    );
    // The foreign permission answer: the account read names 110, the
    // grant names 111; the read asks twice and still refuses.
    let (got, asked) = through(
        vec![
            recording("reads_identity/user-110.json"),
            recording("reads_identity/permission-grace.json"),
            recording("reads_identity/user-110.json"),
            recording("reads_identity/permission-grace.json"),
        ],
        || Identity::default().standing("110".to_string()),
    );
    assert_eq!(
        word(&got.unwrap_err()),
        worlds(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(asked.len(), 4, "an inconsistent answer is made once more");
    // The permission finding nothing twice under one login.
    let (got, asked) = through(
        vec![
            recording("reads_identity/user-102.json"),
            status_of(404),
            recording("reads_identity/user-102.json"),
            status_of(404),
        ],
        || Identity::default().standing("102".to_string()),
    );
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::NotFound));
    assert_eq!(asked.len(), 4, "the same login twice is GitHub's nothing");
}

/// The credential exports answer the one refusal: the plugin never
/// answers a credential call itself, every one of the five gives the
/// ports' `Refused(Unsupported)` as its whole answer, no value crosses
/// any of them, and the host is asked for none.
#[test]
fn the_credential_exports_answer_the_one_refusal_and_ask_no_one() {
    let refused = worlds(Outcome::Refused(Refusal::Unsupported));
    let (answers, asked) = through(Vec::new(), || {
        vec![
            word(&<Site as wit_credential::Guest>::app().unwrap_err()),
            word(&<Site as wit_credential::Guest>::is_group().unwrap_err()),
            word(&<Site as wit_credential::Guest>::mint().unwrap_err()),
            word(&<Site as wit_credential::Guest>::signed_in().unwrap_err()),
            word(&<Site as wit_credential::Guest>::app_made().unwrap_err()),
        ]
    });
    assert_eq!(answers, vec![refused.as_str(); answers.len()]);
    assert!(asked.is_empty(), "a refused credential call asks no host");
}

/// The identity exports answer what they kept after the tokens left:
/// the tally of a handle made now drains empty, the login read still
/// answers the account in its one question, and the six served reads
/// of the realm stand in the list the component answers whole.
#[test]
fn the_identity_exports_answer_what_they_kept() {
    let (got, _) = through(Vec::new(), || Identity::default().take_reports());
    assert!(got.is_empty(), "a handle made now has met no call");
    let (got, asked) = through(vec![recording("reads_identity/login-alice.json")], || {
        Identity::default().account_by_login("alice".to_string())
    });
    assert_eq!(
        got.expect("the kept read still answers").login,
        "alice",
        "the account of the kept login read"
    );
    assert_eq!(asked.len(), 1, "the kept read asks its one question");
    assert_eq!(served_of("identity").len(), 6, "the reads the realm keeps");
}
