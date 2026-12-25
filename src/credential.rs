//! The credential realm (tehas-app/tehas-plugin-github#120): what the
//! five credential exports ask, and what each answer of each row reads
//! as. Each export asks its rows in order, by the operation names the
//! table holds under `credentials.`, with no argument and no body: the
//! host fills every value of every vetted row and takes what it needs
//! of every answer, so the component names the origin, the method and
//! the path template alone. What is left for the adapter is the
//! provider's knowledge, and it is held here and nowhere else: the
//! order of the rows, and the refusals each status carries.
//!
//! The module keeps no clock, no store and nothing to hide: no secret,
//! token or key of any kind is asked for, read or held, and no answer
//! needs one to be read. A read the App was not granted is the ports'
//! `Forbidden`, never an empty answer and never a missing one: a
//! silence where a refusal belongs lets a caller wait on a word that
//! will never come. The statuses of the rows read by the arms of the
//! table below, in the ports' named outcomes; the host's own errors
//! read by the one error table ([`crate::transport::failure`]), except
//! where a row's own arm names the answer: after the minting row was
//! asked a failure says the mint may have happened, and after the
//! exchange went out every end that is no refusal of its own says that
//! the code may be spent.
//!
//! A 403 or a 429 that says a limit is used up is no denial: it reads
//! by the one status table ([`crate::status::decode`]) as `Spent`, with
//! the time GitHub names. With no time in the answer it is the site
//! passing, since `Spent` has no word for an end that is not known. The
//! sign-in alone does not read so: `Spent` cannot say that the code
//! may be gone, and that is what its caller must hear.
//!
//! The rows, and what each answers:
//!
//! - the mint asks the installation of this instance's project, then
//!   the token of it: a missing installation is `NotFound`, a key the
//!   site will not take is `SignedOut`, a denial is `Forbidden`, and
//!   every other failure of the first row is the site passing with
//!   nothing sent; of the second, the same arms, and every other
//!   failure but a limit says the token may have been minted.
//! - the facts ask the App, its bot account, the list of installations
//!   and the installation: a 404 of the App is `NotFound`, a 404 of
//!   the installation answers the facts without this project, and a
//!   bot account that is the App's own login again is no bot account
//!   at all: the site knows no such account of its kind, and the
//!   facts are `NotFound`.
//! - the group question asks the account alone: the type word of the
//!   answer says whether it is an organisation and not a person; a
//!   site that knows no such account answers `NotFound`.
//! - the sign-in asks the exchange, then the person: a 200 that names
//!   the code's own refusal is `Forbidden`, any other refusal it
//!   names is the ports' `Refused(Unsupported)` while the code stands
//!   unspent, and every other end after the exchange went out, one of
//!   the person read too, is the site passing with the word that the
//!   code may have been spent.
//! - the making asks the conversion alone: 201 is the made App, a 404
//!   or a 422 is a code never taken or spent already, `Forbidden`,
//!   and every other answer but a limit says the conversion may have landed.
//!
//! The five exports of the world's credential interface call this
//! module (`src/adapter_export/identity.rs`): each export drives its
//! rows in order over an asker that names each row by its template
//! alone, through the component's one shell, and reads only the arms
//! above. The laws below are the realm's own caller, driving each read
//! over a fake of [`Ask`] as the other realms' laws drive their
//! readers, and the export laws hold the five exports to the rows
//! they send and the ends they give.

use serde_json::Value;
use tehas_ports::{Outcome, Passing, Pool, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::credential as wit_credential;
use crate::reads_rest;
use crate::routes::Call;
use crate::status;
use crate::transport::{self, Answer, Error};

/// The installation of this instance's project, the row that says the
/// App is here and holds what it was granted on it.
pub const INSTALLATION: &str = "credentials.installation";

/// The minted token of the installation: the call's one write, sent
/// after the installation has been read.
pub const TOKEN: &str = "credentials.token";

/// The App itself: its slug, and the permissions it holds.
pub const APP: &str = "credentials.app";

/// The bot account behind the App's login, the account that carries
/// its token.
pub const BOT: &str = "credentials.bot";

/// The accounts the App is installed on.
pub const INSTALLATIONS: &str = "credentials.installations";

/// The account behind the name the group question asks.
pub const ACCOUNT: &str = "credentials.is_group";

/// The exchange of a finished sign-in's code for a token. It goes
/// without a credential because the App's client id and secret, which
/// the host puts into its body, are what GitHub knows the asker by, and
/// the person has no token before it is answered.
pub const EXCHANGE: &str = "credentials.exchange";

/// The account the exchanged token belongs to.
pub const PERSON: &str = "credentials.person";

/// The conversion of a setup code into a new App. It goes without a
/// credential because the App whose key could sign it does not exist
/// before it is answered: the code is the whole proof.
pub const CONVERSION: &str = "credentials.manifest";

/// The word the exchange gives an answer whose code was never taken,
/// or was spent before this call: the code's own refusal, told from
/// every other refusal the answer may name.
const CODE_REFUSED: &str = "bad_verification_code";

/// The word the account's type holds for an organisation, the kind
/// that is a group and not a person.
const ORGANISATION: &str = "Organization";
/// The `target_type` word of an installation that belongs to an
/// enterprise: its account is then GitHub's enterprise object, named by
/// a slug and no login, and no account the list of logins holds.
const ENTERPRISE: &str = "Enterprise";

/// The asker of one row: the export names the operation and gives no
/// words of its own, and the host fills the row, sends it, and hands
/// back the answer as it came, or its own error. The export reads the
/// status itself; nothing between this trait and the row maps it.
pub trait Ask {
    /// Ask `operation` with no argument and no body, and answer as the
    /// site did, or with the host's error.
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answer, Error>;
}

/// The call of a credential row: no argument, no query, no variable,
/// no body. The host fills every value of every row; a word here would
/// be the component filling a row of its own, which the world refuses.
fn no_words() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// One row asked of `host`: its answer whole, or the host's own error
/// read by the one error table.
fn asked<A: Ask>(host: &mut A, operation: &str) -> Result<Answer, Outcome> {
    host.ask(operation, no_words())
        .map_err(|error| transport::failure(error).outcome)
}

/// The arms every read of the realm shares: None when the row answered
/// with its 2xx and the export walks on, the ports' outcome when it
/// failed. A limit that is used up is told as that ([`limit`]). A 401
/// is the credential the row asked with, refused; any other 403 and a
/// 422 are the denial, `Forbidden`, never an empty answer; a
/// 404 is the site knowing nothing there, where the row's own arm
/// makes an absence an answer; every other status is a site passing,
/// and `sent` says whether the row's effect may have happened.
fn failed(row: &Answer, pool: Pool, absent: bool, sent: Sent) -> Option<Outcome> {
    if let Some(limit) = limit(row, pool, sent) {
        return Some(limit);
    }
    match row.status {
        200..=299 => None,
        401 => Some(Outcome::SignedOut),
        403 | 422 => Some(Outcome::Forbidden),
        404 if absent => Some(Outcome::NotFound),
        _ => Some(Outcome::Unavailable {
            why: Passing::Server,
            sent,
        }),
    }
}

/// A 403 or a 429 that says a limit is used up, as the one status table
/// reads it: `Spent` until the time GitHub names, on the row's `pool`,
/// or the site passing where the answer names no time, with the row's
/// own `sent`. None for every other answer, a plain 403 among them.
fn limit(row: &Answer, pool: Pool, sent: Sent) -> Option<Outcome> {
    if !matches!(row.status, 403 | 429) {
        return None;
    }
    match status::decode(row.status, &row.headers, &row.body, pool)? {
        Outcome::Unavailable { why, .. } => Some(Outcome::Unavailable { why, sent }),
        spent @ Outcome::Spent { .. } => Some(spent),
        _ => None,
    }
}

/// A body read as the whole JSON text it must be: an answer that does
/// not parse is no answer at all, the ports' `Malformed`, never a
/// value made up for it.
fn read(body: &[u8]) -> Result<Value, Outcome> {
    serde_json::from_slice(body).map_err(|_| Outcome::Unread(Unread::Malformed))
}

/// The text member `name` of `answer`, which every answer of the
/// realm is read only through: a body without it, or with a word of
/// another kind there, is no answer, `Malformed`.
fn word(answer: &Value, name: &str) -> Result<String, Outcome> {
    answer
        .get(name)
        .and_then(text)
        .ok_or(Outcome::Unread(Unread::Malformed))
}

/// A value the answer holds as plain text, or nothing: the words the
/// realm reads are the site's own, and a value of another kind is no
/// word.
fn text(value: &Value) -> Option<String> {
    value.as_str().map(str::to_string)
}

/// A token of the App for this project alone: the installation of the
/// instance's project first, then the token of it, each asked with no
/// words of the component's own and read by the arms above. The token,
/// its scope, its project and the project's id come out of the
/// answers, which the host reads; the export gives back that nothing
/// refused. The mint's effect is the second row alone: a failure of
/// the first says nothing was minted, and a failure of the second
/// says a token may have been minted as the row was asked.
pub fn mint<A: Ask>(host: &mut A) -> Result<(), Outcome> {
    let row = asked(host, INSTALLATION)?;
    if let Some(outcome) = failed(&row, Pool::Calls, true, Sent::No) {
        return Err(outcome);
    }
    let row = asked(host, TOKEN)?;
    if let Some(outcome) = failed(&row, Pool::Writes, true, Sent::Maybe) {
        return Err(outcome);
    }
    Ok(())
}

/// What the site says of the App: its permissions with their levels,
/// the accounts it is installed on, and whether it is installed on
/// this instance's project. The App's own account is not read here:
/// the host reads it of the App's row for itself. The four rows are
/// asked in order and all four must answer; the first and the last
/// each hold one arm of their own: a 404 of the App is the site not
/// knowing it yet, and a 404 of the installation answers the facts
/// without this project, with nothing kept of it. A bot account whose
/// login is the App's own login again is no account of its kind, and
/// the whole facts are then what the site does not know: `NotFound`.
/// An installations list GitHub promises a next page of is
/// `Unread(Cut)`, never the first thirty told as all of them.
pub fn app<A: Ask>(host: &mut A) -> Result<wit_credential::AppFacts, Outcome> {
    let row = asked(host, APP)?;
    if let Some(outcome) = failed(&row, Pool::Calls, true, Sent::No) {
        return Err(outcome);
    }
    let body = read(&row.body)?;
    let slug = word(&body, "slug")?;
    let permissions = body
        .get("permissions")
        .and_then(Value::as_object)
        .ok_or(Outcome::Unread(Unread::Malformed))?;
    let mut grants = Vec::with_capacity(permissions.len());
    for (name, level) in permissions {
        grants.push((
            name.clone(),
            text(level).ok_or(Outcome::Unread(Unread::Malformed))?,
        ));
    }
    let row = asked(host, BOT)?;
    if let Some(outcome) = failed(&row, Pool::Calls, false, Sent::No) {
        return Err(outcome);
    }
    let bot = word(&read(&row.body)?, "login")?;
    if bot == slug {
        return Err(Outcome::NotFound);
    }
    let row = asked(host, INSTALLATIONS)?;
    if let Some(outcome) = failed(&row, Pool::Calls, false, Sent::No) {
        return Err(outcome);
    }
    // GitHub answers the App's installations thirty to a page: a Link
    // that promises a next page says the list is cut, which the ports
    // tell as `Unread(Cut)`. Its rows take no query key of their own,
    // so the next page is never asked here.
    if reads_rest::has_next(&row.headers) {
        return Err(Outcome::Unread(Unread::Cut));
    }
    let list = read(&row.body)?;
    let mut on = Vec::new();
    for held in list.as_array().ok_or(Outcome::Unread(Unread::Malformed))? {
        // One installation never holds the list. GitHub's description
        // gives its account as a user or organisation, named by its
        // login; as an enterprise, named by a slug and no login; or
        // null. An enterprise is no login and a null account names no
        // one: that entry alone is left out, and the list beside it
        // stands. An account object of another shape, naming nothing,
        // is no installation the site describes, and the list is then
        // no installation list: `Malformed`, the ports' word for it.
        let account = match held.get("account") {
            Some(Value::Null) => continue,
            Some(account @ Value::Object(_)) => account,
            _ => return Err(Outcome::Unread(Unread::Malformed)),
        };
        let enterprise = held.get("target_type").and_then(Value::as_str) == Some(ENTERPRISE)
            || (account.get("login").is_none()
                && account
                    .get("slug")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty()));
        if enterprise {
            continue;
        }
        let name = account
            .get("login")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or(Outcome::Unread(Unread::Malformed))?;
        on.push(name.to_string());
    }
    let row = asked(host, INSTALLATION)?;
    let here = match row.status {
        404 => false,
        _ => {
            if let Some(outcome) = failed(&row, Pool::Calls, false, Sent::No) {
                return Err(outcome);
            }
            true
        }
    };
    Ok(wit_credential::AppFacts { grants, on, here })
}

/// Whether the name the account row names is a group and not a person:
/// one read of the account, its type word the answer, the
/// organisation's word alone standing for a group. The site knowing no
/// such account is `NotFound`; a read it did not grant is `Forbidden`,
/// never the empty answer that would call an account of the site a
/// person, or a person a group.
pub fn is_group<A: Ask>(host: &mut A) -> Result<bool, Outcome> {
    let row = asked(host, ACCOUNT)?;
    if let Some(outcome) = failed(&row, Pool::Calls, true, Sent::No) {
        return Err(outcome);
    }
    let body = read(&row.body)?;
    match body.get("type").and_then(Value::as_str) {
        Some(kind) => Ok(kind == ORGANISATION),
        None => Err(Outcome::Unread(Unread::Malformed)),
    }
}

/// The person behind a finished sign-in, as far as the adapter takes
/// it: the exchange of the code first, then the account that token
/// belongs to. The exchange answers 200 and may still refuse: the
/// code's own word is the code never taken, `Forbidden`, and any
/// other word it names is a refusal of this exchange itself, refused
/// as unsupported while the code stands unspent. The call's word is of
/// the whole call: every other end after the exchange went out answers
/// `Maybe` ([`code_gone`]), one of the person read too, though that read
/// writes nothing, for the code was spent before it. Only an exchange
/// that never left answers as the host says it. The token and the
/// account come out of the answers, which the host reads; the code
/// itself never crosses this export.
pub fn signed_in<A: Ask>(host: &mut A) -> Result<(), Outcome> {
    let row = asked(host, EXCHANGE).map_err(|outcome| match outcome {
        // An answer came, and could not be read.
        Outcome::Unread(_) => code_gone(outcome),
        outcome => outcome,
    })?;
    // A used-up limit too: `Spent` would not say the code may be gone.
    if row.status != 200 {
        return Err(CODE_GONE);
    }
    let body = read(&row.body).map_err(code_gone)?;
    if let Some(error) = body.get("error").filter(|error| !error.is_null()) {
        let refused = text(error).ok_or(CODE_GONE)?;
        return Err(if refused == CODE_REFUSED {
            Outcome::Forbidden
        } else {
            Outcome::Refused(Refusal::Unsupported)
        });
    }
    let row = asked(host, PERSON).map_err(code_gone)?;
    if row.status != 200 {
        return Err(CODE_GONE);
    }
    Ok(())
}

/// The end of a sign-in whose exchange went out and whose answers are not
/// the ones awaited: the site passing, and the code maybe spent.
const CODE_GONE: Outcome = Outcome::Unavailable {
    why: Passing::Server,
    sent: Sent::Maybe,
};

/// A failure of the sign-in after its exchange went out, as [`CODE_GONE`]
/// with the failure's own word of why where it has one.
fn code_gone(outcome: Outcome) -> Outcome {
    match outcome {
        Outcome::Unavailable { why, .. } => Outcome::Unavailable {
            why,
            sent: Sent::Maybe,
        },
        _ => CODE_GONE,
    }
}

/// The long-lived credentials of a new App, once, for the setup code
/// that made it: the conversion alone, asked with no words of the
/// component's own and shown nothing. 201 is the App made; a 404 or a
/// 422 is a code never taken, or spent already, `Forbidden`; a limit
/// that is used up until a time GitHub names is told as that; every
/// other answer says the conversion may have landed, and the code is
/// spent whatever the call now says. The key, the client and the
/// account come out of the answer, which the host reads and empties:
/// nothing of it enters the component.
pub fn app_made<A: Ask>(host: &mut A) -> Result<(), Outcome> {
    let row = asked(host, CONVERSION)?;
    match row.status {
        201 => Ok(()),
        404 | 422 => Err(Outcome::Forbidden),
        _ => Err(
            limit(&row, Pool::Writes, Sent::Maybe).unwrap_or(Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::Maybe,
            }),
        ),
    }
}
