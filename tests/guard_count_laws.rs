//! The turned count law of the one measure (tehas-app/
//! tehas-plugin-github#300): the walk of the openings is one word of
//! code and it stands in the shell that carries the guard alone, so no
//! reader keeps a parse of its own beside the measure and every answer
//! of a measured route comes to its reader already weighed. The law
//! walks the source tree, which a test may and the core may not (the
//! gate of the pure core, R13), so it lives here beside its kin of the
//! real table rather than beside the guard.

/// The turned count law: the walk of the opens is one word of code and
/// it stands in the shell that carries the guard alone.
#[test]
fn the_walk_word_of_the_opens_stands_in_the_shell_alone() {
    // The word is built in two pieces so this law's own text, which
    // names it, never answers to the search.
    let walk = String::from("b'[' ") + "| b','";
    let mut carriers: Vec<std::path::PathBuf> = Vec::new();
    let mut stack = vec![std::path::PathBuf::from("src")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the source tree stands") {
            let path = entry.expect("a readable entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("a readable source");
                if text.contains(&walk) {
                    carriers.push(path);
                }
            }
        }
    }
    assert_eq!(
        carriers.len(),
        1,
        "the walk of the opens must stand in the shell alone: {carriers:?}"
    );
    assert!(
        carriers[0].ends_with("adapter_export.rs"),
        "the one carrier is the shell that carries the guard: {:?}",
        carriers[0]
    );
}
