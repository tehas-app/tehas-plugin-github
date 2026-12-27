use super::recorded_transport::{answer_of, Form};
use super::tests::{served_of, through};
use super::*;
use crate::bindings::exports::tehas::adapter::credential as wit_credential;
use crate::transport::{Answer, Error};
use tehas_ports::At;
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

/// The served reads, whole: the two rest reads, the viewer read and
/// the person's own read beside it, the persisted code host reads, the
/// ticket realm's reads, the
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
        // The person's own read beside the stored query (tehas-
        // app/tehas-plugin-github#296): the rest row of class person.
        ("identity", "me-person", "identity.me"),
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

/// The handle of a signed-in person, as the host opens it: the actor
/// carries a keyring key, never a token (tehas-app/tehas-plugin-github#296).
fn person_handle() -> Identity {
    Identity {
        by: Some(wit_site::Actor::Person("own-key".to_string())),
        ..Default::default()
    }
}

/// The person handle's `me` (tehas-app/tehas-plugin-github#296): the
/// account of its own token is read by the rest row of class person,
/// never the stored query. The ask is the one bare ask of `/user` (nothing names
/// an account: the token is the ask), the answer read as its own: the
/// world's login folded, the whole id, the kind the answer says.
#[test]
fn the_person_handle_reads_the_account_of_its_own_token() {
    let person = person_handle();
    let (got, asked) = through(vec![recording("reads_identity/user-102.json")], || {
        person.me()
    });
    let account = got.expect("the person behind the token is Bob");
    assert_eq!(account.login, "bob");
    assert_eq!(account.id.as_deref(), Some("102"));
    assert_eq!(account.kind, world::AccountKind::Person);
    assert_eq!(account.realm, wit_site::Realm::CodeHost);
    assert_eq!(asked.len(), 1, "the one rest row, and no stored query");
    assert_eq!(asked[0].origin, "api");
    assert_eq!(asked[0].method, "GET");
    assert_eq!(asked[0].path, "/user");
    assert!(
        asked[0].args.is_empty()
            && asked[0].query.is_empty()
            && asked[0].headers.is_empty()
            && asked[0].body.is_none(),
        "the account of the token asks bare: nothing names an account"
    );
}

/// The factory handle's `me` changes not at all (tehas-
/// app/tehas-plugin-github#296): under the factory's own actor the
/// stored query still rides. The ask is the one ask of the `/graphql` row, the
/// viewer answer read into the ports' account as it always was.
#[test]
fn the_factory_handle_still_asks_the_stored_viewer() {
    let ours = Identity {
        by: Some(wit_site::Actor::Ours(
            crate::bindings::tehas::adapter::outcome::Scope::Full,
        )),
        ..Default::default()
    };
    let (got, asked) = through(vec![recording("identity/me-app.json")], || ours.me());
    let account = got.expect("the viewer came back");
    assert_eq!(
        account.login, "tehas-bot",
        "the stored query's own answer, folded"
    );
    assert_eq!(account.id.as_deref(), Some("900"));
    assert_eq!(account.kind, world::AccountKind::Unknown);
    assert_eq!(asked.len(), 1, "the stored query, not the rest row");
    assert_eq!(asked[0].path, "/graphql");
}

/// What the person's own read will not answer as an account: no id and
/// a type GitHub never gives are `Unread(Malformed)`, a `[bot]` beside
/// another type is `Unread(Inconsistent)`, an organisation is no
/// account (`NotFound`, as for the login read), and the site's refusal
/// of the token crosses whole as `SignedOut`, written once on the
/// handle's tally, each on the one ask and with nothing asked after. A
/// bot's own token does answer: the bot's kind, its login without the
/// suffix.
#[test]
fn the_persons_own_read_holds_its_answer_to_an_account() {
    for body in [
        r#"{"login":"bob","type":"User"}"#,
        r#"{"id":5,"login":"bob","type":"Ghost"}"#,
    ] {
        let (got, asked) = through(vec![whole(body)], || person_handle().me());
        assert_eq!(
            word(&got.unwrap_err()),
            worlds(Outcome::Unread(Unread::Malformed)),
            "{body}"
        );
        assert_eq!(asked.len(), 1, "{body}: the one row, asked once");
    }
    let (got, _) = through(
        vec![whole(r#"{"id":5,"login":"bob","type":"Bot"}"#)],
        || person_handle().me(),
    );
    assert_eq!(
        word(&got.unwrap_err()),
        worlds(Outcome::Unread(Unread::Inconsistent)),
        "a [bot] beside another type answers none"
    );
    let (got, asked) = through(vec![recording("reads_identity/user-108.json")], || {
        person_handle().me()
    });
    assert_eq!(
        word(&got.unwrap_err()),
        worlds(Outcome::NotFound),
        "an organisation is no account of the realm"
    );
    assert_eq!(asked.len(), 1, "the one row, asked once");
    let (got, _) = through(vec![recording("reads_identity/user-900.json")], || {
        person_handle().me()
    });
    let account = got.expect("a bot's own token is a bot");
    assert_eq!(
        account.login, "tehas-bot",
        "the bot's login without its suffix"
    );
    assert_eq!(account.kind, world::AccountKind::Bot);
    // The refusal of the token crosses whole, the way every rest call's
    // does, and stands once on the tally.
    let person = person_handle();
    let (got, _) = through(vec![status_of(401)], || person.me());
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::SignedOut));
    let reports = person.take_reports();
    assert_eq!(reports.len(), 1, "one outcome, one row");
    assert_eq!(word(&reports[0].outcome), worlds(Outcome::SignedOut));
    assert_eq!(reports[0].port, world::PortName::Identity);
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
/// permission finding nothing answers none at its first reading, the
/// pair asked once.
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
    // The permission finding nothing answers none at its first
    // reading: the pair is asked once, never a second time.
    let (got, asked) = through(
        vec![recording("reads_identity/user-102.json"), status_of(404)],
        || Identity::default().standing("102".to_string()),
    );
    assert_eq!(
        got.expect("the nothing answers standing"),
        wit_site::Standing::None,
        "GitHub's nothing under an answered account is none, no refusal"
    );
    assert_eq!(
        asked.len(),
        2,
        "the pair is asked once: the host holds its plan to one call"
    );
}

/// The whole answer of a row whose body the realm may read: a 200 of
/// this text.
fn whole(body: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    })
}

/// The mint export drives its two rows through the shell: the
/// installation of the instance's project, then the token of it, each
/// named by its bare template, and the whole end answers the minted
/// nothing. The denial of the first row crosses in the world's words
/// and stops the export before the token row.
#[test]
fn the_mint_export_asks_the_installation_then_the_token() {
    let (got, asked) = through(
        vec![whole("{}"), whole("{}")],
        <Site as wit_credential::Guest>::mint,
    );
    assert!(got.is_ok(), "the mint answers nothing");
    assert_eq!(asked.len(), 2, "the installation, then the token");
    assert_eq!(asked[0].origin, "api");
    assert_eq!(asked[0].method, "GET");
    assert_eq!(asked[0].path, "/repos/{owner}/{name}/installation");
    assert_eq!(asked[1].method, "POST");
    assert_eq!(asked[1].path, "/app/installations/{grant}/access_tokens");
    let (got, asked) = through(
        vec![status_of(403), whole("{}")],
        <Site as wit_credential::Guest>::mint,
    );
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::Forbidden));
    assert_eq!(
        asked.len(),
        1,
        "the refusal stopped the export before the token row"
    );
}

/// A used-up limit at the App's own account, on a made answer
/// (`tests/made`), crosses the export in the world's words, as the limit
/// and its end, and nothing is asked after it.
#[test]
fn the_facts_export_tells_a_used_up_limit_with_its_end_on_a_made_answer() {
    for (status, headers, body) in super::made::answers("limit-until-the-reset") {
        let used_up = Ok(Answer {
            status,
            headers,
            body,
        });
        let (got, asked) = through(
            vec![whole(r#"{"slug":"tehas-bot","permissions":{}}"#), used_up],
            <Site as wit_credential::Guest>::app,
        );
        assert_eq!(
            word(&got.unwrap_err()),
            worlds(Outcome::Spent {
                pool: Pool::Calls,
                until: At::new(1_797_786_000),
            }),
            "{status}"
        );
        assert_eq!(asked.len(), 2, "{status}: nothing is asked after the limit");
    }
}

/// The facts export drives its four rows through the shell, in order,
/// each named by its bare template, and gives the facts whole: the
/// permissions with their levels, the accounts, and the stay.
#[test]
fn the_facts_export_asks_its_four_rows_in_order() {
    let (got, asked) = through(
        vec![
            whole(r#"{"slug":"tehas-bot","permissions":{"contents":"write","metadata":"read"}}"#),
            whole(r#"{"login":"tehas-bot[bot]"}"#),
            whole(r#"[{"account":{"login":"acme"}}]"#),
            whole("{}"),
        ],
        <Site as wit_credential::Guest>::app,
    );
    let facts = got.expect("the facts of a whole site");
    assert_eq!(
        facts.grants,
        vec![
            ("contents".to_string(), "write".to_string()),
            ("metadata".to_string(), "read".to_string()),
        ],
        "the permissions and their levels, in the site's words"
    );
    assert_eq!(facts.on, vec!["acme".to_string()]);
    assert!(facts.here, "the App is installed on this project");
    let rows: Vec<(&str, &str)> = asked
        .iter()
        .map(|row| (row.method.as_str(), row.path.as_str()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("GET", "/app"),
            ("GET", "/users/{bot}"),
            ("GET", "/app/installations"),
            ("GET", "/repos/{owner}/{name}/installation"),
        ],
        "the four rows, in order, each by its bare template"
    );
}

/// The group export asks the one account row by its bare template:
/// the organisation's word answers true, every other kind word false,
/// and each call ends on the read it asked.
#[test]
fn the_group_export_asks_the_account_by_its_template() {
    for (kind, group) in [("Organization", true), ("User", false)] {
        let (got, asked) = through(
            vec![whole(&format!(r#"{{"type":"{kind}"}}"#))],
            <Site as wit_credential::Guest>::is_group,
        );
        assert_eq!(got.expect("the account answered"), group, "{kind}");
        assert_eq!(asked.len(), 1, "{kind}: the one account row");
        assert_eq!(asked[0].origin, "api");
        assert_eq!(asked[0].method, "GET");
        assert_eq!(asked[0].path, "/users/{group}");
    }
}

/// The sign-in export drives the exchange, then the person, each by
/// its bare template, and the whole end answers nothing; the code's
/// own refusal answers forbidden in the world's words and never asks
/// the person row.
#[test]
fn the_sign_in_export_asks_the_exchange_then_the_person() {
    let (got, asked) = through(
        vec![whole("{}"), whole("{}")],
        <Site as wit_credential::Guest>::signed_in,
    );
    assert!(got.is_ok(), "the person came through");
    assert_eq!(asked.len(), 2, "the exchange, then the person");
    assert_eq!(asked[0].method, "POST");
    assert_eq!(asked[0].path, "/login/oauth/access_token");
    assert_eq!(asked[1].method, "GET");
    assert_eq!(asked[1].path, "/user");
    let (got, asked) = through(
        vec![whole(r#"{"error":"bad_verification_code"}"#)],
        <Site as wit_credential::Guest>::signed_in,
    );
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::Forbidden));
    assert_eq!(
        asked.len(),
        1,
        "the refusal stopped the export before the person row"
    );
}

/// The making export asks the conversion once, by its bare template:
/// the 201 answers the made App with no value crossing, and a 422 of
/// a spent code answers forbidden in the world's words.
#[test]
fn the_making_export_asks_the_conversion_once() {
    let (got, asked) = through(
        vec![status_of(201)],
        <Site as wit_credential::Guest>::app_made,
    );
    assert!(got.is_ok(), "the App was made");
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].origin, "api");
    assert_eq!(asked[0].method, "POST");
    assert_eq!(asked[0].path, "/app-manifests/{code}/conversions");
    let (got, _) = through(
        vec![status_of(422)],
        <Site as wit_credential::Guest>::app_made,
    );
    assert_eq!(word(&got.unwrap_err()), worlds(Outcome::Forbidden));
}

/// No argument, no query key, no header and no body ever leaves with a
/// credential row: over the whole realm, ten requests, every one of
/// them the row's bare template and nothing beside.
#[test]
fn no_word_of_a_credential_call_ever_leaves() {
    let mut asked = Vec::new();
    asked.extend(
        through(
            vec![whole("{}"), whole("{}")],
            <Site as wit_credential::Guest>::mint,
        )
        .1,
    );
    asked.extend(
        through(
            vec![
                whole(r#"{"slug":"tehas-bot","permissions":{}}"#),
                whole(r#"{"login":"tehas-bot[bot]"}"#),
                whole("[]"),
                whole("{}"),
            ],
            <Site as wit_credential::Guest>::app,
        )
        .1,
    );
    asked.extend(
        through(
            vec![whole(r#"{"type":"User"}"#)],
            <Site as wit_credential::Guest>::is_group,
        )
        .1,
    );
    asked.extend(
        through(
            vec![whole("{}"), whole("{}")],
            <Site as wit_credential::Guest>::signed_in,
        )
        .1,
    );
    asked.extend(
        through(
            vec![status_of(201)],
            <Site as wit_credential::Guest>::app_made,
        )
        .1,
    );
    assert_eq!(asked.len(), 10, "every row of the realm, asked bare");
    for row in &asked {
        assert!(
            row.args.is_empty()
                && row.query.is_empty()
                && row.headers.is_empty()
                && row.body.is_none(),
            "{} {}: a word left with the row",
            row.method,
            row.path
        );
    }
}

/// The identity exports answer what they kept after the tokens left:
/// the tally of a handle made now drains empty, the login read still
/// answers the account in its one question, and the seven served reads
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
    assert_eq!(served_of("identity").len(), 7, "the reads the realm keeps");
}
