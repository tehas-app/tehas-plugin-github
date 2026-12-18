//! The attachment fetch's link rule, ported from the factory's
//! `console/attach/src/link.rs`: which whole addresses the fetch of an
//! attachment ever answers, and which words each asks of its read.
//! The factory's rule cuts a link before a part that would leave the
//! folder; this walk knows no truncated link: such a part refuses the
//! whole address, before any request. A value is one segment held to
//! the factory's plain rule: no slash, no whole-dot part, no escaped
//! slash, backslash or dot, every escape a whole one. A value of the
//! segment's tag type is held to what the type itself refuses: a name
//! that begins with a dot, ends with a dot or ends with .lock is no
//! file of the stores, and a project whose name begins with a dot gets
//! its plain refusal for the attachments of its own folder. The two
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
            ["user-attachments", "assets", id] => tag(id).then(|| Plan {
                method: "fetch-assets",
                arguments: vec![("id".to_string(), id.to_string())],
            }),
            ["user-attachments", "files", no, file] => (bigid(no) && tag(file)).then(|| Plan {
                method: "fetch-files",
                arguments: words2(no, file),
            }),
            [who, which, "assets", no, id] => {
                (*who == owner && *which == repo && bigid(no) && tag(id) && tag(repo)).then(|| {
                    Plan {
                        method: "fetch-repo-assets",
                        arguments: vec![
                            ("no".to_string(), no.to_string()),
                            ("id".to_string(), id.to_string()),
                        ],
                    }
                })
            }
            [who, which, "files", no, file] => {
                (*who == owner && *which == repo && bigid(no) && tag(file) && tag(repo)).then(
                    || Plan {
                        method: "fetch-repo-files",
                        arguments: words2(no, file),
                    },
                )
            }
            _ => None,
        };
    }
    let parts: Vec<&str> = path(link.strip_prefix(IMAGES)?)?.split('/').collect();
    match parts.as_slice() {
        [uid, file] if number(uid) && tag(file) => Some(Plan {
            method: "fetch-images",
            arguments: vec![
                ("uid".to_string(), uid.to_string()),
                ("file".to_string(), file.to_string()),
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

/// A value of the route's tag type, held before any request to what
/// the type itself refuses: beside the plain segment, a name that
/// begins with a dot, ends with a dot or ends with .lock is no file of
/// the stores, and the dot project of the ruling gets its plain
/// refusal for the attachments of its own folder.
fn tag(word: &str) -> bool {
    text(word) && !word.starts_with('.') && !word.ends_with('.') && !word.ends_with(".lock")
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

/// The plain bytes of the factory's walk.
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
