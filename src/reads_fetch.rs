//! The attachment fetch's link rule, ported from the factory's
//! `console/attach/src/link.rs`: which whole addresses the fetch of an
//! attachment ever answers, and which words each asks of its read.
//! The factory's rule cuts a link before a part that would leave the
//! folder; this walk knows no truncated link: such a part refuses the
//! whole address, before any request. A value is one segment held to
//! the factory's plain rule: no slash, no whole-dot part, no escaped
//! slash, backslash or dot, every escape a whole one. The underscore is
//! a plain byte: the host's filename kind takes it, and GitHub writes
//! it unescaped (tehas-app/tehas-plugin-github#361). A value of the
//! segment's kind is held to what the kind itself refuses, on its
//! DECODED value, which is what the host sends: the host encodes what
//! it is given, so the walk hands the host the word plain with no
//! percent of the link left in it. A file of the stores is held to
//! the host's rule for a file, the filename kind of the mapping: one
//! to two hundred fifty-five bytes of visible ASCII, no separator of
//! an address, and never the lone dot nor its double; the names the
//! stores keep, a dot in front, a dot at the end and the lock word
//! alike, are fetched by their real names
//! (tehas-app/tehas-plugin-github#295). An asset id is a value of
//! the tag type and stays held to the tag rule, which refuses a dot
//! in front, a dot at the end and the lock word. The refusals of a
//! question mark, a hash and a percent came with
//! tehas-app/tehas-plugin-github#97: on a fetch the host encodes what
//! it sends, and the host refuses a question mark, a hash and a
//! percent in a part of a path, so a decoded name that holds one of
//! the three is refused before any request; none of them is a word
//! of the stores. The project word of the own-folder forms is held
//! to the rule the routes of those forms type it with since
//! tehas-app/tehas-plugin-github#310, the filename rule, as the host
//! holds it: a project whose name begins with a dot, ends with a dot
//! or ends in .lock has its own folder fetched, while the lone dot,
//! its double, a slash, a question mark, a hash and a percent stay
//! refused (tehas-app/tehas-plugin-github#351). The two
//! project words of a repository link are held to the words the host
//! named, and the store of pasted images answers its one shape alone:
//! a number and a file. The query of the link is not sent, and a
//! fragment is no part of the address.

/// The site's own address: its attachment folders are under it.
const GITHUB: &str = "https://github.com/";
/// The host of images pasted before the attachment folders.
const IMAGES: &str = "https://user-images.githubusercontent.com/";

/// What a whole attachment link names: the served read that answers it
/// and the caller's words of its route. The project words of a
/// repository link are the host's, never an argument; the credential
/// is the gate's, and no word of it stands here.
pub struct Plan {
    /// The port method the gates answer through.
    pub method: &'static str,
    /// The caller's words of the route, in template order.
    pub arguments: Vec<(String, String)>,
}

/// What `link` names, of the project the host named by `owner` and
/// `repo`: one of the five shapes of the two stores, or `None` for an
/// address the fetch never asks: a host that is neither store, a
/// folder that is none of the five, more segments than the shape, a
/// value that leaves its segment, and a repository link of another
/// project than the named one all answer nothing.
pub fn plan(link: &str, owner: &str, repo: &str) -> Option<Plan> {
    if let Some(rest) = link.strip_prefix(GITHUB) {
        let parts: Vec<&str> = path(rest)?.split('/').collect();
        return match parts.as_slice() {
            ["user-attachments", "assets", id] => tag_value(id).map(|id| Plan {
                method: "fetch-assets",
                arguments: vec![("id".to_string(), id)],
            }),
            ["user-attachments", "files", no, file] => bigid(no)
                .then(|| filename_value(file))
                .flatten()
                .map(|file| Plan {
                    method: "fetch-files",
                    arguments: words2(no, &file),
                }),
            [who, which, "assets", no, id] => {
                (*who == owner && *which == repo && bigid(no) && project(repo))
                    .then(|| tag_value(id))
                    .flatten()
                    .map(|id| Plan {
                        method: "fetch-repo-assets",
                        arguments: vec![("no".to_string(), no.to_string()), ("id".to_string(), id)],
                    })
            }
            [who, which, "files", no, file] => {
                (*who == owner && *which == repo && bigid(no) && project(repo))
                    .then(|| filename_value(file))
                    .flatten()
                    .map(|file| Plan {
                        method: "fetch-repo-files",
                        arguments: words2(no, &file),
                    })
            }
            _ => None,
        };
    }
    let parts: Vec<&str> = path(link.strip_prefix(IMAGES)?)?.split('/').collect();
    match parts.as_slice() {
        [uid, file] if number(uid) => filename_value(file).map(|file| Plan {
            method: "fetch-images",
            arguments: vec![
                ("uid".to_string(), uid.to_string()),
                ("file".to_string(), file),
            ],
        }),
        _ => None,
    }
}

/// The two words of a files shape.
fn words2(first: &str, second: &str) -> Vec<(String, String)> {
    vec![
        ("no".to_string(), first.to_string()),
        ("file".to_string(), second.to_string()),
    ]
}

/// A name handed to the host decoded: the host encodes what it sends,
/// so the walk answers the word plain and never with an escape still
/// in it. Every escape must be a whole one, and the DECODED value is
/// held to what the segment's type refuses, in plain words: a slash,
/// a space, a control byte, a question mark, a hash, a percent, a dot
/// in front, a dot at the end, the lock word, or nothing at all. The
/// host refuses a question mark, a hash and a percent in a part of a
/// path, so those three separators of an address are refusals of the
/// decoded name as much as the slash is
/// (tehas-app/tehas-plugin-github#97).
fn tag_value(word: &str) -> Option<String> {
    if !text(word) {
        return None;
    }
    let value = decoded(word)?;
    let holds = |b: u8| b.is_ascii_control() || b == 0x7f || matches!(b, b' ' | b'?' | b'#' | b'%');
    if value.is_empty()
        || value == "."
        || value == ".."
        || value.contains("..")
        || value.starts_with('.')
        || value.ends_with('.')
        || value.ends_with(".lock")
        || value.bytes().any(holds)
    {
        return None;
    }
    Some(value)
}

/// A file name of the stores handed to the host decoded. Every escape
/// must be a whole one (the walk held the word's shape before this),
/// and the rule of the host is held to the DECODED name, which is
/// what the host sends: the filename kind of the mapping, one to two
/// hundred fifty-five bytes of visible ASCII, no separator of an
/// address, and never the lone dot nor its double. The names the
/// stores keep ride this rule whole, and a name written with an
/// escape of a plus is a name with a plus
/// (tehas-app/tehas-plugin-github#295). The rule stands in one place,
/// with the kind, in [`crate::routes::check_value`].
fn filename_value(word: &str) -> Option<String> {
    if !text(word) {
        return None;
    }
    let value = decoded(word)?;
    crate::routes::check_value("filename", &value).ok()?;
    Some(value)
}

/// The plain bytes of the link with its escapes answered: every escape
/// whole (the walk held the word's shape before this, so a stray
/// percent or an escape of a slash, a backslash or a dot is never
/// seen here), the bytes one text of the store.
fn decoded(word: &str) -> Option<String> {
    let b = word.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = word.get(i + 1..i + 3)?;
            if !hex.bytes().all(|h| h.is_ascii_hexdigit()) {
                return None;
            }
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The path of a link held under a store's host: everything before
/// the query, the query of the link is not sent; empty, or holding a
/// fragment, is no address.
fn path(rest: &str) -> Option<&str> {
    let (path, _) = rest.split_once('?').unwrap_or((rest, ""));
    (!path.is_empty() && !path.contains('#')).then_some(path)
}

/// A word of a store's naming: one plain segment of at most the
/// route's two hundred fifty-five bytes.
fn text(word: &str) -> bool {
    !word.is_empty() && word.len() <= 255 && plain_part(word)
}

/// The project word of the own-folder forms, held before any request
/// to the rule its routes type it with since
/// tehas-app/tehas-plugin-github#310: a plain segment that is a
/// filename by [`crate::routes::check_value`], as the host checks it.
/// A name that begins with a dot, ends with a dot or ends with .lock
/// is one (tehas-app/tehas-plugin-github#351); the lone dot, its
/// double, a slash, a question mark, a hash and a percent are not.
fn project(word: &str) -> bool {
    text(word) && crate::routes::check_value("filename", word).is_ok()
}

/// An upload's number: a decimal of at most twenty digits, the route's
/// own word.
fn bigid(word: &str) -> bool {
    digits(word) && word.len() <= 20
}

/// An account's number on the image store: digits, under ten of them.
fn number(word: &str) -> bool {
    digits(word) && word.len() < 10
}

/// A run of digits with at least one.
fn digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

/// The plain bytes of the factory's walk. The underscore is one: the
/// host's filename kind takes it, and GitHub writes it unescaped in a
/// project name like `my_repo` and a file name like `my_log.txt`
/// (tehas-app/tehas-plugin-github#361).
fn plain(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"._~&=+-".contains(&b)
}

/// One part of a path, as the factory's walk holds it: not empty, not
/// all of dots, plain bytes and escapes of anything but `.`, `/` and
/// `\`.
fn plain_part(part: &str) -> bool {
    if part.is_empty() || part.bytes().all(|b| b == b'.') {
        return false;
    }
    let b = part.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let Some(hex) = part.get(i + 1..i + 3) else {
                return false;
            };
            match u8::from_str_radix(hex, 16) {
                Ok(c) if hex.bytes().all(|h| h.is_ascii_hexdigit()) && !b"./\\".contains(&c) => {}
                _ => return false,
            }
            i += 3;
        } else if plain(b[i]) {
            i += 1;
        } else {
            return false;
        }
    }
    true
}
