//! The reads of the identity realm over GitHub's rest API: an account's
//! standing on the instance's repository (`standing`), the account a
//! login names (`account-by-login`), and whether an account may be
//! assigned on the repository (`assignable`). Each read names the
//! operations it asks by their names in the route table, never a path,
//! and hands them to an [`Ask`]: the export's handle in the component,
//! a fake keyed by operation name in the laws ([`crate::reads_rest::issue::Ask`],
//! the same rails the reads of one issue ride). The readers of the
//! answers are pure, and nothing here is made up: an answer that does
//! not parse is `Unread(Malformed)`, one that names another account than
//! the one asked is `Unread(Inconsistent)`, and what this component
//! cannot ask is the ports' `Refused(Unsupported)`, never a guess.
//!
//! The parity reference is the factory's GitHub port,
//! `console/github/src/port/identity.rs`: the whole object id rule for
//! an account number ([`id_of`]), the standing read of the account and
//! its permission beside it ([`standing`], [`standing_once`], the
//! factory's `standing` and `standing_once`), the word cap on a grant
//! word ([`word_cap`], the factory's `word_cap` and `read_grant`), the
//! account of a login held to the login asked ([`account_by_login`],
//! [`read_login`], [`rest_login`], the factory's `account_by_login`,
//! `read_login` and `rest_login`), and the assignee check under the
//! login the id has now ([`assignable`], [`login_of`], the factory's
//! `assignable` and `login_of`).
//!
//! A login GitHub never gives is `Refused(Invalid)`, with no request,
//! and an account number that is no whole GitHub id is
//! `Refused(Invalid)` before any request: the ports' words, held at
//! this seam. A bot is looked up by its whole login, `<slug>[bot]`, and
//! known by its id: the bare slug is another account's login, an
//! organisation's or a person's. Accounts are compared by id; a login
//! is a name to show and to vouch, folded to the world's lower case.

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::reads_graphql::{folded, Got};
use crate::reads_rest::issue::Ask;
use crate::routes;
use crate::routes::Call;

/// The account read of a numeric id.
pub const ACCOUNT_BY_ID: &str = "identity.user_by_id";

/// The account read of a login.
pub const ACCOUNT_BY_LOGIN: &str = "identity.user_by_login";

/// The frozen collaborator permission read of one arbitrary account on
/// the instance's repository: the code host's may-write reader still
/// asks this route, its login named by the component.
pub const PERMISSION: &str = "identity.permission";

/// The collaborator permission read of the very account whose
/// credential the call took, the standing read's own permission half
/// (tehas-plugin-github#238, standing with #244). The route's three
/// words are all the host's, so the call that asks it carries none.
pub const STANDING_PERMISSION: &str = "identity.standing_permission";

/// GitHub's check whether an account may be assigned on the instance's
/// repository.
pub const ASSIGNEE: &str = "identity.assignee_check";

/// The account read of the handle's own credential, the person's `me`
/// of tehas-app/tehas-plugin-github#296: the rest row of class person,
/// asked wordless, for the account GitHub gives the credential the call
/// took is no word a caller could name. A handle of a person asks it
/// where every other handle asks the stored query `Viewer`: no stored
/// query may ride a person's credential (tehas-app/tehas-factory#5228).
pub const ME_PERSON: &str = "identity.me";

/// The most assignee checks one assignable read turns, the factory's
/// bound: a login renamed between the reads is asked once more, and a
/// read that still has not settled at the bound is no answer.
const CHECK_MAX: usize = 3;

/// An unread answer as the ports' outcome.
fn unread(word: Unread) -> Outcome {
    Outcome::Unread(word)
}

/// The words of a call that asks by one word of the route's template:
/// the adapter's word and its value, nothing else; the host fills the
/// repository words and the credential.
fn word_call(name: &str, value: &str) -> Call {
    Call {
        arguments: vec![(name.to_string(), value.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The call of a route whose every word is the host's: no argument, no
/// query, nothing of the caller. The standing permission route is that
/// call's own: the taken login stands in the template for the host to
/// fill, and a caller value for it builds nothing (the `taken` arms of
/// [`crate::routes`], tehas-plugin-github#238).
fn host_call() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// GitHub's id in the ports' account id, or `Refused(Invalid)` for one
/// GitHub never gives (the factory's `id_of`,
/// `console/github/src/port/identity.rs`): a decimal of `u64`, never 0,
/// with no leading zero and no sign. The whole number rule is held
/// before any request, so no such word ever stands in a path.
pub fn id_of(word: &str) -> Result<u64, Outcome> {
    match word.parse::<u64>() {
        Ok(id) if id > 0 && !word.starts_with(['0', '+']) => Ok(id),
        _ => Err(Outcome::Refused(Refusal::Invalid)),
    }
}

/// The login REST is asked for (the factory's `rest_login`): a person's
/// or an organisation's login, or a bot's `<slug>[bot]`, whole; gh's
/// `app/<slug>` is that bot. Anything else is `Refused(Invalid)`, with
/// no request. The words are the mapping's own: a login is a base of
/// at most thirty-nine of the table's characters, [`check_value`] of the
/// `login` type, which carries the bot's `[bot]` on the base it caps.
///
/// [`check_value`]: routes::check_value
fn rest_login(given: &str) -> Result<String, Outcome> {
    let invalid = Outcome::Refused(Refusal::Invalid);
    if let Some(slug) = given.strip_prefix("app/") {
        let whole = format!("{slug}[bot]");
        return (!slug.is_empty() && routes::check_value("login", &whole).is_ok())
            .then_some(whole)
            .ok_or(invalid);
    }
    let bare = given.strip_suffix("[bot]").unwrap_or(given);
    (!bare.is_empty() && routes::check_value("login", given).is_ok())
        .then(|| given.to_string())
        .ok_or(invalid)
}

/// The one fold of a login, for every comparison here (the factory's
/// `folded`, `console/core/src/accounts.rs`): ASCII case folded, nothing
/// else. The bot's `[bot]` is kept: the bare slug and the bot are two
/// accounts, and a fold that merged their spellings would let one answer
/// for the other. What an account gives back is folded by
/// [`crate::reads_graphql::folded`] instead, which joins the spellings
/// the ports' account holds as one.
fn fold(login: &str) -> String {
    login.to_ascii_lowercase()
}

/// What an account read says of the account an id names (the factory's
/// `Holder`).
#[derive(Debug, PartialEq)]
pub enum Holder {
    /// A user, by the login it has now.
    User(String),
    Organisation,
    Bot,
}

/// The login of an account read, held to what the component can carry:
/// non-empty, and a login word of the mapping. The login is a key for
/// the next read alone and is never compared, so it is not vouched
/// beyond this: the permission answer is held to the id instead. A
/// login the host could never fill a path with is no answer.
fn account_login(v: &Value) -> Option<&str> {
    let login = v
        .get("login")
        .and_then(Value::as_str)
        .filter(|l| !l.is_empty())?;
    routes::check_value("login", login).is_ok().then_some(login)
}

/// The account read of `id` (the factory's `read_user`): the answer
/// must name the id asked, and carry a non-empty login and one of the
/// three types GitHub gives an account. An answer of another id is
/// `Unread(Inconsistent)`, the rest that do not read `Unread(Malformed)`.
pub fn read_user(body: &[u8], id: u64) -> Got<Holder> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let said = v
        .get("id")
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    if said != id {
        return Err(Unread::Inconsistent);
    }
    let login = account_login(&v).ok_or(Unread::Malformed)?;
    Ok(match v.get("type").and_then(Value::as_str) {
        Some("User") => Holder::User(login.to_string()),
        Some("Organization") => Holder::Organisation,
        Some("Bot") => Holder::Bot,
        _ => return Err(Unread::Malformed),
    })
}

/// The account answer of a login (the factory's `read_login`): what it
/// is, the login it gives and its id. An answer of another login is
/// `Unread(Inconsistent)`: the bare slug and the bot are two accounts,
/// and one must never stand for the other; and an answer whose `[bot]`
/// disagrees with its type is no whole account either.
fn read_login(body: &[u8], asked: &str) -> Got<(Holder, String, u64)> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let id = v
        .get("id")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)
        .ok_or(Unread::Malformed)?;
    let said = account_login(&v).ok_or(Unread::Malformed)?;
    if fold(said) != fold(asked) {
        return Err(Unread::Inconsistent);
    }
    let holder = match v.get("type").and_then(Value::as_str) {
        Some("User") => Holder::User(said.to_string()),
        Some("Organization") => Holder::Organisation,
        Some("Bot") => Holder::Bot,
        _ => return Err(Unread::Malformed),
    };
    let bot = said.ends_with("[bot]");
    if (holder == Holder::Bot) != bot {
        return Err(Unread::Inconsistent);
    }
    Ok((holder, said.to_string(), id))
}

/// The rank of a standing, least first: the world's order of the six
/// levels, so two readings can be held to the lower one.
fn rank(standing: wit_site::Standing) -> u8 {
    match standing {
        wit_site::Standing::None => 0,
        wit_site::Standing::Read => 1,
        wit_site::Standing::Triage => 2,
        wit_site::Standing::Write => 3,
        wit_site::Standing::Maintain => 4,
        wit_site::Standing::Admin => 5,
    }
}

/// The standing of the level with the lower rank: the world's `min`,
/// read from [`rank`].
fn lower(a: wit_site::Standing, b: wit_site::Standing) -> wit_site::Standing {
    if rank(a) <= rank(b) {
        a
    } else {
        b
    }
}

/// The highest base role a legacy word agrees with (the factory's
/// `word_cap`). GitHub's own answers fold the role into the word, so a
/// role above this cap disagrees with its word and is read at the cap:
/// the lower of the two readings. None for any other word than the
/// four: the role must not stand beside a word not understood. A
/// missing or null word caps nothing.
fn word_cap(word: &str) -> Option<wit_site::Standing> {
    match word {
        "admin" => Some(wit_site::Standing::Admin),
        "write" => Some(wit_site::Standing::Maintain),
        "read" => Some(wit_site::Standing::Triage),
        "none" => Some(wit_site::Standing::None),
        _ => None,
    }
}

/// The standing of the permission answer, held to `id` (the factory's
/// `read_permission` and `read_grant`, its rule of the dispatcher's
/// `may_write`): `role_name` first, the legacy `permission` word only
/// when `role_name` is missing or null.
///
/// A base role is its own rank, held to what the legacy word allows:
/// when the two disagree the lower reading wins, and a word not of the
/// four is no answer ([`word_cap`]). The legacy word is one of GitHub's
/// four, which folds maintain into `write` and triage into `read`, so
/// read alone it never answers `Maintain` or `Triage`. Other
/// `role_name`s, a custom role or an empty one, are never above `Read`,
/// since the dispatcher lets no such account write: it is `Read` when
/// the word shows any access, `None` when it says none, and no answer
/// without a word or with a word not of the four.
pub fn read_permission(body: &[u8], id: u64) -> Got<wit_site::Standing> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let said = v
        .pointer("/user/id")
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    if said != id {
        return Err(Unread::Inconsistent);
    }
    let standing = Ok;
    let word = v.get("permission").and_then(Value::as_str);
    let role = match v.get("role_name") {
        None | Some(Value::Null) => {
            return match word {
                Some("admin") => standing(wit_site::Standing::Admin),
                Some("write") => standing(wit_site::Standing::Write),
                Some("read") => standing(wit_site::Standing::Read),
                Some("none") => standing(wit_site::Standing::None),
                _ => Err(Unread::Malformed),
            }
        }
        Some(Value::String(role)) => role.as_str(),
        Some(_) => return Err(Unread::Malformed),
    };
    let role = match role {
        "admin" => wit_site::Standing::Admin,
        "maintain" => wit_site::Standing::Maintain,
        "write" => wit_site::Standing::Write,
        "triage" => wit_site::Standing::Triage,
        "read" => wit_site::Standing::Read,
        "none" => wit_site::Standing::None,
        _ => {
            return match word {
                Some("admin" | "write" | "read") => standing(wit_site::Standing::Read),
                Some("none") => standing(wit_site::Standing::None),
                _ => Err(Unread::Malformed),
            }
        }
    };
    let cap = match v.get("permission") {
        None | Some(Value::Null) => wit_site::Standing::Admin,
        Some(w) => word_cap(w.as_str().ok_or(Unread::Malformed)?).ok_or(Unread::Malformed)?,
    };
    standing(lower(role, cap))
}

/// The standing of the permission answer read for the marked search's
/// marker (tehas-app/tehas-plugin-github#196): [`read_permission`] of
/// the held id and the six defined roles, with one difference for a
/// role name the site does not define. The marker must not drop a
/// maintainer in silence: the old word `admin` or `write` beside a
/// custom role counts, the old word `read` leaves the standing not
/// known at all (`Malformed`, and the caller refuses its whole
/// search), and `none` holds the account to have no access; a custom
/// role with no old word, or a word not of the four, is no answer
/// either. `read_permission` itself stands untouched, the
/// dispatcher's cap and all.
pub fn read_permission_of_marker(body: &[u8], id: u64) -> Got<wit_site::Standing> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    // The id first, on every branch, as read_permission holds it: a
    // login that now belongs to another account refuses the search
    // (tehas-app/tehas-plugin-github#196).
    let said = v
        .pointer("/user/id")
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    if said != id {
        return Err(Unread::Inconsistent);
    }
    let role = match v.get("role_name") {
        None | Some(Value::Null) => return read_permission(body, id),
        Some(Value::String(role)) => role.as_str(),
        Some(_) => return Err(Unread::Malformed),
    };
    match role {
        "admin" | "maintain" | "write" | "triage" | "read" | "none" => read_permission(body, id),
        _ => match v.get("permission").and_then(Value::as_str) {
            Some("admin") | Some("write") => Ok(wit_site::Standing::Write),
            Some("none") => Ok(wit_site::Standing::None),
            _ => Err(Unread::Malformed),
        },
    }
}

/// What one pass of [`standing`] found (the factory's `Pass`).
enum Pass {
    /// The pass settled on an answer.
    Answer(Result<wit_site::Standing, Outcome>),
    /// The account was read, and the permission read under its login
    /// found nothing: GitHub's nothing under an answered account, which
    /// [`standing`] answers none at once, the pair never asked twice.
    Unfound,
}

/// One pass of [`standing`] (the factory's `standing_once`): the
/// account read, then the permission read of the same account under the
/// credential the call took. Its route gives the component no word to
/// name: the taken login is the call's own, and a caller value for it
/// builds nothing ([`host_call`]). An organisation holds no standing of
/// its own on a repository, and an App no collaborator permission: both
/// answer `Standing::None` from the account read alone, without the
/// permission read. The permission read finding nothing is `Unfound`:
/// standing answers it none, and the pair is never asked a second time.
fn standing_once<A: Ask>(host: &mut A, id: u64) -> Pass {
    let answer = match host.ask(ACCOUNT_BY_ID, word_call("id", &id.to_string())) {
        Ok(answer) => answer,
        Err(why) => return Pass::Answer(Err(why)),
    };
    match read_user(&answer.body, id) {
        Ok(Holder::User(_)) => {}
        Ok(Holder::Organisation) | Ok(Holder::Bot) => {
            return Pass::Answer(Ok(wit_site::Standing::None))
        }
        Err(word) => return Pass::Answer(Err(unread(word))),
    }
    match host.ask(STANDING_PERMISSION, host_call()) {
        Ok(answer) => Pass::Answer(read_permission(&answer.body, id).map_err(unread)),
        Err(Outcome::NotFound) => Pass::Unfound,
        Err(other) => Pass::Answer(Err(other)),
    }
}

/// The standing of the account `who` on the instance's repository, as
/// the factory's `standing`: the account read of the id, then the
/// permission read of that account under the credential the call took,
/// its login the host's own word, the answer's grant word read through
/// the cap. `NotFound` when no account has the id; an account with no
/// access answers `Standing::None` (on a public repository GitHub
/// answers every account `Read`), and so does the permission read that
/// finds nothing, at its first reading: the pair is asked once, never
/// a second time (the host holds its plan to one call), and GitHub's
/// nothing under an answered account is none, never a refusal. The
/// permission answer must name the id asked; an answer read as
/// `Unread(Inconsistent)` is made once more, then it stands.
pub fn standing<A: Ask>(host: &mut A, who: &str) -> Result<wit_site::Standing, Outcome> {
    let id = id_of(who)?;
    match standing_once(host, id) {
        Pass::Answer(Err(Outcome::Unread(Unread::Inconsistent))) => match standing_once(host, id) {
            Pass::Answer(answer) => answer,
            Pass::Unfound => Err(Outcome::Unread(Unread::Inconsistent)),
        },
        Pass::Answer(answer) => answer,
        Pass::Unfound => Ok(wit_site::Standing::None),
    }
}

/// The login the account of `id` has now, None for a bot or an
/// organisation, which hold no assignment (the factory's `login_of`).
fn login_of<A: Ask>(host: &mut A, id: u64) -> Result<Option<String>, Outcome> {
    let answer = host.ask(ACCOUNT_BY_ID, word_call("id", &id.to_string()))?;
    Ok(match read_user(&answer.body, id).map_err(unread)? {
        Holder::User(login) => Some(login),
        Holder::Bot | Holder::Organisation => None,
    })
}

/// Whether the account `who` may be assigned on the instance's
/// repository, as the factory's `assignable`: the account read of the
/// id, then GitHub's assignee check of the login it has now, `true`
/// when the check answers. A bot and an organisation are never
/// assignees, from the account read alone. A check that finds nothing
/// is read once more under the login the id has then: the same login is
/// `false`, another is asked once more, then `Unread(Inconsistent)`.
pub fn assignable<A: Ask>(host: &mut A, who: &str) -> Result<bool, Outcome> {
    let id = id_of(who)?;
    let mut last: Option<String> = None;
    for _ in 0..CHECK_MAX {
        let login = match login_of(host, id)? {
            Some(login) => login,
            None => return Ok(false),
        };
        if last.as_ref().is_some_and(|l| fold(l) == fold(&login)) {
            return Ok(false);
        }
        match host.ask(ASSIGNEE, word_call("login", &login)) {
            Ok(_) => return Ok(true),
            Err(Outcome::NotFound) => last = Some(login),
            Err(other) => return Err(other),
        }
    }
    Err(Outcome::Unread(Unread::Inconsistent))
}

/// The account of the login as it is given (the factory's
/// `account_by_login`, its `by_login`): REST's account of the login, a
/// bot by its whole `<slug>[bot]` (gh's `app/<slug>` is the same bot),
/// never by the bare slug, which is another account's login. The answer
/// is held to the login asked and read by its id; an answer naming
/// someone else than asked is `Unread(Inconsistent)`. An organisation
/// is no account here: `NotFound`, as for a login no account has. A
/// login GitHub never gives is `Refused(Invalid)`, with no request.
/// The account's login comes back in the world's form: folded, and a
/// bot without its `[bot]`.
pub fn account_by_login<A: Ask>(host: &mut A, login: &str) -> Result<wit_site::Account, Outcome> {
    let asked = rest_login(login)?;
    let answer = host.ask(ACCOUNT_BY_LOGIN, word_call("who", &asked))?;
    let (holder, said, id) = read_login(&answer.body, &asked).map_err(unread)?;
    let kind = match holder {
        Holder::User(_) => wit_out::AccountKind::Person,
        Holder::Bot => wit_out::AccountKind::Bot,
        Holder::Organisation => return Err(Outcome::NotFound),
    };
    Ok(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: folded(said.strip_suffix("[bot]").unwrap_or(&said)),
        id: Some(id.to_string()),
        kind,
    })
}

/// The account the handle's own credential is (the person's `me` of
/// tehas-app/tehas-plugin-github#296), read as strictly as the other
/// account reads are read: the whole id number, a non-empty login of
/// the mapping's word, one of the three types GitHub gives an account,
/// and a `[bot]` that agrees with its type. There is no asked account
/// to hold the answer to: what it does not read is `Unread(Malformed)`,
/// and a `[bot]` beside another type is `Unread(Inconsistent)`, as in
/// [`read_login`].
fn read_own(body: &[u8]) -> Got<(Holder, String, u64)> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let id = v
        .get("id")
        .and_then(Value::as_u64)
        .filter(|id| *id > 0)
        .ok_or(Unread::Malformed)?;
    let said = account_login(&v).ok_or(Unread::Malformed)?;
    let holder = match v.get("type").and_then(Value::as_str) {
        Some("User") => Holder::User(said.to_string()),
        Some("Organization") => Holder::Organisation,
        Some("Bot") => Holder::Bot,
        _ => return Err(Unread::Malformed),
    };
    let bot = said.ends_with("[bot]");
    if (holder == Holder::Bot) != bot {
        return Err(Unread::Inconsistent);
    }
    Ok((holder, said.to_string(), id))
}

/// The account of the person's own token, as [`account_by_login`] gives
/// an account: the one wordless read of [`ME_PERSON`], its answer read
/// by [`read_own`]; the world's login, folded, a bot without its
/// `[bot]`, and the kind the answer says. An organisation is no
/// account here: `NotFound`, as for the login read; a bot answers its
/// kind, for the read says whose the token is and nothing else.
pub fn me<A: Ask>(host: &mut A) -> Result<wit_site::Account, Outcome> {
    let answer = host.ask(ME_PERSON, host_call())?;
    let (holder, said, id) = read_own(&answer.body).map_err(unread)?;
    let kind = match holder {
        Holder::User(_) => wit_out::AccountKind::Person,
        Holder::Bot => wit_out::AccountKind::Bot,
        Holder::Organisation => return Err(Outcome::NotFound),
    };
    Ok(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        login: folded(said.strip_suffix("[bot]").unwrap_or(&said)),
        id: Some(id.to_string()),
        kind,
    })
}
