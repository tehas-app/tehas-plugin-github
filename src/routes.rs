//! `routes.json`, the port mapping and the route table (#3326, part P2),
//! read into its typed shape, and the one request builder over it. The
//! file is the one owner (R1) of how the ports map onto the supplier, per
//! the spec's route format (10.1), versioned by its `"mapping"` number:
//! this module holds no second copy of a route, an origin or a pool, and
//! builds none in code. An operation the file does not list is
//! `Refused(Unsupported)`.
//!
//! The file is the plugin's own table: it began as the factory's bytes,
//! and departs from them where the plugin's table names its methods
//! (its `methods` map and the rest routes they send) and where the
//! repository `name` of every graphql route is an instance word beside
//! `owner`. The manifest test pins its sha256 and ties its origins to
//! the manifest's, and `tests/test_methods.py` holds its methods to the
//! host's schema and rules. This module reads its routes, and of the
//! `methods` map the most writes each method may make, which the export
//! gives the writer of each write call as its cap ([`writes_over`]); the
//! rest of the map is the host's to read. Each entry
//! names the words the spec uses: operation, kind, method, path
//! template, origin and pools, the typed value of every key, and the
//! `when` of a conditional write's second step.
//!
//! Every variable says who gives its value, by one word with one
//! meaning. `instance`: the host fills it from the instance, `owner`
//! and `repo` on a rest route, `owner` and `name` on a persisted one,
//! and the component never sends them. `argument`: a word of the port
//! call in flight: on a persisted route the host fills it from the call,
//! and on a rest read the component forwards the call's value of that
//! name to the host, as the file read's path is the caller's own.
//! `intent`:
//! the host fills it from what the call intends, the number or id a
//! write names what it writes to; the component gives the call's own
//! value under that name and the host holds the route to it. `adapter`:
//! the component names the value and the host holds it to its declared
//! type; a write under a root takes none unless the reach's `chosen`
//! names its route. A value the host gives is never also demanded
//! from a caller. The composites (`head`, the search string) are the
//! host's to build.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The mapping number of this file. A mapping is never edited in place:
/// a new one is a new number, and a component built for one runs only
/// under it (10.1).
pub const MAPPING: u32 = 1;

/// One origin of the mapping.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    pub id: String,
    pub host: String,
    pub credential: String,
}

/// What a route carries: the supplier's API family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Rest,
    Graphql,
    Sink,
}

/// The follow-up a conditional write answers: the operation it follows
/// and the status that refusal came with (10.1).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct When {
    pub after: String,
    pub status: u16,
}

/// One variable of a document, or one key of a rest call: its name, its
/// typed value, and where its value comes from. `instance` and `intent`
/// are words the host fills, from the instance and from what the call
/// intends; `argument` is a variable of the port call in flight, the
/// host filling a persisted one from its typed arguments and a rest
/// read carrying the call's value under that name; `adapter` is a value
/// the component names, which the host holds to its declared type. One
/// word, one meaning, on every kind of route.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variable {
    pub name: String,
    pub ty: String,
    pub source: String,
    /// The port call's word this variable takes, when it is not the
    /// variable's own name. The host reads it when it fills an
    /// `argument` word; nothing else reads it.
    #[serde(default)]
    pub from: Option<String>,
    /// The rows that turn the caller's words into the site's for this
    /// variable, in the table's order: each names a kind the caller's
    /// rule makes, by the word the call gives it, and the site's word
    /// it stands for. A word no row names leaves the route out of the
    /// call, as a value the call does not give does; a variable of no
    /// rows fills verbatim. The host reads them when it fills an
    /// `argument` word.
    #[serde(default)]
    pub words: Option<Vec<WordsRow>>,
}

/// One `words` row of a variable: the kind the caller's rule makes, in
/// its own word, and the site's word it stands for.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordsRow {
    pub kind: String,
    pub word: String,
}

/// One route of the mapping: the operation it answers, its kind, method
/// and path template, the origin it rides, the query keys it lists with
/// their types, the pools its budget draws on, and whose credential it
/// carries. A sink names what it accepts, the size it expects and the
/// caller's limit; a conditional write names its `when`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub operation: String,
    pub kind: Kind,
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    pub origin: String,
    #[serde(default)]
    pub keys: Vec<(String, String)>,
    pub pools: Vec<String>,
    pub credential: String,
    #[serde(default)]
    pub accept: Option<String>,
    #[serde(default)]
    pub expect_size: Option<String>,
    #[serde(default)]
    pub limit: Option<String>,
    #[serde(default)]
    pub when: Option<When>,
    #[serde(default)]
    pub variables: Vec<Variable>,
}

/// One entry of the `methods` map as the component reads it: the most
/// writes one call of the method may make, a conditional one counted.
/// The entry's credential, intent and operations belong to the host,
/// which reads them from the table itself; the plugin must not pretend
/// to read them, so this shape stands outside the rule of the known
/// keys and the law over the committed table holds every entry to the
/// four shared keys and no other.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Method {
    pub writes: u32,
}

/// The whole mapping.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub mapping: u32,
    pub origins: Vec<Origin>,
    pub routes: Vec<Route>,
    /// The `methods` map, by the shim's entry name.
    #[serde(default)]
    pub methods: BTreeMap<String, Method>,
}

impl Mapping {
    /// The route of one operation.
    pub fn route(&self, operation: &str) -> Option<&Route> {
        self.routes.iter().find(|r| r.operation == operation)
    }

    /// The most writes one call of `method` may make, by its entry of the
    /// `methods` map; None for a name the map does not hold.
    pub fn writes_of(&self, method: &str) -> Option<u32> {
        self.methods.get(method).map(|m| m.writes)
    }

    /// A query key of `operation` is listed, or refused before it reaches
    /// the supplier (10.1: an unlisted key is refused).
    pub fn check_query_key(&self, operation: &str, key: &str) -> Result<(), String> {
        let route = self
            .route(operation)
            .ok_or_else(|| format!("{operation} names no route of the mapping"))?;
        if route.keys.iter().any(|(k, _)| k == key) {
            Ok(())
        } else {
            Err(format!("the query key {key} is not listed for {operation}"))
        }
    }
}

/// The mapping of a text, as it reads: the JSON taken at its word. A
/// file that does not read as a mapping names why.
pub fn parse(text: &str) -> Result<Mapping, String> {
    serde_json::from_str(text).map_err(|e| format!("the mapping does not read: {e}"))
}

/// The mapping the component loads: the text read as a mapping and held
/// to its load laws. A mapping that does not keep them does not load,
/// and every operation then answers as not named, fail closed.
pub fn load(text: &str) -> Result<Mapping, String> {
    let mapping = parse(text)?;
    if !mapping.graphql_words_are_the_hosts() {
        return Err(
            "a graphql route does not keep its source words: owner and name are the \
             instance's, every other variable the port call's or the adapter's plain value"
                .to_string(),
        );
    }
    if !mapping.rest_words_are_the_adapters() {
        return Err(
            "a rest route does not keep its source words: owner, repo and the \
             project folder word name are the instance's, a write's item the \
             intent's, every other variable the adapter's; no rest route asks a \
             value of the caller, and the carried figure stands on the one remove \
             route of the carrier table alone"
                .to_string(),
        );
    }
    Ok(mapping)
}

// ----------------------------------------------------------- typed values

/// The typed value words, checked by their own rules (10.1's value
/// table): what a filled template may hold, and nothing looser.
pub fn check_value(ty: &str, value: &str) -> Result<(), String> {
    let bad = |what: &str| Err(format!("{value:?} is not a {ty}: {what}"));
    match ty {
        "number" => {
            if value.is_empty() || value.len() > 10 || !value.bytes().all(|b| b.is_ascii_digit()) {
                return bad("a number is a decimal of at most ten digits");
            }
            Ok(())
        }
        "bigid" => {
            if value.is_empty() || value.len() > 20 || !value.bytes().all(|b| b.is_ascii_digit()) {
                return bad("a bigid is a decimal of at most twenty digits");
            }
            Ok(())
        }
        "sha" => {
            if value.len() != 40
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return bad("a sha is forty lowercase hex bytes");
            }
            Ok(())
        }
        "ref" => {
            if value.is_empty()
                || value.len() > 255
                || value.contains("..")
                || value.starts_with('/')
                || value.ends_with('/')
                || value.contains("//")
                || value.ends_with(".lock")
                || value.contains(['~', '^', ':', '?', '*', '[', '\\'])
                || !value
                    .bytes()
                    .all(|b| !b.is_ascii_control() && b != b' ' && b != 0x7f)
            {
                return bad("a ref holds to git's rules and 255 bytes");
            }
            Ok(())
        }
        "tag" => {
            if value.is_empty()
                || value.len() > 255
                || value.contains('/')
                || value == "."
                || value == ".."
                || value.contains("..")
                || !value
                    .bytes()
                    .all(|b| !b.is_ascii_control() && b != b' ' && b != 0x7f)
            {
                return bad("a tag holds one path segment of git's rules and 255 bytes");
            }
            Ok(())
        }
        "filename" => {
            if value.is_empty()
                || value.len() > 255
                || value == "."
                || value == ".."
                || value.contains(['/', '?', '#', '%', '\\'])
                || !value.bytes().all(|b| (0x21..=0x7e).contains(&b))
            {
                return bad(
                    "a filename is one to two hundred fifty-five bytes of visible ASCII, no separator of an address, and never the lone dot nor its double",
                );
            }
            Ok(())
        }
        "label" => {
            if value.is_empty()
                || value.len() > 50
                || !value.bytes().all(|b| {
                    b.is_ascii_alphanumeric()
                        || matches!(b, b':' | b'-' | b'_' | b'.' | b'/' | b' ')
                })
            {
                return bad("a label is fifty bytes of the table's characters");
            }
            Ok(())
        }
        "login" => {
            // An account name of the site: letters and digits with single
            // hyphens between. A GitHub App's bot carries `[bot]` outside
            // the count. A managed user of an enterprise with Enterprise
            // Managed Users is named `<handle>_<shortcode>` on github.com,
            // the shortcode three to eight letters and digits, thirty-nine
            // with the underscore and shortcode (GitHub's docs, "Username
            // considerations for external authentication").
            let handle = |h: &str| {
                !h.is_empty()
                    && !h.starts_with('-')
                    && !h.ends_with('-')
                    && !h.contains("--")
                    && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            };
            let shaped = match value.strip_suffix("[bot]") {
                Some(bot) => bot.len() <= 39 && handle(bot),
                None => {
                    value.len() <= 39
                        && match value.split_once('_') {
                            None => handle(value),
                            Some((name, code)) => {
                                handle(name)
                                    && (3..=8).contains(&code.len())
                                    && code.bytes().all(|b| b.is_ascii_alphanumeric())
                            }
                        }
                }
            };
            if !shaped {
                return bad("a login is a supplier account name of at most thirty-nine");
            }
            Ok(())
        }
        "datetime" => {
            let b = value.as_bytes();
            let digit = |i: usize| b.get(i).is_some_and(|c| c.is_ascii_digit());
            let at = |i: usize, c: u8| b.get(i) == Some(&c);
            if b.len() != 20
                || !(digit(0) && digit(1) && digit(2) && digit(3))
                || !at(4, b'-')
                || !(digit(5) && digit(6))
                || !at(7, b'-')
                || !(digit(8) && digit(9))
                || !at(10, b'T')
                || !(digit(11) && digit(12))
                || !at(13, b':')
                || !(digit(14) && digit(15))
                || !at(16, b':')
                || !(digit(17) && digit(18))
                || !at(19, b'Z')
            {
                return bad("a datetime is RFC 3339 in UTC to the second");
            }
            Ok(())
        }
        "cursor" => {
            if value.is_empty()
                || value.len() > 256
                || !value.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'_' | b'-')
                })
            {
                return bad(
                    "a cursor is one to two hundred fifty-six of the page mark's characters",
                );
            }
            Ok(())
        }
        // The host reads the two words, lower case, and sends the truth.
        "bool" => match value {
            "true" | "false" => Ok(()),
            _ => bad("a bool is true or false"),
        },
        "head" => bad("head is the host's to build"),
        "search" => bad("the search composite with its closed qualifiers is the host's"),
        other => {
            let Some(rest) = other.strip_prefix("text(") else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            let Some(max) = rest.strip_suffix(')') else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            let Ok(max) = max.parse::<usize>() else {
                return Err(format!("{other} names no typed value of the mapping"));
            };
            if value.len() > max
                || value
                    .bytes()
                    .any(|b| b.is_ascii_control() || b == b'\0' || b == 0x7f)
            {
                return bad("text is at most its max bytes with no control byte");
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------- writes

/// One write of a call, as the cap counts it: the operation and whether
/// it is conditional (the follow-up of another write's refusal, which
/// the cap counts like any other write, 10.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub operation: String,
    pub conditional: bool,
}

impl Mapping {
    /// Whether `operation` is a write of the mapping: a route that draws
    /// on the `writes` pool. Which operations are writes, and which of
    /// them is conditional (its `when`), is the mapping's alone; no list
    /// of them is written in code.
    pub fn is_write(&self, operation: &str) -> bool {
        self.route(operation)
            .is_some_and(|r| r.pools.iter().any(|p| p == "writes"))
    }

    /// Whether every graphql route keeps the ruled source words: its
    /// `owner` and `name` are `instance` words the host fills from the
    /// instance; every other variable is an `argument` word the host
    /// fills from the port call in flight, or an `adapter` word the
    /// component names when it is a plain value (a scalar type or the
    /// document's search string, never a locator's name); nothing else
    /// is an instance word. false refuses
    /// the whole mapping at [`load`], fail closed: a route that hands the
    /// caller the repository, or that names a call's word as the
    /// instance's, is no mapping the host can fill.
    pub fn graphql_words_are_the_hosts(&self) -> bool {
        self.routes
            .iter()
            .filter(|r| r.kind == Kind::Graphql)
            .all(|r| {
                r.variables.iter().all(|v| match v.name.as_str() {
                    "owner" | "name" => v.source == "instance",
                    _ => match v.source.as_str() {
                        "argument" => true,
                        "adapter" => {
                            !LOCATORS.contains(&v.name.as_str())
                                && (scalar_word(&v.ty)
                                    || (text_word(&v.ty) && v.name == search_key()))
                        }
                        _ => false,
                    },
                })
            })
    }

    /// Whether every rest and sink route keeps the ruled source words:
    /// `owner`, `repo` and the project folder word `name` are `instance`
    /// words the host fills from the instance, `name` typed `filename` among
    /// them on the own-project fetch and commit archive routes
    /// [`PROJECT_FOLDER_ROUTES`] names and nowhere else the loader
    /// reaches (the credential rows
    /// spell their own instance `name` through [`CREDENTIAL_WORDS`], and
    /// the persisted routes keep theirs as the graphql law pins it): the
    /// folder word names the project the host serves and is never a
    /// caller's word, while a `name` the component names stays what the
    /// standing routes hold it to be, a label, a file or a ref, whose
    /// rows the ports' law keeps out of a manifest reach,
    /// `intent` is a write route's alone (what the call
    /// intends names what the write writes to), and every other variable
    /// is an `adapter` word the component names and the host holds to its
    /// type. A read may hold an `argument` word: the value the port call
    /// carries fills it, as the file read's path is the call's own word
    /// (the manager's approved row words it `argument`). A write holds
    /// none, and no locator's name is a caller's word: the caller of the
    /// port call gives none of a write's path, and a value the host
    /// gives is never also demanded from a caller. The one fifth word,
    /// `carried`, is admitted on a write route alone, and only as the
    /// single path variable of the one route the carrier table names by
    /// its single path row: its one variable, typed `number`, its name
    /// that variable's and never a locator's. A route asking the word
    /// elsewhere, a second carried variable, a carried value of another
    /// type or a carried word on a read refuses the whole mapping at
    /// [`load`], fail closed, the false answer of this check being the
    /// one gate there. Beside these rules the credential rows spell
    /// their own words through [`CREDENTIAL_WORDS`]: the instance word
    /// `name`, the `taken` figure and login a call took from its own
    /// earlier answer with the sign-in's code and callback and the
    /// setup code the host took at its own pages, and the `holder` pair
    /// of the writes the rows send, each pinned to its route, its
    /// name, its type and its position, and refused everywhere else.
    pub fn rest_words_are_the_adapters(&self) -> bool {
        self.routes
            .iter()
            .filter(|r| r.kind != Kind::Graphql)
            .all(|r| {
                let writes = r.method.as_deref().is_some_and(|m| m != "GET");
                // The word is no general licence: at most one variable
                // of a route may ask it, and only the route the single
                // path row of the carrier table names.
                let carried = r.variables.iter().filter(|v| v.source == "carried").count();
                carried <= 1
                    && r.variables.iter().all(|v| match v.source.as_str() {
                        "instance" => {
                            matches!(v.name.as_str(), "owner" | "repo")
                                // The project folder word is no general
                                // licence either: the instance fills it
                                // typed `filename` on the own-project fetch
                                // and commit archive routes alone, the
                                // credential rows spelling theirs
                                // through [`CREDENTIAL_WORDS`].
                                || (v.name == "name"
                                    && v.ty == "filename"
                                    && PROJECT_FOLDER_ROUTES.contains(&r.operation.as_str()))
                                || credential_word(r, v)
                        }
                        "intent" => writes,
                        "adapter" => true,
                        "argument" => {
                            (!writes && !LOCATORS.contains(&v.name.as_str()))
                                || credential_word(r, v)
                        }
                        "carried" => {
                            writes
                                && path_row(&r.operation).is_some_and(|row| {
                                    v.ty == "number"
                                        && v.name == row.position_name()
                                        && !LOCATORS.contains(&v.name.as_str())
                                })
                        }
                        // The credential rows' host words: the figure
                        // and the login a call took from its own
                        // earlier answer, with the codes and the
                        // callback the host took at its own pages,
                        // and the holder's client pair,
                        // which the host fills on a write alone (H19),
                        // each on its route and position alone. A
                        // taken word is the taken credential's own
                        // figure, so a route of the factory credential
                        // carries none: the load fails closed rather
                        // than let the host fill a taken word from the
                        // installation account (tehas-plugin-github#238).
                        // The one admitted exception, the manager's
                        // ruling of 2026-12-19 (tehas-app/tehas-factory
                        // #5243): the standing permission route alone
                        // may carry its taken word under the factory
                        // credential, and there only the word the pin
                        // table holds by route, name, type and position
                        // [`CREDENTIAL_WORDS`].
                        "taken" => {
                            credential_word(r, v)
                                && (r.credential != "factory"
                                    || r.operation == STANDING_PERMISSION_ROUTE)
                        }
                        "holder" => writes && credential_word(r, v),
                        _ => false,
                    })
            })
    }
}

/// The words that name a repository or an account: a persisted
/// variable of no other name may be the adapter's.
const LOCATORS: [&str; 7] = ["owner", "name", "repo", "org", "user", "account", "login"];

/// The routes whose whole answer is a file of the project the host
/// serves: the two own-project fetch routes of the attachment fetch
/// (tehas-app/tehas-plugin-github#144) and the store route of the
/// commit archive, whose path names the project the host serves and
/// no other (tehas-app/tehas-plugin-github#278, the manager's ruling).
/// Their folder word `name`, typed `filename`, is the third word the
/// instance fills; the loader admits it on these three alone, as the
/// carrier table names its one carried route. The kind is the file's,
/// not the tag's: a tag refuses a name that begins with a dot or ends
/// in `.lock`, which GitHub allows for a repository, and the file's
/// kind still refuses the lone dot, its double and a slash
/// (tehas-app/tehas-plugin-github#310).
const PROJECT_FOLDER_ROUTES: [&str; 3] = [
    "blueprints.repo_asset",
    "blueprints.repo_file",
    "code_host.commit_archive",
];

// ---------------------------------------------------------- the carriers
//
// The one table of the words a write may carry from a read of the same
// call. It stands here, beside the source words and the route word rule
// that admits `carried` alone on the one route its single path row
// names, because it is a table of who may give a write a value: a
// second copy of it in the writer would be a second owner of that
// knowledge (R1). The writer ([`crate::writes_rest`]) folds a carried
// word against the rows below; nothing else reads them.

/// Where a carrier row's word lands: the field of the write's body it
/// stands in, or the template variable of its path it fills. One row,
/// one position, one send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    /// The key of the write body's field the word stands in.
    Body(&'static str),
    /// The template variable of the write's path the word fills.
    Path(&'static str),
}

/// One carrier row, named by five things: the read whose answer gives
/// the word, the field of that answer the word stands in, the one write
/// the word may go to, the argument pair that names the items on each
/// side as [`crate::writes_rest::KEPT`] does (the read names its item
/// by `read_arg`, the write binds the item it itself acts on by
/// `write_arg`), and the position the word lands in. The fold of the
/// seam holds a send to the row: the reading must be the one the row
/// names, asked by its own argument and not by the item the write
/// binds, and no two readings the row names may answer one call two
/// different words.
pub struct Carrier {
    /// The read operation whose answer gives the word.
    pub read: &'static str,
    /// The field of that answer the word stands in.
    pub field: &'static str,
    /// The one write operation the word may go to.
    pub write: &'static str,
    /// The name of the read's one argument, naming its item.
    pub read_arg: &'static str,
    /// The name of the write's own argument, binding the item it acts
    /// on.
    pub write_arg: &'static str,
    /// Where the word lands.
    pub position: Position,
}

/// The carrier table: the login the account read answers goes into the
/// assignees list of the assignees post, the figure the issue read
/// answers its `id` by goes into the sub-issues post and into the
/// blocked-by post that begins a wait, and the same figure, read of the
/// blocking issue, goes into the path of the one remove of an issue's
/// waiting list. Every row names five things; the path rows number
/// exactly one, its write is that named remove, and no body row names
/// it (the laws in this module's tests hold the table to it).
pub const CARRIED: [Carrier; 4] = [
    Carrier {
        read: "identity.user_by_id",
        field: "login",
        write: "issues.assignees",
        read_arg: "id",
        write_arg: "no",
        position: Position::Body("assignees"),
    },
    Carrier {
        read: "issues.get",
        field: "id",
        write: "issues.sub_issues",
        read_arg: "number",
        write_arg: "no",
        position: Position::Body("sub_issue_id"),
    },
    Carrier {
        read: "issues.get",
        field: "id",
        write: "issues.wait",
        read_arg: "number",
        write_arg: "no",
        position: Position::Body("issue_id"),
    },
    Carrier {
        read: "issues.get",
        field: "id",
        write: "issues.unwait",
        read_arg: "number",
        write_arg: "no",
        position: Position::Path("issue_id"),
    },
];

impl Carrier {
    /// The name of the write's position: the body field or the path
    /// variable the row's word lands in.
    pub fn position_name(&self) -> &'static str {
        match self.position {
            Position::Body(key) => key,
            Position::Path(var) => var,
        }
    }
}

/// The field of the answer of a read of `operation` that a carrier
/// word stands in, by [`CARRIED`]: None where no row names the read.
/// Every row naming one read names one field (its own law).
pub fn read_field(operation: &str) -> Option<&'static str> {
    CARRIED
        .iter()
        .find(|c| c.read == operation)
        .map(|c| c.field)
}

/// The row that carries a word into the body field `key` of a write of
/// `write`: None where no row pairs the two.
pub fn body_row(write: &str, key: &str) -> Option<&'static Carrier> {
    CARRIED
        .iter()
        .find(|c| c.write == write && matches!(c.position, Position::Body(k) if k == key))
}

/// The row that carries a word into the path of a write of `write`:
/// None where no row does. The table law holds there is at most one
/// path row, and its route word rule admits the `carried` source on its
/// write alone.
pub fn path_row(write: &str) -> Option<&'static Carrier> {
    CARRIED
        .iter()
        .find(|c| c.write == write && matches!(c.position, Position::Path(_)))
}

// ------------------------------------------- the credential rows' own words
//
// The eight rows of the credential ports spell words the ruled rest
// words above do not admit: the instance word `name` naming the
// repository beside its owner, the figure and the login a call took
// from its own earlier answer (`taken`) — among them the sign-in's
// code and callback and the setup code, which the host took at its own
// pages and fills at the last trusted hop (tehas-plugin-github#254) —
// and the holder's client pair the host fills at the same hop
// (`holder`). They stand here, beside the
// carrier table and for the same reason (R1): the table is a second
// statement of what the manifest's rows already spell, and the law in
// `tests/app_setup_laws.rs` holds each entry to its row, so a word on
// another route, of another type, or of a position the row does not
// spell refuses the whole mapping at [`load`], fail closed.

/// The one route of the factory credential that may carry a taken
/// word: the standing permission read, and there only the word the
/// pin table [`CREDENTIAL_WORDS`] holds for it (tehas-app/tehas-factory
/// #5243; every other route keeps the rule of tehas-plugin-github#238).
const STANDING_PERMISSION_ROUTE: &str = "identity.standing_permission";

/// One word a credential row spells: the route it stands on, the
/// name, its type, its source word, and whether the route's template
/// holds it as a path segment (a word the row sends in its body
/// stands outside the template).
const CREDENTIAL_WORDS: [(&str, &str, &str, &str, bool); 11] = [
    (
        "credentials.installation",
        "name",
        "filename",
        "instance",
        true,
    ),
    ("credentials.token", "grant", "number", "taken", true),
    ("credentials.token", "name", "text(100)", "instance", false),
    ("credentials.bot", "bot", "login", "taken", true),
    // The standing read's own words: the instance pair under the row's
    // own name and the login of the account the caller named,
    // admitted on this route alone; the taken word stays refused on the
    // factory credential everywhere else (tehas-plugin-github#238, the
    // exception tehas-app/tehas-factory#5243). The taken login comes
    // from the host's own reading of the account row. The host compares
    // the id of both answers with the argument.
    (
        "identity.standing_permission",
        "name",
        "filename",
        "instance",
        true,
    ),
    (
        "identity.standing_permission",
        "account-login",
        "login",
        "taken",
        true,
    ),
    (
        "credentials.exchange",
        "client-id",
        "client",
        "holder",
        false,
    ),
    (
        "credentials.exchange",
        "client-secret",
        "client",
        "holder",
        false,
    ),
    // The sign-in's code and callback and the setup code, admitted as
    // taken words on their write alone: the host took each at its own
    // page and fills it at the last trusted hop, and the export of the
    // row asks the caller for nothing (tehas-plugin-github#254).
    ("credentials.exchange", "code", "code", "taken", false),
    ("credentials.exchange", "back", "link", "taken", false),
    ("credentials.manifest", "code", "code", "taken", true),
];

/// Whether the route and variable stand in [`CREDENTIAL_WORDS`]: the
/// row spells route, name, type and source whole, and the template
/// holds the word as a path segment exactly where the row does.
fn credential_word(route: &Route, v: &Variable) -> bool {
    let holds = route.path.as_deref().is_some_and(|p| {
        p.split('/')
            .any(|s| s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) == Some(v.name.as_str()))
    });
    CREDENTIAL_WORDS
        .iter()
        .any(|(op, name, ty, source, in_path)| {
            route.operation == *op
                && v.name == *name
                && v.ty == *ty
                && v.source == *source
                && holds == *in_path
        })
}

/// Whether `ty` names a plain value the adapter may name on a persisted
/// route: a number, a bigid, a truth, a datetime, a label or a page
/// cursor, or a list of one of them, each with a trailing `?` or not.
fn scalar_word(ty: &str) -> bool {
    let base = ty.strip_suffix('?').unwrap_or(ty);
    let base = match base.strip_prefix("list(").and_then(|b| b.strip_suffix(')')) {
        Some(inner) => inner.strip_suffix('?').unwrap_or(inner),
        None => base,
    };
    matches!(
        base,
        "number" | "bigid" | "bool" | "datetime" | "label" | "cursor"
    )
}

/// Whether `ty` is a text word: `text(N)`, N a positive integer with no
/// leading zero, with a trailing `?` or not. The adapter may name a
/// text on a persisted route alone as the document's search argument,
/// the search string it composes: [text_word] with [search_key].
fn text_word(ty: &str) -> bool {
    let base = ty.strip_suffix('?').unwrap_or(ty);
    match base.strip_prefix("text(").and_then(|t| t.strip_suffix(')')) {
        Some(n) => {
            !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && n.as_bytes()[0] != b'0'
        }
        None => false,
    }
}

/// The reach's search key, read from the manifest the component
/// compiles in: the one variable name of a persisted route whose
/// adapter word may hold text. The word is the manifest's, no word of
/// code: a manifest that names no key admits no text adapter word.
fn search_key() -> String {
    let m: serde_json::Value = serde_json::from_str(include_str!("../tehas-plugin.json"))
        .expect("the manifest reads as JSON");
    m["adapter"]["reach"]["search"]["key"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

/// Whether `writes` goes over a cap of `most`, where `is_write` names the
/// write operations, [`Mapping::is_write`] of the parsed mapping on every
/// call: a conditional second write is still a write the cap counts, and
/// a request of an operation that is not a write is refused however
/// roomy the cap. None when the call fits. The write set is a parameter
/// so the rule is proven for the mapping's shape without parsing the
/// file inside a proof.
///
/// The cap is the core's own rule (10.3), and this is the one place it
/// is decided: the writer of every write call
/// (`writes_rest::Writer::send_settled`) asks it before each write, with
/// the writes the call has made and the one it would make, against the
/// most writes the method's entry of the `methods` map names, and a
/// write that would go over is refused with nothing sent. Its Kani proof
/// holds the rule for every write of the mapping.
pub fn writes_over(is_write: impl Fn(&str) -> bool, most: u32, writes: &[Write]) -> Option<String> {
    for w in writes {
        if !is_write(&w.operation) {
            return Some(format!(
                "{} is not a write operation of the mapping",
                w.operation
            ));
        }
    }
    if writes.len() as u32 > most {
        return Some(format!("{} writes go over the cap of {most}", writes.len()));
    }
    None
}

/// The writes of the committed mapping, in its order, each with whether
/// it is conditional (its `when`): the one home of that list. The
/// labels' create and its conditional update, then the rest writes of
/// the issues, their comments, their labels, the pulls and the refs.
/// The stand-in
/// `a_write` of the proofs and the test
/// `the_writes_are_the_routes_on_the_writes_pool` both read it, so the
/// proof of the write cap holds for the writes the mapping has, and a
/// write added, removed or renamed turns the test red. The mapping stays
/// the only owner of the writes (R1): this list belongs to the test and
/// proof code alone, and no build of the component sees it or the code
/// that reads it.
#[cfg(any(test, kani))]
const WRITE_SET: [(&str, bool); 26] = [
    ("labels.create", false),
    ("labels.update", true),
    ("issues.create", false),
    ("issues.update", false),
    ("issues.comment", false),
    ("issues.assignees", false),
    ("issues.sub_issues", false),
    ("issues.wait", false),
    ("issues.unwait", false),
    ("comments.update", false),
    ("issue_labels.add", false),
    ("milestones.create", false),
    ("issue_labels.remove", false),
    ("milestones.update", false),
    ("pulls.create", false),
    ("pulls.update", false),
    ("pulls.merge", false),
    ("git.create_ref", false),
    ("git.blob", false),
    ("git.tree", false),
    ("git.commit", false),
    ("git.ref", false),
    ("git.ref.update", false),
    ("credentials.token", false),
    ("credentials.exchange", false),
    ("credentials.manifest", false),
];

/// The write methods the export calls, named once here: every call site
/// in `adapter_export` takes one of these words, and one law holds the
/// list against the `methods` map of the committed mapping, each name an
/// entry whose count of writes is one or more and every entry of writes
/// a name here. The three realms' entries answer under their own word:
/// `ticket-writes.*`, `blueprint-writes.*` and `code-host-writes.*`.
pub mod write_methods {
    /// `ticket_writes.apply`: the step of parts, one count.
    pub const TICKET_APPLY: &str = "ticket-writes.apply";
    /// `ticket_writes.mark`.
    pub const TICKET_MARK: &str = "ticket-writes.mark";
    /// `ticket_writes.unmark`.
    pub const TICKET_UNMARK: &str = "ticket-writes.unmark";
    /// `ticket_writes.ensure-mark`.
    pub const TICKET_ENSURE_MARK: &str = "ticket-writes.ensure_mark";
    /// `ticket_writes.prepare`: the held marks, made and coloured.
    pub const TICKET_PREPARE: &str = "ticket-writes.prepare";
    /// `ticket_writes.prepare-one`.
    pub const TICKET_PREPARE_ONE: &str = "ticket-writes.prepare_one";
    /// `ticket_writes.close`.
    pub const TICKET_CLOSE: &str = "ticket-writes.close";
    /// `ticket_writes.close-at`.
    pub const TICKET_CLOSE_AT: &str = "ticket-writes.close_at";
    /// `ticket_writes.note`.
    pub const TICKET_NOTE: &str = "ticket-writes.note";
    /// `ticket_writes.edit`.
    pub const TICKET_EDIT: &str = "ticket-writes.edit";
    /// `ticket_writes.set-kind`.
    pub const TICKET_SET_KIND: &str = "ticket-writes.set_kind";
    /// `ticket_writes.set-target`.
    pub const TICKET_SET_TARGET: &str = "ticket-writes.set_target";
    /// `ticket_writes.new-target`.
    pub const TICKET_NEW_TARGET: &str = "ticket-writes.new_target";
    /// `ticket_writes.file`.
    pub const TICKET_FILE: &str = "ticket-writes.file";
    /// `ticket_writes.assign`.
    pub const TICKET_ASSIGN: &str = "ticket-writes.assign";
    /// `ticket_writes.edit-target`.
    pub const TICKET_EDIT_TARGET: &str = "ticket-writes.edit_target";
    /// `ticket_writes.add-part`.
    pub const TICKET_ADD_PART: &str = "ticket-writes.add_part";
    /// `ticket_writes.wait-on`.
    pub const TICKET_WAIT_ON: &str = "ticket-writes.wait_on";
    /// `ticket_writes.stop-waiting`.
    pub const TICKET_STOP_WAITING: &str = "ticket-writes.stop_waiting";
    /// `blueprint_writes.open`.
    pub const BLUEPRINT_OPEN: &str = "blueprint-writes.open";
    /// `blueprint_writes.edit`.
    pub const BLUEPRINT_EDIT: &str = "blueprint-writes.edit";
    /// `blueprint_writes.comment`.
    pub const BLUEPRINT_COMMENT: &str = "blueprint-writes.comment";
    /// `blueprint_writes.edit-comment`.
    pub const BLUEPRINT_EDIT_COMMENT: &str = "blueprint-writes.edit_comment";
    /// `code_host_writes.open-change`.
    pub const CODE_HOST_OPEN_CHANGE: &str = "code-host-writes.open_change";
    /// `code_host_writes.mark-change`.
    pub const CODE_HOST_MARK_CHANGE: &str = "code-host-writes.mark_change";
    /// `code_host_writes.propose`: the files, the commit, the branch
    /// and the change, one count.
    pub const CODE_HOST_PROPOSE: &str = "code-host-writes.propose";
    /// `code_host_writes.unmark-change`.
    pub const CODE_HOST_UNMARK_CHANGE: &str = "code-host-writes.unmark_change";
    /// `code_host_writes.comment-change`.
    pub const CODE_HOST_COMMENT_CHANGE: &str = "code-host-writes.comment_change";
    /// `code_host_writes.edit-change`.
    pub const CODE_HOST_EDIT_CHANGE: &str = "code-host-writes.edit_change";
    /// `code_host_writes.close-change`.
    pub const CODE_HOST_CLOSE_CHANGE: &str = "code-host-writes.close_change";
    /// `code_host_writes.merge`.
    pub const CODE_HOST_MERGE: &str = "code-host-writes.merge";
    /// `code_host_writes.merge-as`.
    pub const CODE_HOST_MERGE_AS: &str = "code-host-writes.merge_as";
    /// `code_host_writes.tag`.
    pub const CODE_HOST_TAG: &str = "code-host-writes.tag";
}

/// The one list of [`write_methods`]: the write methods the export
/// calls, each name once. The law `the_write_methods_are_the_entries_of_writes`
/// in `tests/methods_laws.rs` holds it to the `methods` map both ways.
pub const WRITE_METHODS: [&str; 33] = [
    write_methods::TICKET_APPLY,
    write_methods::TICKET_MARK,
    write_methods::TICKET_UNMARK,
    write_methods::TICKET_ENSURE_MARK,
    write_methods::TICKET_PREPARE,
    write_methods::TICKET_PREPARE_ONE,
    write_methods::TICKET_CLOSE,
    write_methods::TICKET_CLOSE_AT,
    write_methods::TICKET_NOTE,
    write_methods::TICKET_EDIT,
    write_methods::TICKET_SET_KIND,
    write_methods::TICKET_SET_TARGET,
    write_methods::TICKET_NEW_TARGET,
    write_methods::TICKET_FILE,
    write_methods::TICKET_ASSIGN,
    write_methods::TICKET_EDIT_TARGET,
    write_methods::TICKET_ADD_PART,
    write_methods::TICKET_WAIT_ON,
    write_methods::TICKET_STOP_WAITING,
    write_methods::BLUEPRINT_OPEN,
    write_methods::BLUEPRINT_EDIT,
    write_methods::BLUEPRINT_COMMENT,
    write_methods::BLUEPRINT_EDIT_COMMENT,
    write_methods::CODE_HOST_OPEN_CHANGE,
    write_methods::CODE_HOST_MARK_CHANGE,
    write_methods::CODE_HOST_PROPOSE,
    write_methods::CODE_HOST_UNMARK_CHANGE,
    write_methods::CODE_HOST_COMMENT_CHANGE,
    write_methods::CODE_HOST_EDIT_CHANGE,
    write_methods::CODE_HOST_CLOSE_CHANGE,
    write_methods::CODE_HOST_MERGE,
    write_methods::CODE_HOST_MERGE_AS,
    write_methods::CODE_HOST_TAG,
];

// ------------------------------------------- the shell's one request builder

use crate::transport::Outbound;

/// The words of one call of the shell's builder: the caller's value of
/// each template variable that is not the host's, the query keys it asked
/// for with their values, the `adapter` variables of a graphql call (the
/// plain values the component names for its persisted operation: the
/// host fills every other variable), a write's payload, and the answer a
/// conditional write follows. The host fills its own words (`owner` and
/// `repo`, and every variable of a persisted route that is not the
/// adapter's), the credential and the ids of the call: none of them is
/// the caller's to give.
pub struct Call {
    pub arguments: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    pub variables: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub trigger: Option<(String, u16)>,
}

/// The call with no word of the caller's: the host fills every word its
/// route has.
pub fn no_words() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The call with the caller's `arguments` alone.
pub fn plain_call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        ..no_words()
    }
}

/// The word `name` of a list of pairs.
fn word<'a>(list: &'a [(String, String)], name: &str) -> Option<&'a str> {
    list.iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// The one request the shell makes for `operation` (the move, #3326), in
/// the world's [`Outbound`] (10.3): the route's origin id and method, its
/// path TEMPLATE as the mapping names it, the caller's value of each of
/// the template's variables that are not the host's, unencoded and in
/// template order, the listed query keys and nothing else, unencoded, the
/// corpus document of a graphql call with the caller's declared
/// variables, and the payload of a write. The host checks and encodes
/// each value, fills its own words and builds the address: no filled
/// path, no host name, no pool and no request id leave the core. An
/// operation the mapping does not name builds nothing; the ports'
/// `Refused(Unsupported)` stands.
pub fn request(m: &Mapping, operation: &str, call: &Call) -> Result<Outbound, String> {
    let route = m
        .route(operation)
        .ok_or_else(|| format!("{operation} names no route of the mapping"))?;
    if !m.origins.iter().any(|o| o.id == route.origin) {
        return Err(format!(
            "{operation} names an origin the mapping does not declare"
        ));
    }
    // A conditional write is its own operation only with the answer it
    // follows named (10.1); a plain one may claim no trigger.
    match (&route.when, &call.trigger) {
        (None, None) => {}
        (None, Some(_)) => {
            return Err(format!(
                "{operation} has no when: the trigger names an answer it does not follow"
            ))
        }
        (Some(w), None) => {
            return Err(format!(
                "{operation} follows the answer of {} with {}: name it",
                w.after, w.status
            ))
        }
        (Some(w), Some((after, status))) => {
            if *after != w.after || *status != w.status {
                return Err(format!(
                    "{operation} follows {}/{}, not {after}/{status}",
                    w.after, w.status
                ));
            }
        }
    }
    // The template goes as it is. Each of its variables is the host's or
    // the caller's: the host's are left to the host, and the caller gives
    // a value for each of the rest, in template order.
    let path = route
        .path
        .clone()
        .ok_or_else(|| format!("{operation} names no path template"))?;
    let mut args = Vec::new();
    for part in path.split('/') {
        let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) else {
            continue;
        };
        let var = route
            .variables
            .iter()
            .find(|v| v.name == name)
            .ok_or_else(|| format!("{{{name}}} in {operation}'s template names no variable"))?;
        // The host's words are left to the host, and a caller value
        // for one of them is refused below as a word of no template:
        // the instance words, and the credential rows' taken and
        // holder words, which the host fills at the last trusted hop.
        if matches!(var.source.as_str(), "instance" | "taken" | "holder") {
            continue;
        }
        let value = word(&call.arguments, name).ok_or_else(|| {
            format!("{name} is the caller's word and none was given for {operation}")
        })?;
        args.push((name.to_string(), value.to_string()));
    }
    // Every argument fills one of those variables: a word of the host's,
    // or one the template does not hold, never leaves the core.
    for (name, _) in &call.arguments {
        if !args.iter().any(|(k, _)| k == name) {
            return Err(format!(
                "{name} is no caller's variable of {operation}'s template"
            ));
        }
    }
    // The query: a key the route does not list never leaves the core.
    for (key, _) in &call.query {
        m.check_query_key(operation, key)?;
    }
    // The body: only a write carries its own; a graphql call names its
    // persisted operation and only the plain values the mapping declares
    // as the adapter's, never the document text, never a payload of its
    // own, and never an operation the corpus does not hold (10.10, the
    // factory's decision 196): the host holds the text and sends it, and
    // fills every other variable of the persisted operation from the
    // instance and the port call in flight, holding each adapter value to
    // its declared type. A graphql operation with no persisted entry of
    // the same name, byte and sha256, builds nothing here, before any
    // request. The mapping's source words are held once, at [`load`]: a
    // mapping that breaks them never loads, so no request of it is built
    // at all.
    let body = match route.kind {
        Kind::Graphql => {
            if call.body.is_some() {
                return Err(format!(
                    "{operation} is a graphql call: it carries no payload of its own"
                ));
            }
            let doc = crate::corpus::document(operation)
                .ok_or_else(|| format!("{operation} names no persisted operation of the corpus"))?;
            let mut variables = serde_json::Map::new();
            for (name, value) in &call.variables {
                let var = route
                    .variables
                    .iter()
                    .find(|v| &v.name == name)
                    .ok_or_else(|| format!("{name} is no variable of {operation}"))?;
                if var.source != "adapter" {
                    return Err(format!(
                        "{name} is no word of the adapter: the host fills {operation}'s variable {name}"
                    ));
                }
                check_value(&var.ty, value).map_err(|why| format!("{name}: {why}"))?;
                variables.insert(name.clone(), serde_json::Value::String(value.clone()));
            }
            Some(
                serde_json::json!({ "operation": doc.name, "variables": variables })
                    .to_string()
                    .into_bytes(),
            )
        }
        // A read sends no body; a write carries its payload when it has
        // one. What a write's payload means is the caller's and the
        // gate's, never this module's.
        _ => match (route.method.as_deref().unwrap_or("GET"), &call.body) {
            ("GET", Some(_)) => return Err(format!("{operation} is a read: it sends no body")),
            (_, body) => body.clone(),
        },
    };
    Ok(Outbound {
        origin: route.origin.clone(),
        method: route.method.clone().unwrap_or_else(|| "GET".into()),
        path,
        args,
        query: call.query.clone(),
        headers: Vec::new(),
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed mapping, as the component reads it.
    fn committed() -> Mapping {
        parse(include_str!("routes.json")).expect("the committed mapping reads")
    }

    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// A call of the caller's words alone.
    fn call(arguments: &[(&str, &str)], query: &[(&str, &str)]) -> Call {
        Call {
            arguments: pairs(arguments),
            query: pairs(query),
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }

    /// The request names the route by its template and gives the
    /// caller's value of each template variable beside it; the host
    /// fills its own words and builds the address, so no filled path
    /// ever leaves the core.
    #[test]
    fn a_request_names_the_template_and_its_args_never_a_filled_path() {
        let request = request(
            &committed(),
            "tickets.notes",
            &call(&[("number", "12")], &[("per_page", "100"), ("page", "2")]),
        )
        .expect("a request");
        assert_eq!(request.origin, "api");
        assert_eq!(request.method, "GET");
        assert_eq!(
            request.path,
            "/repos/{owner}/{repo}/issues/{number}/comments"
        );
        assert_eq!(request.args, pairs(&[("number", "12")]));
        assert_eq!(request.query, pairs(&[("per_page", "100"), ("page", "2")]));
        assert!(request.headers.is_empty());
        assert!(request.body.is_none());
    }

    /// A value crosses as the caller gave it: the host checks its type
    /// and encodes it as one segment, so the core neither encodes nor
    /// refuses a separator or a percent.
    #[test]
    fn a_value_crosses_unencoded() {
        let request = request(
            &committed(),
            "labels.update",
            &Call {
                arguments: pairs(&[("name", "area/ui 100%")]),
                query: Vec::new(),
                variables: Vec::new(),
                body: Some(b"{}".to_vec()),
                trigger: Some(("labels.create".to_string(), 422)),
            },
        )
        .expect("a request");
        assert_eq!(request.path, "/repos/{owner}/{repo}/labels/{name}");
        assert_eq!(request.args, pairs(&[("name", "area/ui 100%")]));
        assert_eq!(request.body.as_deref(), Some(&b"{}"[..]));
    }

    /// A write's words cross in template order, its intent's word among
    /// them: the host holds an intent variable to the call's own value
    /// and refuses another, so the core gives the value it was asked
    /// for and never chooses one. A write sends no trigger it does not
    /// follow.
    #[test]
    fn a_writes_words_cross_in_template_order_its_intent_among_them() {
        let m = committed();
        let removed = request(
            &m,
            "issue_labels.remove",
            &call(&[("name", "tehas:ready"), ("no", "7")], &[]),
        )
        .expect("a request");
        assert_eq!(removed.method, "DELETE");
        assert_eq!(
            removed.path,
            "/repos/{owner}/{repo}/issues/{no}/labels/{name}"
        );
        assert_eq!(removed.args, pairs(&[("no", "7"), ("name", "tehas:ready")]));
        let edited = request(
            &m,
            "comments.update",
            &Call {
                arguments: pairs(&[("id", "4021")]),
                query: Vec::new(),
                variables: Vec::new(),
                body: Some(b"{}".to_vec()),
                trigger: None,
            },
        )
        .expect("a request");
        assert_eq!(edited.method, "PATCH");
        assert_eq!(edited.path, "/repos/{owner}/{repo}/issues/comments/{id}");
        assert_eq!(edited.args, pairs(&[("id", "4021")]));
        let intent = m
            .route("comments.update")
            .and_then(|r| r.variables.iter().find(|v| v.name == "id"))
            .map(|v| v.source.as_str());
        assert_eq!(intent, Some("intent"));
        assert!(request(&m, "comments.update", &call(&[], &[])).is_err());
        assert!(request(
            &m,
            "issues.create",
            &Call {
                arguments: Vec::new(),
                query: Vec::new(),
                variables: Vec::new(),
                body: Some(b"{}".to_vec()),
                trigger: Some(("labels.create".to_string(), 422)),
            },
        )
        .is_err());
    }

    /// The four write routes the tickets share with the blueprints and
    /// the changes bind their issue as the shim's `no`, of the intent
    /// (tehas-app/tehas-factory#4684): the host fills it from the call's own value and
    /// refuses another. The core gives that value under `no`, so the
    /// filled path is the bytes the frozen template of `{number}` made;
    /// a word under the old name `number` builds nothing.
    #[test]
    fn the_shared_issue_writes_bind_no_of_the_intent() {
        let m = committed();
        let body = || Some(b"{}".to_vec());
        for (operation, template, extra) in [
            ("issues.update", "/repos/{owner}/{repo}/issues/{no}", None),
            (
                "issues.comment",
                "/repos/{owner}/{repo}/issues/{no}/comments",
                None,
            ),
            (
                "issue_labels.add",
                "/repos/{owner}/{repo}/issues/{no}/labels",
                None,
            ),
            (
                "issue_labels.remove",
                "/repos/{owner}/{repo}/issues/{no}/labels/{name}",
                Some(("name", "tehas:ready")),
            ),
        ] {
            let route = m.route(operation).expect(operation);
            let bound: Vec<(&str, &str, &str)> = route
                .variables
                .iter()
                .filter(|v| v.source == "intent")
                .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
                .collect();
            assert_eq!(bound, [("no", "number", "intent")], "{operation}");
            assert!(
                route.variables.iter().all(|v| v.name != "number"),
                "{operation}"
            );
            let given = |issue: (&str, &str)| Call {
                arguments: std::iter::once(issue)
                    .chain(extra)
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                query: Vec::new(),
                variables: Vec::new(),
                body: if operation == "issue_labels.remove" {
                    None
                } else {
                    body()
                },
                trigger: None,
            };
            let sent = request(&m, operation, &given(("no", "7"))).expect(operation);
            assert_eq!(sent.path, template, "{operation}");
            assert_eq!(
                sent.args.first(),
                Some(&("no".to_string(), "7".to_string()))
            );
            // Filled with the same number, the path is the frozen one's.
            let filled = sent.args.iter().fold(sent.path.clone(), |p, (k, v)| {
                p.replace(&format!("{{{k}}}"), v)
            });
            let frozen = template
                .replace("{no}", "7")
                .replace("{name}", "tehas:ready");
            assert_eq!(filled, frozen, "{operation}");
            assert!(
                request(&m, operation, &given(("number", "7"))).is_err(),
                "{operation}: the old word builds a request"
            );
        }
    }

    /// The words the host fills are never the caller's: an argument that
    /// names one builds nothing, and so does one that names no variable
    /// of the template.
    #[test]
    fn the_hosts_words_are_never_the_callers() {
        let m = committed();
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("owner", "o")], &[])
        )
        .is_err());
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("repo", "r")], &[])
        )
        .is_err());
        assert!(request(
            &m,
            "tickets.notes",
            &call(&[("number", "1"), ("other", "x")], &[])
        )
        .is_err());
    }

    /// A template variable of the caller's with no value builds nothing.
    #[test]
    fn a_missing_argument_builds_nothing() {
        assert!(request(&committed(), "tickets.notes", &call(&[], &[])).is_err());
    }

    /// The bound of the membership harness covers the write list: one
    /// more than the longer of its count and its longest name, so the
    /// count walk and every name comparison of `a_write` unwind in full
    /// within it. A write added, or a name lengthened, past the bound
    /// turns this test red before the solver says anything: raise the
    /// `kani::unwind` line above
    /// `the_write_cap_admits_the_listed_and_refuses_the_unlisted` to at
    /// least the number named in the refusal.
    #[test]
    fn the_write_bound_covers_the_write_list() {
        const PROOF_BOUND: usize = 27;
        let longest = WRITE_SET
            .iter()
            .map(|(name, _)| name.len())
            .max()
            .unwrap_or(0);
        let least = (WRITE_SET.len() + 1).max(longest + 1);
        assert!(
            least <= PROOF_BOUND,
            "the write list wants the membership harness bound at least {least}: change its kani::unwind line"
        );
    }

    /// The writes are the mapping's: the routes on the `writes` pool,
    /// the conditional one among them by its `when`, and nothing else.
    #[test]
    fn the_writes_are_the_routes_on_the_writes_pool() {
        let m = committed();
        let writes: Vec<(&str, bool)> = m
            .routes
            .iter()
            .filter(|r| m.is_write(&r.operation))
            .map(|r| (r.operation.as_str(), r.when.is_some()))
            .collect();
        assert_eq!(writes, WRITE_SET);
        let write = |operation: &str, conditional: bool| Write {
            operation: operation.into(),
            conditional,
        };
        let every: Vec<Write> = WRITE_SET
            .iter()
            .map(|(operation, conditional)| Write {
                operation: (*operation).into(),
                conditional: *conditional,
            })
            .collect();
        let most = WRITE_SET.len() as u32;
        assert_eq!(writes_over(|op| m.is_write(op), most, &every), None);
        assert!(writes_over(|op| m.is_write(op), most.saturating_sub(1), &every).is_some());
        // A write route is a rest route of a method other than GET, and
        // every such route is a write: the host takes a rest route's
        // class from its method (table.rs, `planned_of`), the mapping
        // from its pool, and the two agree.
        for r in m.routes.iter().filter(|r| r.kind == Kind::Rest) {
            let changes = r.method.as_deref().is_some_and(|x| x != "GET");
            assert_eq!(m.is_write(&r.operation), changes, "{}", r.operation);
        }
        assert!(writes_over(|op| m.is_write(op), 9, &[write("tickets.notes", false)]).is_some());
        assert!(writes_over(|op| m.is_write(op), 9, &[write("labels.delete", false)]).is_some());
    }

    /// A query key the route does not list never leaves the core.
    #[test]
    fn an_unlisted_query_key_never_leaves() {
        assert!(request(
            &committed(),
            "tickets.notes",
            &call(&[("number", "1")], &[("state", "open")])
        )
        .is_err());
    }

    // ------------------------------------------ the adapter's own words
    //
    // The table's adapter words all stand on rest and sink templates: a
    // caller's word of the template, which the host types and encodes.
    // The body of a persisted call reads the caller's declared
    // variables instead and holds each to its declared type, and the
    // table gives no persisted route an adapter word today. The load
    // laws admit one that is a plain value of a name that is no
    // locator's (`a_persisted_adapter_word_is_a_plain_value_alone`),
    // so these laws read a committed route file and stand its own
    // declaration beside a persisted read the corpus holds, and go
    // through the request entry. No route of the table is changed.

    /// The committed `AccountById` route file, as the registry carries
    /// it: one adapter word `id` of `bigid`. Its file is a rest read;
    /// it names no corpus operation.
    fn the_committed_bigid_declaration() -> Vec<Variable> {
        // The registry source carries the generator's placement word
        // `order`, which the committed table and the mapping reader do
        // not hold: a source file shown to the reader sheds it first.
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("registry/routes/AccountById.json"))
                .expect("the committed AccountById route file reads");
        value
            .as_object_mut()
            .expect("a route object")
            .remove("order");
        let file: Route = serde_json::from_value(value)
            .expect("the committed AccountById route file reads as a route");
        assert_eq!(file.operation, "AccountById");
        assert_eq!(file.kind, Kind::Rest);
        let declared: Vec<(&str, &str, &str)> = file
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
            .collect();
        assert_eq!(declared, [("id", "bigid", "adapter")], "the file's words");
        file.variables
    }

    /// The persisted read `Branch` of the table with the committed
    /// `id` beside its words: the adapter names it, the host fills
    /// the rest. The load laws admit the standing.
    fn branch_giving_the_committed_bigid() -> Mapping {
        let mut route = committed()
            .route("Branch")
            .expect("Branch stands in the table")
            .clone();
        route.variables.extend(the_committed_bigid_declaration());
        let m = Mapping {
            mapping: MAPPING,
            origins: committed().origins.clone(),
            routes: vec![route],
            methods: BTreeMap::new(),
        };
        assert!(
            m.graphql_words_are_the_hosts(),
            "a plain word of a name that is no locator's stands as the adapter's"
        );
        m
    }

    /// A call that names the adapter words of a graphql call.
    fn call_variables(variables: &[(&str, &str)]) -> Call {
        Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: pairs(variables),
            body: None,
            trigger: None,
        }
    }

    /// A declared adapter word of its declared type goes into the
    /// body: the body of the persisted call names the persisted
    /// operation and its variables hold that name with exactly that
    /// value, and nothing else. The committed `AccountById` itself is
    /// a rest read: its `id` crosses as a template word and the read
    /// sends no body.
    #[test]
    fn a_declared_adapter_value_enters_the_body_of_the_persisted_call() {
        let value = "12345678901234567890";
        let sent = request(
            &branch_giving_the_committed_bigid(),
            "Branch",
            &call_variables(&[("id", value)]),
        )
        .expect("a request");
        let body = sent.body.expect("a graphql call names its operation");
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).expect("the body reads as JSON"),
            serde_json::json!({ "operation": "Branch", "variables": { "id": value } }),
            "the persisted operation with that one variable, no more"
        );
        let rest =
            request(&committed(), "AccountById", &call(&[("id", value)], &[])).expect("a request");
        assert_eq!(rest.args, pairs(&[("id", value)]), "the template's word");
        assert!(rest.body.is_none(), "a read sends no body");
    }

    /// A variable the route does not declare is refused before the
    /// body is built, and the reason names it. The committed
    /// `AccountById`'s adapter word is among them: it names no
    /// variable of a persisted route, so a persisted call that gives
    /// it builds nothing.
    #[test]
    fn an_undeclared_variable_is_refused_and_named() {
        let m = committed();
        for name in ["nope", "id"] {
            let err = request(&m, "Branch", &call_variables(&[(name, "1")]))
                .expect_err("a name the route does not declare builds nothing");
            assert!(err.contains(name), "{err} does not name {name}");
            assert!(err.contains("Branch"), "{err} does not name the operation");
        }
    }

    /// A declared variable whose value the host fills is refused by
    /// name when the call gives it: on a persisted route, the
    /// instance words `owner` and `name` and the argument words of
    /// the port call in flight. A persisted route holds no intent
    /// word: the load laws admit one on a write alone, and the body
    /// belongs to a graphql call, so none reaches this branch.
    #[test]
    fn a_variable_the_host_fills_is_refused_by_name() {
        let m = committed();
        let route = m.route("Branch").expect("Branch stands in the table");
        let source = |name: &str| {
            route
                .variables
                .iter()
                .find(|v| v.name == name)
                .map(|v| v.source.as_str())
        };
        assert_eq!(source("owner"), Some("instance"));
        assert_eq!(source("ref"), Some("argument"));
        for name in ["owner", "name", "ref"] {
            let err = request(&m, "Branch", &call_variables(&[(name, "x")]))
                .expect_err("a word of the host builds nothing when the call gives it");
            assert!(err.contains(name), "{err} does not name {name}");
        }
    }

    /// A value that fails its declared type is refused: the body is
    /// never built with it, and the reason names the variable, cites
    /// the value and gives the declared type, as the two refusals
    /// beside it do.
    #[test]
    fn a_value_that_fails_its_declared_type_is_refused() {
        let err = request(
            &branch_giving_the_committed_bigid(),
            "Branch",
            &call_variables(&[("id", "0x10")]),
        )
        .expect_err("a value that fails its bigid builds nothing");
        assert!(err.starts_with("id: "), "{err} does not name the variable");
        assert!(err.contains("0x10"), "{err} does not cite the value");
        assert!(
            err.contains("bigid"),
            "{err} does not name the declared type"
        );
    }

    /// The login rule is the site's published shape of an account name,
    /// held at the one check every caller of a login reads through
    /// (`may-write` before its permission read, the repository read of
    /// `here_of`, the filed-by filter, the identity pages, the credential
    /// bot and the account read): letters and digits with single hyphens
    /// between, at most thirty-nine, the `[bot]` suffix of a GitHub App
    /// standing outside the count. An underscore stands in one shape
    /// alone: github.com names each managed user of an enterprise with
    /// Enterprise Managed Users `<handle>_<shortcode>`, the shortcode three
    /// to eight letters and digits, thirty-nine in all (GitHub's docs,
    /// "Username considerations for external authentication"; the setup
    /// user is `<shortcode>_admin`). This law once refused every
    /// underscore and called that the site's whole rule; the API answers
    /// those managed logins, and refusing them refused every member of
    /// such an enterprise before any request, so they stand here.
    #[test]
    fn a_login_holds_the_sites_published_shape() {
        for good in [
            "a",
            "Octocat",
            "octocat42",
            "a-bot",
            "a-b-c",
            "a1-2b",
            "octocat[bot]",
            "octo-bot[bot]",
            "renovate[bot]",
            // The managed users of an enterprise, and its setup user.
            "mona-cat_octo",
            "The-Octocat_acme1234",
            "octo_admin",
            "a_b1c",
            // The suffix stands outside the count: thirty-nine of the
            // name with it, and thirty-nine without it alike.
            "a".repeat(39).as_str(),
            ("a".repeat(39) + "[bot]").as_str(),
            // Thirty-nine with the underscore and the shortcode.
            ("a".repeat(34) + "_octo").as_str(),
        ] {
            assert_eq!(check_value("login", good), Ok(()), "{good:?} is a login");
        }
        for bad_word in [
            "",
            "-a",
            "a-",
            "a--b",
            "a b",
            "a.b",
            "a+b",
            "a/b",
            "a@b",
            "[bot]",
            &"a".repeat(40),
            &("a".repeat(40) + "[bot]"),
            // No managed user's shape: no handle or no shortcode, a
            // shortcode short of three or past eight, or of other
            // characters, two underscores, an edge hyphen on the handle,
            // past thirty-nine with the shortcode, or a bot's suffix.
            "_",
            "_octo",
            "octo_",
            "a_b",
            "snake_case_x",
            "a_bc",
            "a_abcdefghi",
            "a_oc-to",
            "a__octo",
            "mona_cat_octo",
            "-mona_octo",
            "mona-_octo",
            &("a".repeat(35) + "_octo"),
            "mona_octo[bot]",
        ] {
            assert!(
                check_value("login", bad_word).is_err(),
                "{bad_word:?} is no login of the site's published shape"
            );
        }
    }

    // ------------------------------------------- the reach of the manifest
    //
    // The manifest declares the reach: the roots the adapter opens, the
    // rows it reads, the one document it keeps, and the words that read
    // them. The table must fit inside it: every route is some root's,
    // the persisted endpoint, or an exact row, and a row equals its
    // route variable for variable. The reach keeps the ports' own laws,
    // read as the ports read them.

    /// The manifest, taken whole.
    fn manifest() -> serde_json::Value {
        serde_json::from_str(include_str!("../tehas-plugin.json"))
            .expect("the manifest reads as JSON")
    }

    /// The reach the manifest declares, read as the ports read it.
    fn reach() -> tehas_ports::Reach {
        let m = manifest();
        serde_json::from_value(m["adapter"]["reach"].clone())
            .expect("the manifest's reach reads as the ports read it")
    }

    /// Whether the manifest keeps the credential from `origin`.
    fn origin_holds_no_credential(origin: &str) -> bool {
        manifest()["origins"][origin]["credential"] == serde_json::Value::Bool(false)
    }

    /// The reach keeps every law the ports hold it to, whole.
    #[test]
    fn the_reach_in_the_manifest_keeps_the_ports_laws() {
        reach().check().expect("the reach keeps the ports' laws");
    }

    /// The instance pair a row names must take the shapes the host's
    /// projects really wear: an owner that begins with a digit and a
    /// name that holds a dot — a project `next.js` under an account
    /// `9tails`. A `word` begins with a letter and holds no dot, so a
    /// row typing either of the pair `word` fills nothing for such a
    /// project: the token mint and the standing permission read would
    /// answer nothing (tehas-app/tehas-plugin-github#97). Every row
    /// that names the pair fills when those two values stand in the
    /// call's project, the row's own declared kinds answering for
    /// themselves through the ports' fill.
    #[test]
    fn a_digit_owner_and_a_dotted_name_fill_every_row_that_names_them() {
        let m = manifest();
        let rows = m["adapter"]["reach"]["exact"]
            .as_array()
            .expect("the reach holds exact rows");
        let mut seen = 0;
        for row in rows {
            let names_the_pair = row["path"]
                .as_str()
                .is_some_and(|p| p.contains("{owner}") && p.contains("{name}"))
                && row["vars"]["owner"]["source"] == "instance"
                && row["vars"]["name"]["source"] == "instance";
            if !names_the_pair {
                continue;
            }
            seen += 1;
            let reach: tehas_ports::Reach = serde_json::from_value(serde_json::json!({
                "roots": [],
                "exact": [{
                    "origin": row["origin"],
                    "method": row["method"],
                    "path": "/{owner}/{name}",
                    "vars": {
                        "owner": row["vars"]["owner"],
                        "name": row["vars"]["name"],
                    },
                    "keys": {},
                    "credential": "none",
                    "methods": ["identity.me"],
                }],
            }))
            .expect("the probe row reads as the ports read it");
            let v = tehas_ports::reach::edge::Values {
                project: "9tails/next.js".to_string(),
                scope: None,
                code: None,
                back: None,
                name: None,
                client: None,
            };
            let built = reach.exact[0]
                .render(&reach, &v, &tehas_ports::reach::edge::Taken::default())
                .expect("a digit owner and a dotted name fill the row's own words");
            assert_eq!(
                built.path, "/9tails/next.js",
                "the pair fills the parts the row names them in"
            );
        }
        assert!(seen >= 4, "too few rows name the instance pair: {seen}");
    }

    /// Every route stands in the reach: a rest or sink route fits a root,
    /// or equals an exact row, or rides an origin the manifest keeps the
    /// credential from; every graphql route is the persisted endpoint.
    /// No route of the table stands outside the reach, and none is a
    /// root's and a row's by accident of a missing barred word.
    #[test]
    fn every_route_stands_in_the_reach() {
        let m = committed();
        let r = reach();
        for route in &m.routes {
            assert!(
                route.path.is_some() || route.kind == Kind::Graphql,
                "{} names no path",
                route.operation
            );
            let path = route.path.clone().unwrap_or_default();
            if route.kind == Kind::Graphql {
                let p = r.persisted.as_ref().expect("the reach persists");
                assert_eq!(p.origin, route.origin, "{}", route.operation);
                assert_eq!(p.path, path, "{}", route.operation);
                continue;
            }
            let method = route.method.as_deref().unwrap_or("GET");
            // A row is the route's when origin, method and path are one
            // and the same: the reach's row is then the table's route,
            // held variable for variable by the law below.
            if r.exact
                .iter()
                .any(|row| row.origin == route.origin && row.method == method && row.path == path)
            {
                continue;
            }
            // A root is the route's when the root's segments open it:
            // each literal segment equal, each of the root's variables a
            // whole one. Past the root no segment is the root's first
            // literal, a barred word or a percent escape.
            let given: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
            let mut fitted = false;
            for root in &r.roots {
                if root.origin != route.origin {
                    continue;
                }
                let template: Vec<&str> = root.path.split('/').filter(|s| !s.is_empty()).collect();
                if given.len() < template.len()
                    || !template.iter().zip(&given).all(|(t, g)| {
                        if t.starts_with('{') {
                            !g.is_empty()
                        } else {
                            t == g
                        }
                    })
                {
                    continue;
                }
                fitted = true;
                for g in &given[template.len()..] {
                    assert!(
                        !g.contains('%'),
                        "{}: {} carries a percent escape",
                        route.operation,
                        g
                    );
                    assert!(
                        !root.barred.iter().any(|w| w.eq_ignore_ascii_case(g)),
                        "{}: {} is a barred word of the root",
                        route.operation,
                        g
                    );
                    assert!(
                        !g.eq_ignore_ascii_case(template[0]),
                        "{}: {} is the root's own first word",
                        route.operation,
                        g
                    );
                }
            }
            assert!(
                fitted || (route.kind == Kind::Sink && origin_holds_no_credential(&route.origin)),
                "{} fits no root, no row and no credential-free origin",
                route.operation
            );
        }
    }

    /// Each exact row of the reach has its route in the table, equal in
    /// origin, method, path, every variable's name, type and source, the
    /// keys it takes, and the credential it carries. No row lies idle,
    /// and no rest route of another path claims a row's shape.
    #[test]
    fn the_exact_rows_and_their_routes_are_equal() {
        let m = committed();
        let r = reach();
        // The operations of each entry of the table's methods map: a row
        // pairs with the route its own methods name, so the standing
        // rows bind to their own routes and every other row to its own
        // (the ruling of 2026-12-19 on tehas-app/tehas-factory#5243);
        // a row whose path no entry names keeps the table's route of
        // that path, the credential rows pairing in
        // `tests/app_setup_laws.rs`. The route of the pair must carry
        // the row's own credential: the ports' side-by-side law lets two
        // rows stand on one origin, method and path under different
        // credentials (the two rows of `/user` of
        // tehas-app/tehas-plugin-github#296), and a fallback that
        // crossed credentials would pair a row with the other credential's
        // route on the word of its path alone.
        let entries: Vec<(String, Vec<String>)> =
            serde_json::from_str::<serde_json::Value>(include_str!("routes.json"))
                .expect("the table reads")["methods"]
                .as_object()
                .expect("the methods map")
                .iter()
                .map(|(name, entry)| {
                    (
                        name.clone(),
                        entry["operations"]
                            .as_array()
                            .map(|ops| {
                                ops.iter()
                                    .map(|o| o.as_str().expect("an operation word").to_string())
                                    .collect()
                            })
                            .unwrap_or_default(),
                    )
                })
                .collect();
        let names_route = |operation: &str, methods: &[String]| -> bool {
            entries.iter().any(|(name, ops)| {
                methods.iter().any(|m| m == name) && ops.iter().any(|o| o == operation)
            })
        };
        for row in &r.exact {
            let credential = serde_json::to_string(&row.credential)
                .expect("a credential words")
                .trim_matches('"')
                .to_string();
            let fits = |x: &Route| {
                x.origin == row.origin
                    && x.method.as_deref() == Some(row.method.as_str())
                    && x.path.as_deref() == Some(row.path.as_str())
                    && x.credential == credential
            };
            let route = m
                .routes
                .iter()
                .find(|x| fits(x) && names_route(&x.operation, &row.methods))
                .or_else(|| m.routes.iter().find(|x| fits(x)));
            assert!(
                route.is_some(),
                "{} {} of credential {credential} names no route of the table",
                row.method,
                row.path
            );
            let route = route.expect("the row has its route");
            let table: Vec<(&str, &str, &str)> = route
                .variables
                .iter()
                .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
                .collect();
            let mut declared: Vec<(&str, &str, &str)> = row
                .vars
                .iter()
                .map(|(n, v)| (n.as_str(), v.ty.as_str(), source_word(&v.source)))
                .collect();
            declared.sort();
            let mut given = table.clone();
            given.sort();
            assert_eq!(given, declared, "{}", row.path);
            let keys: Vec<(&str, &str)> = route
                .keys
                .iter()
                .map(|(k, t)| (k.as_str(), t.as_str()))
                .collect();
            let want: Vec<(&str, &str)> = row
                .keys
                .iter()
                .map(|(k, t)| (k.as_str(), t.as_str()))
                .collect();
            assert_eq!(keys, want, "{}", row.path);
            // The credential equality is held where the route is chosen:
            // `fits` above names the row's credential word, so no
            // fallback can pair a row with the route of a side-by-side
            // row of another credential.
        }
    }

    /// The ports' word for a row's source, spelled as the table spells
    /// it.
    fn source_word(source: &tehas_ports::Source) -> &'static str {
        match source {
            tehas_ports::Source::Instance => "instance",
            tehas_ports::Source::Argument => "argument",
            tehas_ports::Source::Intent => "intent",
            tehas_ports::Source::Adapter => "adapter",
            // The two sources of the credential ports' rows: the
            // holder's word and the word a call took from its own
            // earlier answer. The eight credential rows spell them,
            // the loader admits them on those rows alone beside
            // [`CREDENTIAL_WORDS`], and the laws in
            // `tests/app_setup_laws.rs` name the pairing.
            tehas_ports::Source::Holder => "holder",
            tehas_ports::Source::Taken => "taken",
        }
    }

    /// Fail closed, at load: a write that holds an `argument` word, or
    /// a read that binds an intent, or an instance word beside `owner`
    /// and `repo`, refuses the whole mapping. The component then answers
    /// every operation as not named, and no request is built of it. A
    /// read's own `argument` word loads: the port call gives the value,
    /// as the file read's path is the caller's own.
    #[test]
    fn a_rest_route_of_foreign_source_words_refuses_the_load() {
        let text = |method: &str, source: &str, instance_name: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"op","kind":"rest","method":"{method}",
                "path":"/repos/{{owner}}/{{repo}}/x/{{n}}","origin":"api","pools":["calls"],
                "credential":"factory","variables":[
                {{"name":"owner","ty":"text(8)","source":"instance"}},
                {{"name":"repo","ty":"text(8)","source":"instance"}},
                {{"name":"{instance_name}","ty":"number","source":"{source}"}}]}}]}}"#
            )
        };
        assert!(load(&text("GET", "adapter", "n")).is_ok());
        assert!(
            load(&text("GET", "argument", "n")).is_ok(),
            "a read holds the call's own word"
        );
        assert!(
            load(&text("POST", "argument", "n")).is_err(),
            "a write demands a value of its caller"
        );
        assert!(
            load(&text("GET", "argument", "login")).is_err(),
            "a locator's name is no caller's word"
        );
        assert!(
            load(&text("GET", "intent", "n")).is_err(),
            "a read binds an intent"
        );
        // A word of another name still loads: the check reads the
        // sources, and the request builder holds every template word to
        // a variable ({n} with no variable of its name builds nothing).
        assert!(load(&text("GET", "adapter", "other")).is_ok());
    }

    /// The project folder word (tehas-app/tehas-plugin-github#144):
    /// the source instance fills `name` beside `owner` and `repo`, as
    /// the two own-project fetch rows and the standing permission row
    /// already spell it. A route of the committed mapping holds it.
    #[test]
    fn the_instance_fills_the_project_folder_word() {
        let m = committed();
        for operation in ["blueprints.repo_asset", "blueprints.repo_file"] {
            let route = m
                .route(operation)
                .expect("the own-project fetch route stands in the table");
            assert!(
                route
                    .variables
                    .iter()
                    .any(|v| v.name == "name" && v.ty == "filename" && v.source == "instance"),
                "{operation}: the project folder is not the instance's word"
            );
        }
        let text = |source: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"blueprints.repo_asset","kind":"rest","method":"GET",
                "path":"/{{owner}}/{{name}}/assets/{{no}}","origin":"api","pools":["calls"],
                "credential":"factory","variables":[
                {{"name":"owner","ty":"login","source":"instance"}},
                {{"name":"name","ty":"filename","source":"{source}"}},
                {{"name":"no","ty":"bigid","source":"adapter"}}]}}]}}"#
            )
        };
        assert!(
            load(&text("instance")).is_ok(),
            "the instance fills the folder word beside the project words"
        );
    }

    /// The same word is no caller's: the component and the caller of a
    /// port call name no project, the folder word of the instance is
    /// the host's alone (tehas-app/tehas-plugin-github#144). The law at
    /// the row itself, refusing a manifest row whose folder word the
    /// component would fill, stands in `tests/reads_fetch_laws.rs`.
    #[test]
    fn a_folder_word_from_the_caller_refuses_the_mapping() {
        let text = |source: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"blueprints.repo_asset","kind":"rest","method":"GET",
                "path":"/{{owner}}/{{name}}/assets/{{no}}","origin":"api","pools":["calls"],
                "credential":"factory","variables":[
                {{"name":"owner","ty":"login","source":"instance"}},
                {{"name":"name","ty":"filename","source":"{source}"}},
                {{"name":"no","ty":"bigid","source":"adapter"}}]}}]}}"#
            )
        };
        assert!(
            load(&text("argument")).is_err(),
            "nor does the caller of the port call name the project"
        );
    }

    /// `name` typed `filename` of the instance loads on each of the three
    /// routes the folder table names, and the same table on a fourth
    /// route refuses the load (tehas-app/tehas-plugin-github#307).
    #[test]
    fn the_folder_word_loads_on_the_three_named_routes_and_refuses_a_fourth() {
        let text = |operation: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"{operation}","kind":"rest","method":"GET",
                "path":"/{{owner}}/{{name}}/assets/{{no}}","origin":"api","pools":["calls"],
                "credential":"factory","variables":[
                {{"name":"owner","ty":"login","source":"instance"}},
                {{"name":"name","ty":"filename","source":"instance"}},
                {{"name":"no","ty":"bigid","source":"adapter"}}]}}]}}"#
            )
        };
        for op in PROJECT_FOLDER_ROUTES {
            assert!(
                load(&text(op)).is_ok(),
                "{op}: the folder word is the instance's own on its route"
            );
        }
        assert!(
            load(&text("files.read")).is_err(),
            "the fourth route let the folder word of the instance in"
        );
    }

    /// No adapter word of a persisted route stands under a locator's name,
    /// the same table under a plain word loads (tehas-app/tehas-plugin-github#307).
    #[test]
    fn an_adapter_word_of_a_persisted_route_of_a_locator_name_refuses_the_load() {
        let text = |name: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"none"}}],
            "routes":[{{"operation":"board.closed","kind":"graphql","method":"POST","path":"/graphql",
            "origin":"api","pools":["calls"],"credential":"none","variables":[
            {{"name":"owner","ty":"text(255)","source":"instance"}},
            {{"name":"name","ty":"text(255)","source":"instance"}},
            {{"name":"{name}","ty":"label","source":"adapter"}}]}}]}}"#
            )
        };
        for locator in ["repo", "org", "user", "account", "login"] {
            assert!(
                load(&text(locator)).is_err(),
                "{locator} is a locator word, the load let it in"
            );
        }
        assert!(load(&text("branch")).is_ok(), "the plain word table loads");
    }

    /// A read route's argument word is never a locator's word either,
    /// and the plain word table loads. The carried figure of a write
    /// route takes its name from the one path word of the carrier
    /// table, `issue_id`, so there the locator's list is a second lock
    /// behind the name equality, never its own refusal (tehas-app/tehas-plugin-github#307).
    #[test]
    fn an_argument_word_of_a_read_route_of_a_locator_name_refuses_the_load() {
        let text = |name: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"none"}}],
            "routes":[{{"operation":"files.read","kind":"rest","method":"GET","path":"/{{owner}}/files/{{{name}}}",
            "origin":"api","pools":["calls"],"credential":"none","variables":[
            {{"name":"owner","ty":"login","source":"instance"}},
            {{"name":"{name}","ty":"label","source":"argument"}}]}}]}}"#
            )
        };
        for locator in ["repo", "org", "user", "account", "login"] {
            assert!(
                load(&text(locator)).is_err(),
                "{locator} is a locator word, the load let it in"
            );
        }
        assert!(load(&text("branch")).is_ok(), "the plain word table loads");
    }

    /// The whole mapping that holds every shape the reader knows: one
    /// origin of its three words, one route with its `when`, and one
    /// variable with `from` and a `words` row of its own, and one
    /// methods entry of the four shared keys. A row is its variables:
    /// the nested shapes take the rule of the known keys with the row
    /// itself (tehas-app/tehas-plugin-github#185), as the vendored
    /// reach rows of the host already hold themselves to
    /// (`crates/tehas-ports/src/reach.rs`).
    fn every_shape() -> serde_json::Value {
        serde_json::from_str(
            r#"{"mapping":1,
                "origins":[{"id":"api","host":"h","credential":"none"}],
                "routes":[{"operation":"op","kind":"rest","method":"GET",
                           "path":"/x","origin":"api","pools":["calls"],
                           "credential":"none",
                           "when":{"after":"op.first","status":422},
                           "variables":[{"name":"n","ty":"text(8)","source":"adapter",
                                        "from":"name",
                                        "words":[{"kind":"issue","word":"Issue"}]}]}],
                "methods":{"op.write":{"writes":2,"credential":"none",
                                       "intent":"id","operations":["op.write"]}}}"#,
        )
        .expect("the whole shape reads")
    }

    /// A shape carrying one key the reader does not know: the refusal
    /// comes from the mapping read itself, fail closed as any
    /// unreadable mapping does, and names the key it did not know.
    fn refused(shape: serde_json::Value, named: &str) {
        let text = serde_json::to_string(&shape).expect("the shape writes");
        let error = parse(&text).expect_err("a key the reader does not know is refused");
        assert!(
            error.contains("unknown field") && error.contains(named),
            "the refusal names the reader's error and the key: {error}"
        );
    }

    /// The control of the group: the whole shape, every known key in
    /// its own shape, reads at the reader's word.
    #[test]
    fn the_whole_shape_reads_at_its_word() {
        let text = serde_json::to_string(&every_shape()).expect("the shape writes");
        assert!(
            parse(&text).is_ok(),
            "the reader admits every shape it knows"
        );
    }

    /// A route row carrying a misspelt key falls in the read, as any
    /// unreadable mapping does: silence is not an option at the row.
    #[test]
    fn a_route_row_of_a_misspelt_key_is_refused() {
        let mut shape = every_shape();
        shape["routes"][0]["operaton"] = serde_json::json!("op");
        refused(shape, "operaton");
    }

    /// A key of another shape of the same reader is no key of this
    /// one: a route row of the methods' `writes` is refused.
    #[test]
    fn a_route_row_carrying_another_shapes_key_is_refused() {
        let mut shape = every_shape();
        shape["routes"][0]["writes"] = serde_json::json!(2);
        refused(shape, "writes");
    }

    /// A row is its variables: a variable of an unknown key falls with
    /// the row, the same refusal through the same read.
    #[test]
    fn a_variable_of_an_unknown_key_is_refused() {
        let mut shape = every_shape();
        shape["routes"][0]["variables"][0]["colour"] = serde_json::json!("blue");
        refused(shape, "colour");
    }

    /// The follow-up of a conditional write holds to its two words:
    /// the `when` of an unknown key is refused.
    #[test]
    fn a_when_of_an_unknown_key_is_refused() {
        let mut shape = every_shape();
        shape["routes"][0]["when"]["afterr"] = serde_json::json!("op.first");
        refused(shape, "afterr");
    }

    /// The words of a variable hold to theirs: a `words` row carries
    /// kind and word and no other.
    #[test]
    fn a_words_row_of_an_unknown_key_is_refused() {
        let mut shape = every_shape();
        shape["routes"][0]["variables"][0]["words"][0]["site"] = serde_json::json!("Issue");
        refused(shape, "site");
    }

    /// The outer shapes take the rule with the rows: an origin of an
    /// unknown key is refused, the mapping itself of an unknown top
    /// key is refused, so a misspelt key falls in the tests anywhere
    /// in the table.
    #[test]
    fn the_outer_shapes_refuse_a_key_they_do_not_know() {
        let mut shape = every_shape();
        shape["origins"][0]["hose"] = serde_json::json!("h");
        refused(shape, "hose");
        let mut top = every_shape();
        top["mappin"] = serde_json::json!(1);
        refused(top, "mappin");
    }

    /// The plugin reads its own table, compiled in, so no older
    /// release ever meets a newer table: the committed mapping must
    /// read whole under the rule of the known keys, and a future key
    /// of its generator (tools/registry.py) shows in this law at the
    /// pull, not on a host (tehas-app/tehas-plugin-github#185).
    #[test]
    fn the_committed_mapping_still_loads_under_the_rule() {
        assert!(
            load(include_str!("routes.json")).is_ok(),
            "the committed table reads whole under the rule of the known keys"
        );
    }

    /// The `methods` entry is the one shape outside the attribute:
    /// credential, intent and operations ride the committed entry for
    /// the host to read, and the plugin must not pretend to read
    /// them. Instead the committed table itself is held: every entry
    /// of the `methods` map carries exactly the known keys writes,
    /// credential, intent and operations and no other, so a misspelt
    /// key falls in the tests and not on a host
    /// (tehas-app/tehas-plugin-github#185).
    #[test]
    fn every_methods_entry_holds_only_the_shared_keys() {
        const SHARED: [&str; 4] = ["writes", "credential", "intent", "operations"];
        let table: serde_json::Value =
            serde_json::from_str(include_str!("routes.json")).expect("the committed table reads");
        let methods = table["methods"].as_object().expect("the methods map");
        assert!(!methods.is_empty(), "the committed table carries methods");
        for (name, entry) in methods {
            let entry = entry.as_object().expect("a methods entry of pairs");
            for key in entry.keys() {
                assert!(
                    SHARED.contains(&key.as_str()),
                    "{name}: the methods entry carries {key}, a key neither the reader nor the host reads"
                );
            }
        }
    }

    /// The account word of the standing read (tehas-plugin-github#238):
    /// admitted on its one route and position alone, skipped in the
    /// request builder beside the instance, taken and holder words, and
    /// refused from callers by name. The builder never DEMANDS a caller
    /// value for it: from an empty call the request builds whole, the
    /// template holding its three host words for the host to fill.
    #[test]
    fn the_standing_permission_word_is_the_hosts_alone() {
        let m = committed();
        let route = m
            .route("identity.standing_permission")
            .expect("the standing permission route stands in the table");
        let words: Vec<(&str, &str, &str)> = route
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
            .collect();
        assert_eq!(
            words,
            vec![
                ("owner", "login", "instance"),
                ("name", "filename", "instance"),
                ("account-login", "login", "taken"),
            ],
            "the route is its three host words and nothing else"
        );
        assert_eq!(
            route.credential, "factory",
            "the row answers under the standing entry with the factory credential; the taken login is the host's own word, admitted on this route alone by the pin"
        );
        let built = request(&m, "identity.standing_permission", &call(&[], &[]))
            .expect("the host fills every word of the route");
        assert!(
            built.args.is_empty(),
            "no word of the caller stands in the call"
        );
        assert_eq!(
            built.path, "/repos/{owner}/{name}/collaborators/{account-login}/permission",
            "the template goes to the host whole"
        );
        for word in ["account-login", "owner", "name"] {
            let why = request(
                &m,
                "identity.standing_permission",
                &call(&[(word, "someone")], &[]),
            )
            .expect_err("a caller value for a host word builds nothing");
            assert!(why.contains(word), "{why}");
        }
        // The frozen route keeps its shape whole for the code host:
        // the factory's own, with its adapter-named login beside it.
        let frozen = m
            .route("identity.permission")
            .expect("the frozen route stands");
        assert_eq!(
            frozen.credential, "factory",
            "the frozen route is the factory's"
        );
        assert!(
            frozen
                .variables
                .iter()
                .any(|v| v.name == "login" && v.ty == "login" && v.source == "adapter"),
            "the frozen route keeps its adapter login"
        );
        // And the account word stands on its route alone: no other
        // route of the table asks the taken account login at all, and
        // the pin holds it to this route, this name, this type and the
        // path place alone.
        for r in m
            .routes
            .iter()
            .filter(|r| r.operation != "identity.standing_permission")
        {
            for v in r.variables.iter().filter(|v| v.source == "taken") {
                assert!(
                    !(v.name == "account-login" && v.ty == "login"),
                    "{} asks the standing account word too",
                    r.operation
                );
            }
        }
    }

    /// The taken word is the taken credential's own figure, so a route
    /// of the factory credential carries none (tehas-plugin-github#238)
    /// but the one admitted exception, the standing permission route
    /// (the ruling of 2026-12-19 on tehas-app/tehas-factory#5243), and
    /// there only the word the pin table holds by route, name, type and
    /// position. The committed mapping loads whole with that route of
    /// the factory credential; the same shape on any other operation
    /// refuses the load, the pinned route with another word, another
    /// type or another place refuses it, and a taken word on any other
    /// factory route stays refused.
    #[test]
    fn a_taken_word_on_the_factory_credential_refuses_the_load() {
        fn mutate(change: impl FnOnce(&mut serde_json::Value)) -> String {
            let mut table: serde_json::Value = serde_json::from_str(include_str!("routes.json"))
                .expect("the committed table reads");
            change(&mut table);
            table.to_string()
        }
        let standing = |table: &serde_json::Value| -> usize {
            table["routes"]
                .as_array()
                .expect("the routes of the table")
                .iter()
                .position(|r| r["operation"] == "identity.standing_permission")
                .expect("the standing permission route")
        };
        assert!(
            load(include_str!("routes.json")).is_ok(),
            "the committed mapping loads whole, the pinned taken word of the standing permission route of the factory credential among them"
        );
        // The same shape on any other operation refuses the whole load.
        assert!(
            load(&mutate(|t| {
                let at = standing(t);
                t["routes"][at]["operation"] =
                    serde_json::Value::String("identity.standing_twin".to_string());
            }))
            .is_err(),
            "the word stands on its pinned route alone"
        );
        // The pinned route with another word refuses it.
        assert!(
            load(&mutate(|t| {
                let at = standing(t);
                t["routes"][at]["variables"][2]["name"] =
                    serde_json::Value::String("bot".to_string());
            }))
            .is_err(),
            "the pin names the word, never another"
        );
        // The pinned route with a word of another type refuses it.
        assert!(
            load(&mutate(|t| {
                let at = standing(t);
                t["routes"][at]["variables"][2]["ty"] =
                    serde_json::Value::String("text(100)".to_string());
            }))
            .is_err(),
            "the pin names the type, never another"
        );
        // The pinned route with the word out of the path refuses it.
        assert!(
            load(&mutate(|t| {
                let at = standing(t);
                t["routes"][at]["path"] = serde_json::Value::String(
                    "/repos/{owner}/{name}/collaborators/permission".to_string(),
                );
            }))
            .is_err(),
            "the pin names the place, never another"
        );
        // A taken word on any other factory route stays refused (238).
        assert!(
            load(&mutate(|t| {
                let routes = t["routes"].as_array_mut().expect("the routes of the table");
                let frozen = routes
                    .iter_mut()
                    .find(|r| r["operation"] == "identity.permission")
                    .expect("the frozen route stands");
                frozen["path"] = serde_json::Value::String(
                    "/repos/{owner}/{repo}/collaborators/{account-login}/permission".to_string(),
                );
                frozen["variables"]
                    .as_array_mut()
                    .expect("the frozen route's variables")
                    .push(serde_json::json!({"name": "account-login", "ty": "login", "source": "taken"}));
            }))
            .is_err(),
            "a taken word on another factory route fails the load closed, never falling the host back to the installation account"
        );
        // The clause that bars a taken word on the factory credential
        // holds its own case: the bot's taken login with nothing else
        // changed. The bot route keeps its taken credential; making it
        // a factory route puts its taken word on the factory credential
        // off the pinned route, and the load refuses (the bar of
        // tehas-plugin-github#238, the single exception of
        // tehas-app/tehas-factory#5243).
        assert!(
            load(&mutate(|t| {
                let routes = t["routes"].as_array_mut().expect("the routes of the table");
                let bot = routes
                    .iter_mut()
                    .find(|r| r["operation"] == "credentials.bot")
                    .expect("the bot route stands");
                bot["credential"] = serde_json::Value::String("factory".to_string());
            }))
            .is_err(),
            "the bot keeps its taken credential: a taken word under the factory credential stands on the pinned route alone"
        );
    }

    /// A persisted variable the component names is a plain value alone:
    /// the search argument, a number, a bool, a datetime, a label or a
    /// page cursor. A locator's name and a type of no plain word refuse
    /// the mapping at load.
    #[test]
    fn a_persisted_adapter_word_is_a_plain_value_alone() {
        let text = |name: &str, ty: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"X","kind":"graphql","method":"POST","path":"/graphql",
                "origin":"api","pools":["calls"],"credential":"factory","variables":[
                {{"name":"owner","ty":"text(8)","source":"instance"}},
                {{"name":"name","ty":"text(8)","source":"instance"}},
                {{"name":"{name}","ty":"{ty}","source":"adapter"}}]}}]}}"#
            )
        };
        for ty in [
            "number",
            "bigid",
            "bool",
            "datetime",
            "label",
            "cursor",
            "text(255)",
        ] {
            assert!(load(&text("q", ty)).is_ok(), "q of {ty}");
        }
        assert!(load(&text("q", "bool?")).is_ok());
        assert!(load(&text("q", "list(number)")).is_ok());
        assert!(load(&text("user", "number")).is_err(), "a locator's name");
        assert!(load(&text("q", "sha")).is_err(), "a sha is no plain value");
    }

    /// A bool is one of its two words, spelled as the host reads them.
    #[test]
    fn a_bool_is_one_of_two_words() {
        assert!(check_value("bool", "true").is_ok());
        assert!(check_value("bool", "false").is_ok());
        for word in ["", "TRUE", "yes", "1", " true", "null"] {
            assert!(check_value("bool", word).is_err(), "{word:?} is no bool");
        }
    }

    /// Whether a ticket's own changes count those closed without a merge is a
    /// bool of the adapter's: the document takes no other value for it, and
    /// a document without the name refuses it. A bool that the host fills is
    /// no word of the adapter.
    #[test]
    fn every_is_a_bool_of_the_changes_of_one_ticket_alone() {
        let mapping = committed();
        let build = |operation: &str, value: &str| {
            let call = Call {
                variables: pairs(&[("every", value)]),
                ..call(&[], &[])
            };
            request(&mapping, operation, &call)
        };
        let filled = Call {
            variables: pairs(&[("use0", "true")]),
            ..call(&[], &[])
        };
        let why = request(&mapping, "IssuesWithClosers", &filled).expect_err("the host's");
        assert!(why.contains("the host fills"), "{why}");
        for word in ["true", "false"] {
            assert!(build("TicketClosers", word).is_ok());
            assert!(build("ChangeCloses", word).is_err());
        }
        for word in ["", "1", "TRUE", "null", "\"true\""] {
            assert!(build("TicketClosers", word).is_err(), "{word}");
        }
    }

    /// A cursor is one to two hundred fifty-six of the page mark's
    /// characters, and nothing else.
    #[test]
    fn a_cursor_holds_the_page_marks_characters() {
        assert!(check_value("cursor", "v1abc-DEF_+/=").is_ok());
        assert!(check_value("cursor", "").is_err());
        assert!(check_value("cursor", &"c".repeat(257)).is_err());
        assert!(check_value("cursor", "c=c ").is_err(), "a space is none");
        assert!(check_value("cursor", "c%c").is_err(), "an escape is none");
        assert!(check_value("cursor", "v1:abc").is_err(), "a colon is none");
    }

    /// The file kind is known to the validator, whole: the names the
    /// stores keep are Ok, the separators of an address, a lone dot and
    /// an invisible byte are refused, and the four rows of the shipped
    /// mapping declare the kind on their file word
    /// (tehas-app/tehas-plugin-github#295).
    #[test]
    fn the_file_kind_is_known_to_the_validator() {
        for name in [
            "Cargo.lock",
            ".env.example",
            "report..txt",
            "photo.png",
            "x.",
            ".hidden",
        ] {
            assert!(
                check_value("filename", name).is_ok(),
                "{name} is a file of the stores"
            );
        }
        for name in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "a?b",
            "a#b",
            "a%b",
            "a b",
            &"c".repeat(256),
        ] {
            assert!(
                check_value("filename", name).is_err(),
                "{name} is no file of the stores"
            );
        }
        let m = committed();
        for op in [
            "blueprints.user_file",
            "blueprints.repo_file",
            "blueprints.image",
            "blueprints.user_asset_s3",
        ] {
            let route = m.route(op).expect("the row stands");
            assert!(
                route.variables.iter().any(|v| v.ty == "filename"),
                "{op} declares the file kind on its file word"
            );
        }
    }

    /// A plain png of the shipped mapping builds its sink's request:
    /// the file name fills its template part beside the number, the
    /// path goes as the mapping names it, and no word of the host's
    /// stands among the caller's.
    #[test]
    fn a_plain_png_of_the_shipped_mapping_builds_its_request() {
        let m = committed();
        let call = Call {
            arguments: vec![
                ("no".to_string(), "21".to_string()),
                ("file".to_string(), "photo.png".to_string()),
            ],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        let out =
            request(&m, "blueprints.user_file", &call).expect("a plain png fills the file route");
        assert_eq!(out.path, "/user-attachments/files/{no}/{file}");
        assert_eq!(
            out.args,
            vec![
                ("no".to_string(), "21".to_string()),
                ("file".to_string(), "photo.png".to_string()),
            ]
        );
    }

    /// The walking law over the shipped mapping: every kind word a
    /// route declares is either read by the validator or stands on
    /// the list below as a named exception, each with its reason
    /// beside it. That law would have caught filename: the file kind
    /// of the stores walked unknown until
    /// tehas-app/tehas-plugin-github#295 gave it its arm.
    #[test]
    fn every_kind_word_of_the_mapping_is_known_or_named() {
        // The kinds the validator does not read, each named with its
        // reason: the host fills these words at the last trusted hop
        // and no sink ever asks them, so no arm is owed and none is
        // silently admitted by this law.
        const EXCEPTIONS: [(&str, &str); 7] = [
            ("client", "the host fills the credential's client words"),
            ("code", "the host fills the sign-in code at the callback"),
            ("link", "the host fills the callback address"),
            (
                "list(text(32))",
                "the host fills the state and type lists of a persisted operation",
            ),
            (
                "list(text(32))?",
                "the host fills the optional state list of a persisted operation",
            ),
            (
                "list(text(255))?",
                "the host fills the optional label list of a persisted operation",
            ),
            (
                "text(255)?",
                "the host fills the optional scalars of a persisted operation",
            ),
        ];
        let m = committed();
        let mut unknown: Vec<&str> = Vec::new();
        for route in &m.routes {
            for var in &route.variables {
                let read = check_value(&var.ty, "probe");
                if matches!(&read, Err(why) if why.ends_with("names no typed value of the mapping"))
                    && !unknown.contains(&var.ty.as_str())
                {
                    unknown.push(&var.ty);
                }
            }
        }
        unknown.sort();
        let mut named: Vec<&str> = EXCEPTIONS.iter().map(|(word, _)| *word).collect();
        named.sort();
        assert_eq!(
            unknown, named,
            "every kind word of the mapping is known to the validator or named as an exception"
        );
        for (word, reason) in EXCEPTIONS {
            assert!(
                !reason.is_empty(),
                "{word} stands on the list with its reason"
            );
        }
    }

    /// The carrier table's law: every row names its five things and a
    /// position, the path rows number exactly one, its write is the
    /// named remove of the waiting list, no body row names that remove,
    /// and a read's stored word has one home: every row naming that
    /// read names the same field.
    #[test]
    fn the_carrier_table_holds_one_path_and_one_field_per_read() {
        for row in CARRIED.iter() {
            for name in [
                row.read,
                row.field,
                row.write,
                row.read_arg,
                row.write_arg,
                row.position_name(),
            ] {
                assert!(!name.is_empty(), "a row names nothing");
            }
            assert_eq!(
                read_field(row.read),
                Some(row.field),
                "the read {} of the row to {} keeps its word in one place",
                row.read,
                row.write
            );
        }
        let path: Vec<&Carrier> = CARRIED
            .iter()
            .filter(|row| matches!(row.position, Position::Path(_)))
            .collect();
        assert_eq!(path.len(), 1, "the table carries one path figure");
        assert_eq!(path[0].write, "issues.unwait");
        assert!(
            !CARRIED.iter().any(
                |row| row.write == "issues.unwait" && matches!(row.position, Position::Body(_))
            ),
            "a body of the remove would put a foreign figure past the gate"
        );
    }

    /// Fail closed, at load: a carried figure stands on the one remove
    /// route of the carrier table alone, one per route, of the number
    /// type and the position variable's very name. Anywhere else it is
    /// a word that could stand for another item's figure, so the whole
    /// mapping refuses and every operation answers as not named.
    #[test]
    fn a_carried_word_elsewhere_refuses_the_load() {
        let remove = |extra: &str| {
            format!(
                r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],
                "routes":[{{"operation":"issues.unwait","kind":"rest","method":"DELETE",
                "path":"/repos/{{owner}}/{{repo}}/issues/{{no}}/dependencies/blocked_by/{{issue_id}}",
                "origin":"api","pools":["writes"],"credential":"factory","variables":[
                {{"name":"owner","ty":"text(100)","source":"instance"}},
                {{"name":"repo","ty":"text(100)","source":"instance"}},
                {{"name":"no","ty":"number","source":"intent"}},
                {{"name":"issue_id","ty":"number","source":"carried"}}{extra}]}}]}}"#
            )
        };
        assert!(
            load(&remove("")).is_ok(),
            "the table's one path route carries its figure"
        );
        // The same figure on the route that adds to the list instead.
        let on_another = remove("").replace("issues.unwait", "issues.wait");
        assert!(load(&on_another).is_err(), "only the remove carries");
        // A second carried figure on the same route.
        let second = remove(r#",{"name":"blocker_id","ty":"number","source":"carried"}"#);
        assert!(load(&second).is_err(), "one figure stands on the path");
        // A figure of no number type, of another name, of a locator's
        // name, and a figure on a read, all refuse alike.
        let soft = remove("").replace(
            r#""issue_id","ty":"number""#,
            r#""issue_id","ty":"text(8)""#,
        );
        assert!(load(&soft).is_err(), "the path holds a number alone");
        let renamed = remove("").replace(r#""name":"issue_id""#, r#""name":"blocker""#);
        assert!(load(&renamed).is_err(), "the figure is the position's name");
        let locator = remove("").replace(r#""name":"issue_id""#, r#""name":"user""#);
        assert!(load(&locator).is_err(), "a locator's name is no figure");
        let read = remove("").replace(r#""method":"DELETE""#, r#""method":"GET""#);
        assert!(
            load(&read).is_err(),
            "a read is no place for a foreign figure"
        );
    }
}

/// Kani proofs of the value checks, the write cap and the query keys
/// (#6). Each harness names its bound; within it the property
/// holds for every input, where a test shows it for some.
#[cfg(kani)]
mod proofs {
    use super::*;

    /// A text of at most `N` ASCII bytes, chosen freely.
    fn any_ascii<const N: usize>() -> String {
        let bytes: [u8; N] = kani::any();
        kani::assume(bytes.iter().all(|b| *b < 0x80));
        let len: usize = kani::any_where(|l| *l <= N);
        core::str::from_utf8(&bytes[..len])
            .unwrap_or_default()
            .to_string()
    }

    /// One of `words`, chosen freely.
    fn one_of(words: &[&str]) -> String {
        let at: usize = kani::any_where(|i| *i < words.len());
        words[at].to_string()
    }

    /// What the proofs put in place of `std::fmt::format`: an empty
    /// message. Each refusal of the core carries a message the callers
    /// read only as text; no property proven here reads it, and a
    /// message is made by the formatter, which ends or aborts. Without
    /// this stand-in the solver works through the formatter's own code
    /// for every refusal, which no bound here can afford.
    fn no_message(_args: std::fmt::Arguments<'_>) -> String {
        String::new()
    }

    /// What the proofs put in place of the standard library's `memchr`,
    /// which finds a byte for `str::split` and the other searches by a
    /// character: the same answer, the first place of `x` in `text`,
    /// found one byte at a time. The library's own reads a word at a
    /// time from an aligned address, which the solver cannot follow at
    /// any bound worth stating.
    fn first_byte(x: u8, text: &[u8]) -> Option<usize> {
        text.iter().position(|b| *b == x)
    }

    // ------------------------------------------------------ value checks

    fn digits_of_at_most(value: &str, most: usize) -> bool {
        !value.is_empty() && value.len() <= most && value.bytes().all(|b| b.is_ascii_digit())
    }

    /// A number is a decimal of at most ten digits, and nothing else:
    /// every ASCII text of up to eleven bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(13)]
    fn a_number_is_ten_digits_and_nothing_else() {
        let value = any_ascii::<11>();
        assert!(check_value("number", &value).is_ok() == digits_of_at_most(&value, 10));
    }

    /// A bigid is a decimal of digits, and nothing else: every ASCII
    /// text of up to four bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_bigid_is_digits_and_nothing_else() {
        let value = any_ascii::<4>();
        assert!(check_value("bigid", &value).is_ok() == digits_of_at_most(&value, 20));
    }

    fn label_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b':' | b'-' | b'_' | b'.' | b'/' | b' ')
    }

    /// A label is the table's characters, and nothing else: every ASCII
    /// text of up to eight bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_label_is_the_tables_characters() {
        let value = any_ascii::<8>();
        let want = !value.is_empty() && value.bytes().all(label_byte);
        assert!(check_value("label", &value).is_ok() == want);
    }

    /// The host's composites are never the adapter's to fill, whatever
    /// the value: every ASCII text of up to four bytes.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn the_hosts_composites_are_refused() {
        let value = any_ascii::<4>();
        assert!(check_value("head", &value).is_err());
        assert!(check_value("search", &value).is_err());
    }

    // ------------------------------------------------------------ writes

    /// The write operations of the mapping's shape: the stand-in for
    /// [`Mapping::is_write`] over the parsed mapping, which a proof cannot
    /// read from `routes.json` within any bound. It reads the names from
    /// `WRITE_SET`, the one home of the writes, which the test
    /// `the_writes_are_the_routes_on_the_writes_pool` ties to the
    /// committed mapping.
    fn a_write(operation: &str) -> bool {
        WRITE_SET.iter().any(|(name, _)| *name == operation)
    }

    /// The write cap, one law to each harness, so each costs the solver
    /// its own small walk. This one is the membership, told of the list
    /// itself: one chosen write, either any name of `WRITE_SET` or one
    /// operation outside it, with any conditional, and the cap held
    /// aside at one; the call goes over exactly when its operation
    /// stands outside the list. The walk of `a_write` is the loop here:
    /// the bound is one more than the longer of the list's count
    /// (twenty five writes today) and its longest name (twenty bytes),
    /// so the count walk and every name comparison unwind in full. When
    /// the list grows past the bound, the test
    /// `the_write_bound_covers_the_write_list` turns red first and names
    /// the line to raise.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(27)]
    fn the_write_cap_admits_the_listed_and_refuses_the_unlisted() {
        const UNLISTED: &str = "labels.delete";
        let at: usize = kani::any_where(|i| *i <= WRITE_SET.len());
        let (operation, unlisted) = match WRITE_SET.get(at) {
            Some((name, _)) => (*name, false),
            None => (UNLISTED, true),
        };
        let writes = vec![Write {
            operation: operation.to_string(),
            conditional: kani::any(),
        }];
        assert!(writes_over(a_write, 1, &writes).is_some() == unlisted);
    }

    /// The other law of the write cap, told of words: the count, with
    /// the membership spoken by a stand-in of two short words so the
    /// verdict must read every write at every place, not the first
    /// alone. Each write of the call is one of the two words, and the
    /// stand-in says yes to one and no to the other; the cap runs free.
    /// Every cap, every call of up to three writes, a conditional second
    /// write counted like any: the call goes over exactly when some
    /// write wears the refused word, or makes more writes than the cap.
    /// This is the rule the writer of every write call asks before each
    /// write (`writes_rest::Writer`). With the membership harness above
    /// it proves what the one harness proved: that harness answers what
    /// `a_write` says of the list, this one what the rule does with any
    /// refused word at any place of the call.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::unwind(4)]
    fn the_write_cap_refuses_more_writes_than_the_cap() {
        const OP: &str = "op";
        const NO: &str = "no";
        let most: u32 = kani::any();
        let n: usize = kani::any_where(|n| *n <= 3);
        let mut writes = Vec::new();
        let mut refused = false;
        for _ in 0..n {
            let at: usize = kani::any_where(|i| *i <= 1);
            let word = if at == 1 { NO } else { OP };
            refused |= at == 1;
            writes.push(Write {
                operation: word.into(),
                conditional: kani::any(),
            });
        }
        assert!(
            writes_over(|operation| operation == OP, most, &writes).is_some()
                == (refused || n as u64 > u64::from(most))
        );
    }

    // ---------------------------------------------------- the query keys
    //
    // A small route of the mapping's shape: one route `op` on the origin
    // `api`, with the template `/{o}/{n}` and the one query key `k`. The
    // check reads the words only by equality.

    /// The small route.
    fn small_route() -> Route {
        Route {
            operation: "op".into(),
            kind: Kind::Rest,
            method: Some("GET".into()),
            path: Some("/{o}/{n}".into()),
            origin: "api".into(),
            keys: vec![("k".into(), String::new())],
            pools: Vec::new(),
            credential: String::new(),
            accept: None,
            expect_size: None,
            limit: None,
            when: None,
            variables: vec![
                Variable {
                    name: "o".into(),
                    ty: String::new(),
                    source: "instance".into(),
                    from: None,
                    words: None,
                },
                Variable {
                    name: "n".into(),
                    ty: String::new(),
                    source: "argument".into(),
                    from: None,
                    words: None,
                },
            ],
        }
    }

    /// A mapping of the origin `api` and the one `route`.
    fn mapping_of(route: Route) -> Mapping {
        Mapping {
            mapping: MAPPING,
            origins: vec![Origin {
                id: "api".into(),
                host: String::new(),
                credential: String::new(),
            }],
            routes: vec![route],
            methods: BTreeMap::new(),
        }
    }

    /// A key is listed for its operation or refused, and an operation
    /// the mapping does not name lists none: `k` and `q`, asked for `op`
    /// and for `zz`.
    #[kani::proof]
    #[kani::stub(std::fmt::format, no_message)]
    #[kani::stub(core::slice::memchr::memchr, first_byte)]
    #[kani::unwind(10)]
    fn a_query_key_is_listed_or_refused() {
        let m = mapping_of(small_route());
        let operation = one_of(&["op", "zz"]);
        let key = one_of(&["k", "q"]);
        let listed = operation == "op" && key == "k";
        assert!(m.check_query_key(&operation, &key).is_ok() == listed);
    }
}
