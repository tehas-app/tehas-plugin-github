//! The laws of the reads of the identity realm (`src/reads_identity.rs`):
//! the standing of an account on the instance's repository, the account a
//! login names, and whether an account may be assigned. Each read is
//! driven over a fake transport keyed by operation name, which answers
//! each operation from its queue of recorded answers and keeps what it
//! was asked; the recordings are those of `tests/recorded/reads_identity`,
//! each named in its PROVENANCE. The laws hold the factory's rules at
//! these seams: the whole number rule of an id before any request, the
//! standing word read through the cap, an answer naming another account
//! refused, the login round trip exact, and every refusal branch named.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as wit_out;
use github_adapter::reads_identity::{
    self as reads_identity, Holder, ACCOUNT_BY_ID, ACCOUNT_BY_LOGIN, ASSIGNEE, STANDING_PERMISSION,
};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

/// The recorded answer `name` of `tests/recorded/reads_identity`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/reads_identity")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A recorded answer as JSON, to be changed by a law.
fn json_of(name: &str) -> Value {
    serde_json::from_slice(&recorded(name)).expect("the recording is JSON")
}

/// A value as an answer's bytes.
fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).expect("the value writes")
}

/// One request the fake was asked: the operation, the arguments and the
/// query pairs of its call.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `body`, status 2xx, no header.
    fn answering(mut self, operation: &str, body: Vec<u8>) -> Self {
        self.push(operation, Ok(answered(Vec::new(), body)));
        self
    }

    /// The fake with `operation` giving `answer` next, after any it
    /// already holds for it.
    fn pushing(mut self, operation: &str, answer: Result<Answered, Outcome>) -> Self {
        self.push(operation, answer);
        self
    }

    /// One more answer in the queue of `operation`.
    fn push(&mut self, operation: &str, answer: Result<Answered, Outcome>) {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }

    /// The arguments of the ask at `at`.
    fn args(&self, at: usize) -> &[(String, String)] {
        &self.asked[at].1
    }
}

/// A 2xx answer of these headers and this body.
fn answered(headers: Vec<(String, String)>, body: Vec<u8>) -> Answered {
    Answered { headers, body }
}

/// An answer of the fake: owned, so a queue can give its last again.
fn again(answer: &Result<Answered, Outcome>) -> Result<Answered, Outcome> {
    match answer {
        Ok(a) => Ok(answered(a.headers.clone(), a.body.clone())),
        Err(o) => Err(o.clone()),
    }
}

impl Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.asked.push((
            operation.to_string(),
            call.arguments.clone(),
            call.query.clone(),
        ));
        assert!(
            call.variables.is_empty(),
            "{operation}: a variable of the call's own"
        );
        assert!(call.body.is_none(), "{operation}: a read sends no body");
        let Some(queue) = self.answers.get_mut(operation) else {
            return Err(Outcome::Refused(Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(Refusal::Invalid))),
        }
    }
}

/// A whole read refused its input: the ports' `Refused(Invalid)`.
fn invalid<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::Refused(Refusal::Invalid)));
}

/// A whole read answered the ports' failure `want`.
fn failed<T: std::fmt::Debug>(got: Result<T, Outcome>, want: Outcome) {
    assert_eq!(got.err(), Some(want));
}

/// A whole read found nothing: the ports' `NotFound`.
fn not_found<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::NotFound));
}

/// A pure reader refused its answer as the unread word `want`.
fn unread<T: std::fmt::Debug>(got: Result<T, Unread>, want: Unread) {
    assert_eq!(got.err(), Some(want));
}

/// The standing of the account `who`, with this account read and this
/// permission answer.
fn standing_by(
    who: &str,
    account: Vec<u8>,
    permission: Result<Answered, Outcome>,
) -> (Fake, Result<wit::Standing, Outcome>) {
    let host = Fake::default()
        .answering(ACCOUNT_BY_ID, account)
        .pushing(STANDING_PERMISSION, permission);
    let mut host = host;
    let got = reads_identity::standing(&mut host, who);
    (host, got)
}

/// The standing of the account 102, Bob, with this permission answer
/// beside the account read of his own.
fn standing_with(
    account: Vec<u8>,
    permission: Result<Answered, Outcome>,
) -> (Fake, Result<wit::Standing, Outcome>) {
    standing_by("102", account, permission)
}

/// A permission answer of this user id, role name and legacy word, the
/// two words each omittable by giving None.
fn grant(id: u64, role: Option<&str>, word: Option<&str>) -> Vec<u8> {
    let mut grant = json!({ "user": { "id": id, "login": "Bob" } });
    if let Some(role) = role {
        grant["role_name"] = json!(role);
    }
    if let Some(word) = word {
        grant["permission"] = json!(word);
    }
    bytes(&grant)
}

/// The standing the grant of these two words answers, held to id 102.
fn standing_of(role: Option<&str>, word: Option<&str>) -> Result<wit::Standing, Unread> {
    reads_identity::read_permission(&grant(102, role, word), 102)
}

// The whole number rule, before any request.

#[test]
fn an_account_number_that_is_no_whole_id_is_refused_before_any_request() {
    for word in [
        "",
        "0",
        "01",
        "+7",
        "7x",
        " 7",
        "7 ",
        "-1",
        "1.0",
        "7e2",
        &"7".repeat(21),
    ] {
        let mut host = Fake::default().answering(ACCOUNT_BY_ID, recorded("user-102.json"));
        invalid(reads_identity::standing(&mut host, word));
        assert!(host.asked.is_empty(), "{word:?}: a request was still asked");
        invalid(reads_identity::assignable(&mut host, word));
        assert!(host.asked.is_empty(), "{word:?}: a request was still asked");
    }
    assert_eq!(
        reads_identity::id_of("18446744073709551615"),
        Ok(u64::MAX),
        "the largest whole id reads whole"
    );
    invalid(reads_identity::id_of("18446744073709551616"));
    invalid(reads_identity::id_of("0"));
}

// The standing: the two reads, the grant word through the cap.

#[test]
fn the_standing_asks_the_account_then_the_permission_of_the_login_it_names() {
    let (host, got) = standing_with(
        recorded("user-102.json"),
        Ok(answered(Vec::new(), recorded("permission-Bob.json"))),
    );
    assert_eq!(got, Ok(wit::Standing::Write), "Bob writes");
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID, STANDING_PERMISSION],
        "the account read, then the permission of its login"
    );
    assert_eq!(host.args(0), &[("id".to_string(), "102".to_string())]);
    assert!(
        host.args(1).is_empty(),
        "the standing permission call carries no word: its taken login is the call's own"
    );
}

#[test]
fn the_standing_reads_the_grant_through_the_cap() {
    use wit::Standing;
    // The factory's table: the base role at its own rank, held to the
    // highest the legacy word agrees with.
    assert_eq!(
        standing_of(Some("admin"), Some("admin")),
        Ok(Standing::Admin)
    );
    assert_eq!(
        standing_of(Some("admin"), Some("write")),
        Ok(Standing::Maintain)
    );
    assert_eq!(
        standing_of(Some("write"), Some("write")),
        Ok(Standing::Write)
    );
    assert_eq!(
        standing_of(Some("maintain"), Some("admin")),
        Ok(Standing::Maintain)
    );
    assert_eq!(
        standing_of(Some("write"), Some("read")),
        Ok(Standing::Triage)
    );
    assert_eq!(
        standing_of(Some("triage"), Some("read")),
        Ok(Standing::Triage)
    );
    assert_eq!(standing_of(Some("read"), Some("admin")), Ok(Standing::Read));
    assert_eq!(standing_of(Some("none"), Some("admin")), Ok(Standing::None));
    assert_eq!(standing_of(Some("none"), None), Ok(Standing::None));
    // The legacy word alone, GitHub's four, which fold maintain into
    // write and triage into read: no reading of the word alone reaches
    // Maintain or Triage.
    assert_eq!(standing_of(None, Some("admin")), Ok(Standing::Admin));
    assert_eq!(standing_of(None, Some("write")), Ok(Standing::Write));
    assert_eq!(standing_of(None, Some("read")), Ok(Standing::Read));
    assert_eq!(standing_of(None, Some("none")), Ok(Standing::None));
    // A custom role is never above Read: any access answers Read, none
    // answers None, and without a word it is no answer.
    assert_eq!(
        standing_of(Some("deployer"), Some("write")),
        Ok(Standing::Read)
    );
    assert_eq!(
        standing_of(Some("deployer"), Some("none")),
        Ok(Standing::None)
    );
    assert_eq!(
        standing_of(Some("deployer"), Some("admin")),
        Ok(Standing::Read)
    );
    unread(standing_of(Some("deployer"), None), Unread::Malformed);
    unread(
        standing_of(Some("deployer"), Some("maybe")),
        Unread::Malformed,
    );
    // A base role beside a word not of the four is no answer either.
    unread(standing_of(Some("write"), Some("maybe")), Unread::Malformed);
    unread(standing_of(None, None), Unread::Malformed);
    unread(standing_of(None, Some("maybe")), Unread::Malformed);
    // A role that is no word is no answer.
    let role_is_a_number = bytes(&json!({
        "user": { "id": 102 }, "role_name": 3, "permission": "write"
    }));
    unread(
        reads_identity::read_permission(&role_is_a_number, 102),
        Unread::Malformed,
    );
    // The factory's own recordings: Bob writes, peggy holds a custom
    // role beside the word write, and her answer is peggy's alone.
    assert_eq!(
        reads_identity::read_permission(&recorded("permission-Bob.json"), 102),
        Ok(Standing::Write)
    );
    assert_eq!(
        reads_identity::read_permission(&recorded("permission-peggy.json"), 124),
        Ok(Standing::Read),
        "a deployer reads, whatever the word folds to"
    );
}

#[test]
fn the_permission_answer_must_name_the_account_asked() {
    // The factory's recording: the permission beside the id 110 names
    // the account 111. The read asks twice and still refuses.
    let mut host = Fake::default()
        .answering(ACCOUNT_BY_ID, recorded("user-110.json"))
        .answering(STANDING_PERMISSION, recorded("permission-grace.json"));
    failed(
        reads_identity::standing(&mut host, "110"),
        Outcome::Unread(Unread::Inconsistent),
    );
    assert_eq!(
        host.operations(),
        vec![
            ACCOUNT_BY_ID,
            STANDING_PERMISSION,
            ACCOUNT_BY_ID,
            STANDING_PERMISSION
        ],
        "an inconsistent account read is made once more, then the answer stands"
    );
    unread(
        reads_identity::read_permission(&recorded("permission-grace.json"), 110),
        Unread::Inconsistent,
    );
    assert_eq!(
        reads_identity::read_permission(&recorded("permission-grace.json"), 111),
        Ok(wit::Standing::Admin),
        "the same answer is the standing of the account it names"
    );
}

#[test]
fn an_account_answer_that_does_not_read_is_no_holder() {
    assert_eq!(
        reads_identity::read_user(&recorded("user-101.json"), 101),
        Ok(Holder::User("alice".to_string())),
        "the account read of alice is the user alice"
    );
    unread(
        reads_identity::read_user(&recorded("user-101.json"), 102),
        Unread::Inconsistent,
    );
    unread(
        reads_identity::read_user(b"not json", 101),
        Unread::Malformed,
    );
    unread(
        reads_identity::read_user(&bytes(&json!({ "login": "alice" })), 101),
        Unread::Malformed,
    );
    unread(
        reads_identity::read_user(
            &bytes(&json!({ "id": 101, "login": "alice", "type": "Wizard" })),
            101,
        ),
        Unread::Malformed,
    );
    unread(
        reads_identity::read_user(
            &bytes(&json!({ "id": 101, "login": "", "type": "User" })),
            101,
        ),
        Unread::Malformed,
    );
    assert_eq!(
        reads_identity::read_user(&recorded("user-108.json"), 108),
        Ok(Holder::Organisation)
    );
    assert_eq!(
        reads_identity::read_user(&recorded("user-900.json"), 900),
        Ok(Holder::Bot)
    );
}

#[test]
fn a_bot_and_an_organisation_hold_no_standing_and_ask_no_permission() {
    let (host, got) = standing_by("900", recorded("user-900.json"), Err(Outcome::NotFound));
    assert_eq!(got, Ok(wit::Standing::None), "an App holds no standing");
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID],
        "no permission is asked"
    );
    let (host, got) = standing_by("108", recorded("user-108.json"), Err(Outcome::NotFound));
    assert_eq!(
        got,
        Ok(wit::Standing::None),
        "an organisation holds no standing"
    );
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID]);
}

#[test]
fn a_permission_that_finds_nothing_twice_under_one_login_is_not_found() {
    let (host, got) = standing_with(recorded("user-102.json"), Err(Outcome::NotFound));
    not_found(got);
    assert_eq!(
        host.operations(),
        vec![
            ACCOUNT_BY_ID,
            STANDING_PERMISSION,
            ACCOUNT_BY_ID,
            STANDING_PERMISSION
        ],
        "the same login twice is GitHub's nothing, not a rename"
    );
}

#[test]
fn a_login_renamed_between_the_two_reads_is_read_once_more() {
    // The account read first says Bob; the permission finds nothing;
    // the account read then says Bobby, and the permission answers.
    let bobby = {
        let mut bobby = json_of("user-102.json");
        bobby["login"] = json!("Bobby");
        bytes(&bobby)
    };
    let mut host = Fake::default()
        .answering(ACCOUNT_BY_ID, recorded("user-102.json"))
        .answering(ACCOUNT_BY_ID, bobby)
        .pushing(STANDING_PERMISSION, Err(Outcome::NotFound))
        .pushing(
            STANDING_PERMISSION,
            Ok(answered(Vec::new(), recorded("permission-Bob.json"))),
        );
    assert_eq!(
        reads_identity::standing(&mut host, "102"),
        Ok(wit::Standing::Write),
        "the second pass under the login the id has now answers"
    );
    assert_eq!(
        host.operations(),
        vec![
            ACCOUNT_BY_ID,
            STANDING_PERMISSION,
            ACCOUNT_BY_ID,
            STANDING_PERMISSION
        ]
    );
    assert!(
        host.args(3).is_empty(),
        "the retry asks the standing permission whole again: the rename rides the account read, never a caller word"
    );
}

#[test]
fn a_failure_of_either_read_passes_on_and_stays_a_failure() {
    let (host, got) = standing_with(recorded("user-102.json"), Err(Outcome::Forbidden));
    failed(got, Outcome::Forbidden);
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID, STANDING_PERMISSION]);
    let mut host = Fake::default().pushing(
        ACCOUNT_BY_ID,
        Err(Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No,
        }),
    );
    failed(
        reads_identity::standing(&mut host, "102"),
        Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::No,
        },
    );
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID],
        "a timeout is never standing none"
    );
}

// The account of a login: the round trip exact.

#[test]
fn the_account_of_a_login_rounds_trip_the_login_asked() {
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-alice.json"));
    let got = reads_identity::account_by_login(&mut host, "alice");
    let account = got.expect("the account of alice");
    assert_eq!(account.login, "alice");
    assert_eq!(account.id.as_deref(), Some("101"));
    assert_eq!(account.kind, wit_out::AccountKind::Person);
    assert_eq!(account.realm, wit::Realm::CodeHost);
    assert_eq!(host.operations(), vec![ACCOUNT_BY_LOGIN]);
    assert_eq!(host.args(0), &[("who".to_string(), "alice".to_string())]);
}

#[test]
fn a_bot_is_asked_by_its_whole_login_and_comes_back_without_it() {
    // The whole `<slug>[bot]` is the bot's login: the bare slug is
    // another account's. gh's `app/<slug>` is the same bot.
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-mirror.json"));
    let account =
        reads_identity::account_by_login(&mut host, "mirror[bot]").expect("the bot mirror");
    assert_eq!(
        account.login, "mirror",
        "the bot comes back without its [bot]"
    );
    assert_eq!(account.kind, wit_out::AccountKind::Bot);
    assert_eq!(account.id.as_deref(), Some("933"));
    assert_eq!(
        host.args(0),
        &[("who".to_string(), "mirror[bot]".to_string())]
    );
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("user-900.json"));
    let account = reads_identity::account_by_login(&mut host, "app/tehas-bot")
        .expect("the App's bot by gh's spelling");
    assert_eq!(account.login, "tehas-bot");
    assert_eq!(account.kind, wit_out::AccountKind::Bot);
    assert_eq!(
        host.args(0),
        &[("who".to_string(), "tehas-bot[bot]".to_string())],
        "app/<slug> is asked as <slug>[bot]"
    );
}

#[test]
fn an_account_answer_naming_someone_else_than_asked_is_refused() {
    // The bare slug mirror answers the bot mirror[bot]: the two are two
    // accounts, and one never stands for the other.
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-mirror.json"));
    failed(
        reads_identity::account_by_login(&mut host, "mirror"),
        Outcome::Unread(Unread::Inconsistent),
    );
    // A login given in another case still round trips: GitHub answers a
    // login in any case.
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-alice.json"));
    let account = reads_identity::account_by_login(&mut host, "ALICE").expect("the case folds");
    assert_eq!(account.login, "alice");
}

#[test]
fn an_organisation_is_no_account_and_a_login_github_never_gives_is_refused() {
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-tehas-app.json"));
    not_found(reads_identity::account_by_login(&mut host, "tehas-app"));
    for login in [
        "",
        "-",
        "--",
        "-a",
        "a-",
        "a--b",
        &"a".repeat(40),
        "no dots",
        "app/",
    ] {
        let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, recorded("login-alice.json"));
        invalid(reads_identity::account_by_login(&mut host, login));
        assert!(
            host.asked.is_empty(),
            "{login:?}: a request was still asked"
        );
    }
}

#[test]
fn an_account_answer_that_disagrees_with_itself_is_no_answer() {
    // The answer says User beside the bot's [bot]: no whole account reads so.
    let mut host = Fake::default().answering(
        ACCOUNT_BY_LOGIN,
        bytes(&json!({ "id": 933, "login": "mirror[bot]", "type": "User" })),
    );
    failed(
        reads_identity::account_by_login(&mut host, "mirror[bot]"),
        Outcome::Unread(Unread::Inconsistent),
    );
    let mut host = Fake::default().answering(
        ACCOUNT_BY_LOGIN,
        bytes(&json!({ "id": 0, "login": "alice", "type": "User" })),
    );
    failed(
        reads_identity::account_by_login(&mut host, "alice"),
        Outcome::Unread(Unread::Malformed),
    );
    let mut host = Fake::default().answering(ACCOUNT_BY_LOGIN, b"not json".to_vec());
    failed(
        reads_identity::account_by_login(&mut host, "alice"),
        Outcome::Unread(Unread::Malformed),
    );
}

// The assignee check.

#[test]
fn the_assignable_read_answers_true_where_the_check_answers() {
    let mut host = Fake::default()
        .answering(ACCOUNT_BY_ID, recorded("user-102.json"))
        .answering(ASSIGNEE, Vec::new());
    assert_eq!(reads_identity::assignable(&mut host, "102"), Ok(true));
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID, ASSIGNEE]);
    assert_eq!(host.args(1), &[("login".to_string(), "Bob".to_string())]);
}

#[test]
fn the_assignable_read_answers_false_where_the_check_finds_nothing_twice() {
    let mut host = Fake::default()
        .answering(ACCOUNT_BY_ID, recorded("user-102.json"))
        .pushing(ASSIGNEE, Err(Outcome::NotFound));
    assert_eq!(reads_identity::assignable(&mut host, "102"), Ok(false));
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID, ASSIGNEE, ACCOUNT_BY_ID],
        "the same login twice settles it false, with no fourth ask"
    );
}

#[test]
fn a_bot_and_an_organisation_are_never_assignees() {
    let mut host = Fake::default().answering(ACCOUNT_BY_ID, recorded("user-900.json"));
    assert_eq!(reads_identity::assignable(&mut host, "900"), Ok(false));
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID], "no check is asked");
    let mut host = Fake::default().answering(ACCOUNT_BY_ID, recorded("user-108.json"));
    assert_eq!(reads_identity::assignable(&mut host, "108"), Ok(false));
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID]);
}

#[test]
fn a_login_renamed_under_every_check_leaves_no_answer() {
    // Three passes, each a new login, each check finding nothing: the
    // read has not settled, and no answer is made up.
    let mut host = Fake::default();
    for name in ["Bob", "Bobb", "Bobbb"] {
        let renamed = {
            let mut renamed = json_of("user-102.json");
            renamed["login"] = json!(name);
            bytes(&renamed)
        };
        host = host.answering(ACCOUNT_BY_ID, renamed);
    }
    host = host.pushing(ASSIGNEE, Err(Outcome::NotFound));
    failed(
        reads_identity::assignable(&mut host, "102"),
        Outcome::Unread(Unread::Inconsistent),
    );
    assert_eq!(
        host.operations(),
        vec![
            ACCOUNT_BY_ID,
            ASSIGNEE,
            ACCOUNT_BY_ID,
            ASSIGNEE,
            ACCOUNT_BY_ID,
            ASSIGNEE,
        ]
    );
}

#[test]
fn a_failing_check_passes_on_and_a_broken_account_answer_refuses_the_check() {
    let mut host = Fake::default()
        .answering(ACCOUNT_BY_ID, recorded("user-102.json"))
        .pushing(ASSIGNEE, Err(Outcome::Forbidden));
    failed(
        reads_identity::assignable(&mut host, "102"),
        Outcome::Forbidden,
    );
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID, ASSIGNEE]);
    let mut host = Fake::default().answering(ACCOUNT_BY_ID, b"not json".to_vec());
    failed(
        reads_identity::assignable(&mut host, "102"),
        Outcome::Unread(Unread::Malformed),
    );
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID],
        "a broken account answer stops the read before the check"
    );
}
