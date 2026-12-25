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

use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::credential;
use github_adapter::routes::Call;
use github_adapter::transport::{Answer, Error, Rule};
use tehas_ports::{At, Outcome, Passing, Pool, Refusal, Sent, Unread};

mod made;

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
        assert!(
            call.arguments.is_empty() && call.query.is_empty(),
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

/// GitHub answers the App's installations thirty to a page, with a
/// Link that names the next page where more stand: such a list is cut,
/// the ports' `Unread(Cut)`, never the first thirty told as all of
/// them; no row asks the next page, for the realm's rows take no query
/// key, and the installation of the project is not asked after.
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
    assert_eq!(
        host.operations(),
        vec![credential::APP, credential::BOT, credential::INSTALLATIONS],
        "a row was asked after a cut list"
    );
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
/// fails, the code is spent whatever stopped it, and the call answers the
/// site passing with `Maybe`.
#[test]
fn a_failed_person_read_says_the_code_may_be_spent() {
    for status in [502u16, 204, 401, 403, 404, 422, 429, 500] {
        let mut host = Fake::default()
            .giving(credential::EXCHANGE, whole())
            .giving(credential::PERSON, answer(status, "{}"));
        let got = credential::signed_in(&mut host).expect_err("the person read failed");
        assert_eq!(got, passing(Sent::Maybe), "{status}");
        assert_eq!(
            host.operations(),
            vec![credential::EXCHANGE, credential::PERSON],
            "{status}: both rows were asked"
        );
    }
}

/// So too where no answer of the person read came at all, whatever the host
/// says of that request alone, and where the exchange's own answer came and
/// cannot be read. An exchange that never left spent nothing.
#[test]
fn every_end_after_the_exchange_went_out_says_the_code_may_be_spent() {
    let gone = |why| {
        Some(Outcome::Unavailable {
            why,
            sent: Sent::Maybe,
        })
    };
    let failures = [
        (Error::Timeout(world::Sent::No), Passing::Timeout),
        (Error::Timeout(world::Sent::Maybe), Passing::Timeout),
        (Error::Unavailable(world::Sent::No), Passing::Unreachable),
        (Error::Refused(Rule::Budget), Passing::Server),
        (Error::RefusedAfterSend(Rule::Redirect), Passing::Server),
        (Error::TooLarge, Passing::Server),
        (Error::Cut, Passing::Server),
        (Error::Spent, Passing::Server),
    ];
    for (error, why) in failures {
        let end = end_of("signed_in", credential::PERSON, &Err(error));
        assert_eq!(end, gone(why), "{error:?}");
    }
    let replies = [
        answer(200, "no JSON"),
        answer(200, r#"{"error":7}"#),
        Err(Error::TooLarge),
        Err(Error::Timeout(world::Sent::Maybe)),
    ];
    for reply in replies {
        let why = match reply {
            Err(Error::Timeout(_)) => Passing::Timeout,
            _ => Passing::Server,
        };
        let end = end_of("signed_in", credential::EXCHANGE, &reply);
        assert_eq!(end, gone(why), "{reply:?}");
    }
    let unsent = Err(Error::Unavailable(world::Sent::No));
    assert_eq!(
        end_of("signed_in", credential::EXCHANGE, &unsent),
        Some(Outcome::Unavailable {
            why: Passing::Unreachable,
            sent: Sent::No,
        })
    );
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

/// Every question of the realm but the two of the sign-in, each as the call
/// that asks it, the row it asks, the pool of that row, and what the row's
/// failure says of what was sent. A row two calls ask stands twice.
const QUESTIONS: [(&str, &str, Pool, Sent); 8] = [
    ("mint", credential::INSTALLATION, Pool::Calls, Sent::No),
    ("mint", credential::TOKEN, Pool::Writes, Sent::Maybe),
    ("app", credential::APP, Pool::Calls, Sent::No),
    ("app", credential::BOT, Pool::Calls, Sent::No),
    ("app", credential::INSTALLATIONS, Pool::Calls, Sent::No),
    ("app", credential::INSTALLATION, Pool::Calls, Sent::No),
    ("is_group", credential::ACCOUNT, Pool::Calls, Sent::No),
    (
        "app_made",
        credential::CONVERSION,
        Pool::Writes,
        Sent::Maybe,
    ),
];

/// The end of `call` where `row` answers `reply` and every other row
/// answers whole, held to have stopped at that row.
fn end_of(call: &str, row: &str, reply: &Result<Answer, Error>) -> Option<Outcome> {
    let mut host = host_of_the_facts()
        .giving(credential::TOKEN, whole())
        .giving(credential::EXCHANGE, whole())
        .giving(credential::PERSON, whole())
        .only(row, reply.clone());
    let end = match call {
        "mint" => credential::mint(&mut host).err(),
        "app" => credential::app(&mut host).err(),
        "is_group" => credential::is_group(&mut host).err(),
        "signed_in" => credential::signed_in(&mut host).err(),
        "app_made" => credential::app_made(&mut host).err(),
        other => panic!("{other}: no call of the realm"),
    };
    assert_eq!(
        host.operations().last(),
        Some(&row),
        "{call}: a row was asked after {row} failed"
    );
    end
}

/// The made answers of `name` (`tests/made`), as the site's.
fn made(name: &str) -> Vec<Result<Answer, Error>> {
    made::answers(name)
        .into_iter()
        .map(|(status, headers, body)| {
            Ok(Answer {
                status,
                headers,
                body,
            })
        })
        .collect()
}

/// The hour's questions used up, on a made answer, a 403 and a 429 with
/// the time they come back: every question is told as that limit, on the
/// row's own pool and until that very time, never as a right the App
/// lacks.
#[test]
fn a_used_up_limit_is_told_with_the_time_it_ends_on_a_made_answer() {
    for reply in made("limit-until-the-reset") {
        for (call, row, pool, _) in QUESTIONS {
            assert_eq!(
                end_of(call, row, &reply),
                Some(Outcome::Spent {
                    pool,
                    until: At::new(1_797_786_000),
                }),
                "{call}, {row}: {reply:?}"
            );
        }
    }
}

/// A wait GitHub names while questions are left, on a made answer, ends
/// that many seconds after the answer's own date, not at the reset of
/// the hour, for every question.
#[test]
fn a_limit_that_names_a_wait_is_told_until_it_ends_on_a_made_answer() {
    // The made date, Sun, 20 Dec 2026 16:08:19 GMT, and its 60 seconds.
    let until = At::new(1_797_782_899 + 60);
    for reply in made("limit-until-the-wait-ends") {
        for (call, row, pool, _) in QUESTIONS {
            assert_eq!(
                end_of(call, row, &reply),
                Some(Outcome::Spent { pool, until }),
                "{call}, {row}: {reply:?}"
            );
        }
    }
}

/// A limit that names no time, on made answers, is the site passing,
/// with the row's own word of what was sent: no time is made up, and it
/// is still no right the App lacks. So reads a zero with no reset, a wait
/// with no date to count from, GitHub's words of a limit alone, and a
/// bare 429.
#[test]
fn a_limit_that_names_no_time_is_the_site_passing_on_a_made_answer() {
    let mut replies = vec![answer(429, "{}")];
    for name in [
        "limit-without-a-reset",
        "limit-wait-without-a-date",
        "limit-by-its-words-alone",
    ] {
        replies.extend(made(name));
    }
    for reply in &replies {
        for (call, row, _, sent) in QUESTIONS {
            assert_eq!(
                end_of(call, row, reply),
                Some(passing(sent)),
                "{call}, {row}: {reply:?}"
            );
        }
    }
}

/// A 403 of no limit is the denial it was, and a 422 is what it was
/// whatever its headers count: both `Forbidden`, but for the conversion,
/// whose 403 may have landed.
#[test]
fn a_403_of_no_limit_and_a_422_read_as_before() {
    let counted = |status, left: &str| {
        Ok(Answer {
            status,
            headers: vec![
                ("x-ratelimit-remaining".to_string(), left.to_string()),
                ("x-ratelimit-reset".to_string(), "1797786000".to_string()),
            ],
            body: b"{}".to_vec(),
        })
    };
    let plain = counted(403, "57");
    let content = counted(422, "0");
    for (call, row, _, sent) in QUESTIONS {
        let (denied, refused) = match row {
            credential::CONVERSION => (passing(sent), Outcome::Forbidden),
            _ => (Outcome::Forbidden, Outcome::Forbidden),
        };
        assert_eq!(end_of(call, row, &plain), Some(denied), "{call}, {row}");
        assert_eq!(end_of(call, row, &content), Some(refused), "{call}, {row}");
    }
}

/// The sign-in keeps its own rule under a limit too, on made answers:
/// whatever the answer of either row counts or names, the code may be
/// spent, and the end says so.
#[test]
fn a_limit_in_the_sign_in_still_says_the_code_may_be_spent_on_a_made_answer() {
    for name in [
        "limit-until-the-reset",
        "limit-until-the-wait-ends",
        "limit-without-a-reset",
        "limit-by-its-words-alone",
    ] {
        for reply in made(name) {
            for row in [credential::EXCHANGE, credential::PERSON] {
                assert_eq!(
                    end_of("signed_in", row, &reply),
                    Some(passing(Sent::Maybe)),
                    "{name}, {row}: {reply:?}"
                );
            }
        }
    }
}
