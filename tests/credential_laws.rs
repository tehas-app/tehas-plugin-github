//! The laws of the credential realm (`src/credential.rs`): each export
//! asks its rows in order by the table's names, with no argument and
//! no body, and reads each status arm of the provider's refusals. The
//! exports are driven over a fake of the realm's [`Ask`], keyed by
//! operation name like the other realms' laws key their fakes: it keeps
//! every ask it met, the words of the call it met it with, and answers
//! each row from its own queue, so each law names the exact sequence
//! asked and the exact outcome of each arm, second-try arms included.
//! The fake fails a law on any ask that carries an argument, a query
//! word, a variable or a body, on any ask of an unheld row, and on any
//! ask past its answers. A refusal must stop the read before the next
//! row: the laws assert the asked list stops at the refusing row.
//! Nothing here is a secret: no answer carries a token text, a key or
//! a client value in or out; each row answers with the statuses and
//! the few words the realm itself reads, and nothing beside them.

use std::collections::{BTreeMap, VecDeque};

use github_adapter::credential;
use github_adapter::routes::Call;
use github_adapter::transport::{Answer, Error};
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

/// One row asked of the fake: its operation, and the words of the call.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

/// The fake of the realm's asker: each operation answers from its own
/// queue in turn, the last answer again past it, and every ask is kept
/// with the words of the call it came with.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answer, Error>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `answer` next, after any it
    /// already holds for it.
    fn giving(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
        self
    }

    /// The fake with `operation` answering `answer` and nothing else:
    /// the law holds one row to one arm.
    fn only(mut self, operation: &str, answer: Result<Answer, Error>) -> Self {
        self.answers
            .insert(operation.to_string(), VecDeque::from(vec![answer]));
        self
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }
}

impl credential::Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answer, Error> {
        // The one word the export gives a row: the page of the App's
        // installations, its size and its number, the two keys that
        // route lists (tehas-app/tehas-plugin-github#314).
        let paged = operation == credential::INSTALLATIONS
            && call.query.len() == 2
            && call.query[0].0 == "per_page"
            && call.query[1].0 == "page"
            && call
                .query
                .iter()
                .all(|(_, v)| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()));
        assert!(
            call.arguments.is_empty() && (call.query.is_empty() || paged),
            "{operation}: the export gave a word of its own"
        );
        assert!(
            call.variables.is_empty() && call.body.is_none() && call.trigger.is_none(),
            "{operation}: the export filled a row of its own"
        );
        self.asked
            .push((operation.to_string(), call.arguments, call.query));
        let Some(queue) = self.answers.get_mut(operation) else {
            panic!("{operation}: asked with no answer held for it");
        };
        match queue.len() {
            0 => panic!("{operation}: asked past its answers"),
            1 => queue[0].clone(),
            _ => queue.pop_front().expect("a queued answer"),
        }
    }
}

/// The site's answer of one status with this body.
fn answer(status: u16, body: &str) -> Result<Answer, Error> {
    Ok(Answer {
        status,
        headers: Vec::new(),
        body: body.as_bytes().to_vec(),
    })
}

/// The whole answer of a row the realm only counts: a 200 whose body
/// the host reads whole and the export reads nothing of.
fn whole() -> Result<Answer, Error> {
    answer(200, "{}")
}

/// The site passing: the ports' unavailable answer of a server that
/// failed on its own side.
fn passing(sent: Sent) -> Outcome {
    Outcome::Unavailable {
        why: Passing::Server,
        sent,
    }
}

/// The whole mint over one arm of one of its rows: `first` answers the
/// installation and `token` the token, each held once.
fn mint_over(
    first: Result<Answer, Error>,
    token: Result<Answer, Error>,
) -> (Fake, Result<(), Outcome>) {
    let mut host = Fake::default()
        .giving(credential::INSTALLATION, first)
        .giving(credential::TOKEN, token);
    let got = credential::mint(&mut host);
    (host, got)
}

/// The mint, whole: both rows answer 200, in order, each with no
/// argument, no query word, no variable and no body.
#[test]
fn the_mint_asks_the_installation_then_the_token() {
    let (host, got) = mint_over(whole(), whole());
    assert_eq!(got, Ok(()));
    assert_eq!(
        host.operations(),
        vec![credential::INSTALLATION, credential::TOKEN],
        "the mint asks its two rows, in order"
    );
}

/// The mint's arms on the installation row: the site not knowing the
/// installation, the key it will not take, the two denial words, and
/// every other answer as the site passing with nothing of the call
/// sent. Each stops the read: the token row is never asked.
#[test]
fn each_arm_of_the_installation_row_reads_as_its_outcome() {
    let arms = [
        (404, Outcome::NotFound),
        (401, Outcome::SignedOut),
        (403, Outcome::Forbidden),
        (422, Outcome::Forbidden),
        (429, passing(Sent::No)),
        (500, passing(Sent::No)),
    ];
    for (status, want) in arms {
        let (host, got) = mint_over(answer(status, "{}"), whole());
        assert_eq!(got, Err(want.clone()), "{status}: the installation arm");
        assert_eq!(
            host.operations(),
            vec![credential::INSTALLATION],
            "{status}: the refusal stopped the read before the token row"
        );
    }
}

/// The mint's arms once the second row was asked: the same named
/// statuses, and every other answer as the site passing with the
/// token maybe minted, the call saying `Maybe` after the second try.
#[test]
fn each_arm_of_the_token_row_reads_as_its_outcome() {
    let arms = [
        (404, Outcome::NotFound),
        (401, Outcome::SignedOut),
        (403, Outcome::Forbidden),
        (422, Outcome::Forbidden),
        (429, passing(Sent::Maybe)),
        (500, passing(Sent::Maybe)),
    ];
    for (status, want) in arms {
        let (host, got) = mint_over(whole(), answer(status, "{}"));
        assert_eq!(got, Err(want.clone()), "{status}: the token arm");
        assert_eq!(
            host.operations(),
            vec![credential::INSTALLATION, credential::TOKEN],
            "{status}: the mint asked both of its rows"
        );
    }
}

/// The host of a whole site of the facts: an App of one slug and two
/// permissions, its bot account beside it, two installations, and the
/// installation of this project.
fn host_of_the_facts() -> Fake {
    Fake::default()
        .giving(
            credential::APP,
            answer(
                200,
                r#"{"slug":"tehas-bot","permissions":{"contents":"write","metadata":"read"}}"#,
            ),
        )
        .giving(
            credential::BOT,
            answer(200, r#"{"login":"tehas-bot[bot]"}"#),
        )
        .giving(
            credential::INSTALLATIONS,
            answer(
                200,
                r#"[{"account":{"login":"acme"}},{"account":{"login":"widgets"}}]"#,
            ),
        )
        .giving(credential::INSTALLATION, whole())
}

/// The facts, whole: the App, its bot account, the list of
/// installations and the installation, each with no argument and no
/// body, in that order; the permissions and levels, the accounts and
/// the stay all read out of the answers the host also read.
#[test]
fn the_facts_ask_their_four_rows_in_order() {
    let mut host = host_of_the_facts();
    let facts = credential::app(&mut host).expect("the facts of a whole site");
    assert_eq!(
        facts.grants,
        vec![
            ("contents".to_string(), "write".to_string()),
            ("metadata".to_string(), "read".to_string()),
        ],
        "the permissions and their levels, in the site's words"
    );
    assert_eq!(
        facts.on,
        vec!["acme".to_string(), "widgets".to_string()],
        "the accounts the App is installed on"
    );
    assert!(facts.here, "the App is installed on this project");
    assert_eq!(
        host.operations(),
        vec![
            credential::APP,
            credential::BOT,
            credential::INSTALLATIONS,
            credential::INSTALLATION,
        ],
        "the facts ask their four rows, in order"
    );
}

/// One installation as GitHub's published description gives it: its
/// `target_type` and its `account`, GitHub's simple user (a user or an
/// organisation, by its login), its enterprise object (a slug and no
/// login), or null.
fn installation(id: u64, target_type: &str, account: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "app_id": 1,
        "app_slug": "tehas-bot",
        "target_id": id,
        "target_type": target_type,
        "repository_selection": "selected",
        "account": account,
    })
}

/// GitHub's simple user of an organisation, by its login.
fn organisation(login: &str) -> serde_json::Value {
    serde_json::json!({ "login": login, "id": 7, "node_id": "O_kgDOA", "type": "Organization", "site_admin": false })
}

/// GitHub's enterprise object: named by its slug, with no login.
fn enterprise(slug: &str) -> serde_json::Value {
    serde_json::json!({
        "id": 9,
        "node_id": "E_kgDOA",
        "name": "Acme Corporation",
        "slug": slug,
        "html_url": format!("https://github.com/enterprises/{slug}"),
        "created_at": "2024-01-01T00:00:00Z",
        "updated_at": "2024-01-01T00:00:00Z",
        "avatar_url": "https://avatars.githubusercontent.com/b/9",
    })
}

/// An installation that belongs to an enterprise answers the account
/// by GitHub's enterprise object, a slug and no login: an enterprise
/// is no login, so its entry is left out and the list beside it stands,
/// never its slug told as an organisation of that login. An
/// installation whose account is null names no one and is left out
/// alike. An account of another shape, naming no loggable name, is no
/// installation the site describes, and the list is then no
/// installation list, `Malformed`.
#[test]
fn an_enterprise_or_a_null_installation_is_left_out_and_the_list_stands() {
    let list = serde_json::json!([
        installation(1, "Organization", organisation("acme")),
        installation(2, "Enterprise", enterprise("acme-corp")),
        installation(3, "Organization", serde_json::Value::Null),
        installation(4, "Organization", organisation("widgets")),
    ]);
    let mut host =
        host_of_the_facts().only(credential::INSTALLATIONS, answer(200, &list.to_string()));
    let facts = credential::app(&mut host)
        .expect("an enterprise and a null account among the installations");
    assert_eq!(
        facts.on,
        vec!["acme".to_string(), "widgets".to_string()],
        "the enterprise and the null account left out, the list whole"
    );
    let mut host = host_of_the_facts().only(
        credential::INSTALLATIONS,
        answer(
            200,
            r#"[{"account":{"login":"acme"}},{"account":{"type":"Team","name":"gone"}}]"#,
        ),
    );
    assert_eq!(
        credential::app(&mut host).err(),
        Some(Outcome::Unread(Unread::Malformed)),
        "an account naming nothing loggable is no installation"
    );
}

/// GitHub answers the App's installations a page at a time, with a
/// Link that names the next page where more stand: a list that still
/// names one past the ten pages one read walks is cut, the ports'
/// `Unread(Cut)`, never the pages read told as all of them, and the
/// installation of the project is not asked after.
#[test]
fn an_installations_list_with_a_next_page_is_cut() {
    let list: Vec<serde_json::Value> = (1..=30)
        .map(|n| installation(n, "Organization", organisation(&format!("org{n}"))))
        .collect();
    let mut host = host_of_the_facts().only(
        credential::INSTALLATIONS,
        Ok(Answer {
            status: 200,
            headers: vec![(
                "link".to_string(),
                "<https://api.github.com/app/installations?page=2>; rel=\"next\", \
                 <https://api.github.com/app/installations?page=2>; rel=\"last\""
                    .to_string(),
            )],
            body: serde_json::Value::Array(list).to_string().into_bytes(),
        }),
    );
    assert_eq!(
        credential::app(&mut host).err(),
        Some(Outcome::Unread(Unread::Cut)),
        "thirty installations of more were told as all of them"
    );
    let mut walked = vec![credential::APP, credential::BOT];
    walked.extend([credential::INSTALLATIONS; 10]);
    assert_eq!(
        host.operations(),
        walked,
        "a row was asked after a cut list"
    );
}

/// The App's installations are read past their first page
/// (tehas-app/tehas-plugin-github#314): each page asks a hundred by
/// `per_page` and `page`, and while the Link promises a next page the
/// read walks on, so an App installed for more accounts than one page
/// holds gets its facts whole, and the installation of the project is
/// asked after the last page.
#[test]
fn an_installations_list_past_its_first_page_is_read_whole() {
    let page = |from: u64, to: u64| -> serde_json::Value {
        serde_json::Value::Array(
            (from..=to)
                .map(|n| installation(n, "Organization", organisation(&format!("org{n}"))))
                .collect(),
        )
    };
    let mut host = Fake::default()
        .giving(
            credential::APP,
            answer(
                200,
                r#"{"slug":"tehas-bot","permissions":{"contents":"write","metadata":"read"}}"#,
            ),
        )
        .giving(
            credential::BOT,
            answer(200, r#"{"login":"tehas-bot[bot]"}"#),
        )
        .giving(
            credential::INSTALLATIONS,
            Ok(Answer {
                status: 200,
                headers: vec![(
                    "link".to_string(),
                    "<https://api.github.com/app/installations?per_page=100&page=2>; rel=\"next\", \
                     <https://api.github.com/app/installations?per_page=100&page=2>; rel=\"last\""
                        .to_string(),
                )],
                body: page(1, 100).to_string().into_bytes(),
            }),
        )
        .giving(
            credential::INSTALLATIONS,
            answer(200, &page(101, 101).to_string()),
        )
        .giving(credential::INSTALLATION, whole());
    let facts = credential::app(&mut host).expect("the facts of every installation");
    assert_eq!(facts.on.len(), 101, "both pages are read");
    assert_eq!(facts.on.last().map(String::as_str), Some("org101"));
    assert_eq!(
        host.operations(),
        vec![
            credential::APP,
            credential::BOT,
            credential::INSTALLATIONS,
            credential::INSTALLATIONS,
            credential::INSTALLATION,
        ]
    );
    let pages: Vec<&Vec<(String, String)>> = host
        .asked
        .iter()
        .filter(|(op, _, _)| op == credential::INSTALLATIONS)
        .map(|(_, _, query)| query)
        .collect();
    let want = |n: &str| {
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), n.to_string()),
        ]
    };
    assert_eq!(pages, [&want("1"), &want("2")]);
}

/// A 404 of the last row answers the facts without this project: the
/// other three rows still answered whole, and the facts keep them.
#[test]
fn a_missing_installation_answers_the_facts_without_the_project() {
    let mut host = host_of_the_facts().only(credential::INSTALLATION, answer(404, "{}"));
    let facts = credential::app(&mut host).expect("the facts without this project");
    assert!(
        !facts.here,
        "a 404 of the last row says the project is not there"
    );
    assert_eq!(facts.on, vec!["acme".to_string(), "widgets".to_string()]);
    assert_eq!(
        host.operations(),
        vec![
            credential::APP,
            credential::BOT,
            credential::INSTALLATIONS,
            credential::INSTALLATION,
        ],
        "the last row was still asked, and its 404 is the answer"
    );
}

/// A 404 of the first row is the site not knowing the App, as just
/// after it was made: `NotFound`, and no further row is asked.
#[test]
fn a_missing_app_is_not_found_before_any_further_ask() {
    let mut host = host_of_the_facts().only(credential::APP, answer(404, "{}"));
    let got = credential::app(&mut host).expect_err("the site does not know the App");
    assert_eq!(got, Outcome::NotFound);
    assert_eq!(
        host.operations(),
        vec![credential::APP],
        "the refusal stopped the read before any further ask"
    );
}

/// A bot account whose login is the App's own login again is no
/// account of its kind: the twice-same login is the site knowing no
/// such account, `NotFound`, and the two rows behind the bot are
/// never asked.
#[test]
fn the_twice_same_login_of_its_kind_is_not_found() {
    let mut host =
        host_of_the_facts().only(credential::BOT, answer(200, r#"{"login":"tehas-bot"}"#));
    let got = credential::app(&mut host).expect_err("the bot is the App itself");
    assert_eq!(got, Outcome::NotFound);
    assert_eq!(
        host.operations(),
        vec![credential::APP, credential::BOT],
        "the read stopped at the login that is the App's own"
    );
}

/// The group question, one row: the organisation's word is a group,
/// every other kind word a person, the one account read asked with no
/// words of the export's own.
#[test]
fn the_type_word_of_the_account_answers_the_question() {
    for (kind, group) in [("Organization", true), ("User", false), ("Bot", false)] {
        let mut host = Fake::default().giving(
            credential::ACCOUNT,
            answer(200, &format!(r#"{{"type":"{kind}"}}"#)),
        );
        let got = credential::is_group(&mut host).expect("the account answered");
        assert_eq!(got, group, "{kind}");
        assert_eq!(host.operations(), vec![credential::ACCOUNT]);
    }
}

/// The site knowing no such account is `NotFound`; a read the App was
/// not granted is `Forbidden`, never the empty answer that would call
/// an account the other kind; a body without the type word is no
/// answer at all.
#[test]
fn the_group_read_fails_closed_and_never_answers_empty() {
    let arms = [
        (answer(404, "{}"), Outcome::NotFound),
        (answer(403, "{}"), Outcome::Forbidden),
        (answer(422, "{}"), Outcome::Forbidden),
        (answer(500, "{}"), passing(Sent::No)),
        (
            answer(200, r#"{"login":"acme"}"#),
            Outcome::Unread(Unread::Malformed),
        ),
    ];
    for (reply, want) in arms {
        let mut host = Fake::default().only(credential::ACCOUNT, reply);
        let got = credential::is_group(&mut host).expect_err("no empty answer");
        assert_eq!(got, want);
        assert_eq!(host.operations(), vec![credential::ACCOUNT]);
    }
}

/// The exchange's own refusals, told before the person row: the code's
/// word is the code never taken, `Forbidden`, and any other refusal
/// the answer names is unsupported, the code left unspent. Neither
/// asks the person row.
#[test]
fn the_exchange_refusals_stop_the_sign_in_before_the_person() {
    let arms = [
        (r#"{"error":"bad_verification_code"}"#, Outcome::Forbidden),
        (
            r#"{"error":"bad_client_secret"}"#,
            Outcome::Refused(Refusal::Unsupported),
        ),
    ];
    for (body, want) in arms {
        let mut host = Fake::default()
            .giving(credential::EXCHANGE, answer(200, body))
            .giving(credential::PERSON, whole());
        let got = credential::signed_in(&mut host).expect_err("the exchange refused");
        assert_eq!(got, want, "{body}");
        assert_eq!(
            host.operations(),
            vec![credential::EXCHANGE],
            "{body}: the refusal stopped the read before the person row"
        );
    }
}

/// No 200 at all from the exchange says the code may have been spent,
/// whatever the status was: even a denial of it is the code at risk,
/// not the App refused, and the person row is never asked.
#[test]
fn no_200_from_the_exchange_may_have_spent_the_code() {
    for status in [401u16, 403, 404, 422, 429, 500] {
        let mut host = Fake::default()
            .giving(credential::EXCHANGE, answer(status, "{}"))
            .giving(credential::PERSON, whole());
        let got = credential::signed_in(&mut host).expect_err("the exchange passed");
        assert_eq!(got, passing(Sent::Maybe), "{status}");
        assert_eq!(
            host.operations(),
            vec![credential::EXCHANGE],
            "{status}: the person row was never asked"
        );
    }
}

/// A whole exchange is followed by the person read; when that read
/// fails, whatever stopped it says nothing further left: the code
/// stays spent and the call answers the site passing with `No`.
#[test]
fn a_failed_person_read_says_nothing_further_was_sent() {
    for status in [401u16, 403, 404, 422, 429, 500] {
        let mut host = Fake::default()
            .giving(credential::EXCHANGE, whole())
            .giving(credential::PERSON, answer(status, "{}"));
        let got = credential::signed_in(&mut host).expect_err("the person read failed");
        assert_eq!(got, passing(Sent::No), "{status}");
        assert_eq!(
            host.operations(),
            vec![credential::EXCHANGE, credential::PERSON],
            "{status}: both rows were asked"
        );
    }
}

/// The whole sign-in: the exchange answers 200 with no refusal, the
/// person read answers 200, and both rows were asked, in order, each
/// with no argument and no body.
#[test]
fn a_whole_sign_in_asks_both_of_its_rows() {
    let mut host = Fake::default()
        .giving(credential::EXCHANGE, whole())
        .giving(credential::PERSON, whole());
    credential::signed_in(&mut host).expect("the person came through");
    assert_eq!(
        host.operations(),
        vec![credential::EXCHANGE, credential::PERSON],
        "the sign-in asks the exchange, then the person"
    );
}

/// The making of a new App: the conversion answers 201 once, and the
/// call is the made App, the answer read by the host alone.
#[test]
fn the_conversion_makes_the_app_at_created() {
    let mut host = Fake::default().only(credential::CONVERSION, answer(201, "{}"));
    credential::app_made(&mut host).expect("the App was made");
    assert_eq!(host.operations(), vec![credential::CONVERSION]);
}

/// A code never taken, or spent already, is `Forbidden` at the
/// conversion: its 404 and its 422, and nothing else is asked.
#[test]
fn a_code_never_taken_is_forbidden_at_the_conversion() {
    for status in [404u16, 422] {
        let mut host = Fake::default().only(credential::CONVERSION, answer(status, "{}"));
        let got = credential::app_made(&mut host).expect_err("the code was refused");
        assert_eq!(got, Outcome::Forbidden, "{status}");
        assert_eq!(host.operations(), vec![credential::CONVERSION]);
    }
}

/// Any other answer of the conversion says the conversion may have
/// landed: the code is spent whatever the call now says, and the call
/// answers the site passing with `Maybe`.
#[test]
fn an_unread_conversion_may_have_landed() {
    for status in [401u16, 403, 429, 500] {
        let mut host = Fake::default().only(credential::CONVERSION, answer(status, "{}"));
        let got = credential::app_made(&mut host).expect_err("the conversion passed");
        assert_eq!(got, passing(Sent::Maybe), "{status}");
        assert_eq!(host.operations(), vec![credential::CONVERSION]);
    }
}
