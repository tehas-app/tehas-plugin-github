use super::*;
use crate::reads_rest::issue::Ask;

/// The histories of several bodies, each beside the number asked.
type Histories = Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)>;

/// The number word of a body, the key its histories are asked by.
fn body_no(no: &wit_site::BlueprintNo) -> Option<&str> {
    Some(no.as_str())
}

impl Blueprints {
    /// The histories of several bodies in the order asked, from the answer
    /// `shared` of the one question for them all: where that answer is too
    /// large, each body is asked alone ([`Blueprints::history_alone`]).
    /// Each is held to `bound`, and all of them to the room of one answer
    /// ([`fitted`]). A
    /// failure the site names no one number for fails the read, on the
    /// shared question and on a single one alike, recorded once.
    fn histories(
        &self,
        nos: &[wit_site::BlueprintNo],
        shared: Result<Histories, Outcome>,
        bound: wit_site::Bound,
    ) -> Answer<Histories> {
        let within = |all| fitted(edits_within(all, bound));
        let met = match shared {
            // One body asked is the history that is too large.
            Err(Outcome::Unread(Unread::TooLarge)) if nos.len() == 1 => Ok(cut_history(&nos[0])),
            Err(Outcome::Unread(Unread::TooLarge)) => {
                nos.iter().try_fold(Histories::new(), |mut all, no| {
                    all.extend(self.history_alone(no)?);
                    Ok(within(all))
                })
            }
            shared => shared.map(within),
        };
        met.map_err(|outcome| self.recorded("blueprints", outcome))
    }

    /// The history of one body of several, asked alone: too large even so
    /// is `Unread(Cut)` for its number and no word on its neighbours.
    fn history_alone(&self, no: &wit_site::BlueprintNo) -> Result<Histories, Outcome> {
        let mut call = no_words();
        call.variables = vec![("number".to_string(), no.clone())];
        let met = self.batch_met(
            "blueprints",
            "body-edits-alone",
            call,
            std::slice::from_ref(no),
            body_no,
            read_body_edits_of,
        );
        match met {
            Err(Outcome::Unread(Unread::TooLarge)) => Ok(cut_history(no)),
            met => met,
        }
    }
}

/// The histories held to the room of one answer: the greatest are cut
/// first, each `Unread(Cut)` for its own number, so the short ones stay.
fn fitted(mut all: Histories) -> Histories {
    let rooms: Vec<_> = all
        .iter()
        .map(|(_, edits)| (false, CUT_ROOM + edits.as_ref().map_or(0, Room::room)))
        .collect();
    for at in outgrown(&rooms, ANSWER_ROOM) {
        all[at].1 = cut();
    }
    all
}

/// The word of a history that is its own cut.
fn cut() -> Answer<wit_site::WholeEdit> {
    Err(crate::bindings::outcome_to_world(Outcome::Unread(
        Unread::Cut,
    )))
}

/// The answer of a body whose history is too large to read: its own cut.
fn cut_history(no: &wit_site::BlueprintNo) -> Histories {
    vec![(no.clone(), cut())]
}

impl wit_site::GuestBlueprints for Blueprints {
    /// The blueprints realm's handle opens, bound to the host's
    /// instance and actor; the opening makes the handle and asks
    /// nothing of the site (10.2). The reads on it answer through the
    /// funnel, and the gates keep the ports' `Refused(Unsupported)`
    /// over what is not served.
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Blueprints> {
        Ok(wit_site::Blueprints::new(Blueprints {
            by: Some(by),
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// The site's word for the cited item, as the tickets resource's
    /// `cite` answers it.
    fn cite(&self, what: wit_site::Cite) -> String {
        instance()
            .map(|_| crate::web_words::cite(&what, MARKER_RENDER))
            .unwrap_or_default()
    }

    /// The item's page, as the tickets resource's `link` answers it.
    fn link(&self, what: wit_site::Cite) -> Option<wit_site::WebLink> {
        instance().and_then(|words| crate::web_words::link(&words, &what))
    }

    /// What this handle's reads do not tell ([`untold`]), with no request.
    fn untold(&self) -> Vec<wit_site::Untold> {
        untold(self.by.as_ref())
    }

    /// The issue's rest read, its last edit where it changed, and the
    /// pages of its comments the depth takes
    /// (`reads_rest::issue::blueprint`).
    fn blueprint(
        &self,
        no: wit_site::BlueprintNo,
        depth: wit_site::Depth,
    ) -> Answer<wit_site::Blueprint> {
        let _call = in_call("blueprints.blueprint");
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::blueprint(&mut host, &no, &depth)
            .map_err(|outcome| self.recorded("blueprints", outcome))
    }

    /// The batch of single reads the factory's port makes: one
    /// `blueprint` a number, at the depth asked, in the order asked,
    /// each number with its own answer. A number whose read fails is
    /// that answer's outcome alone, recorded, the others keeping theirs;
    /// no number asks nothing, and every number is checked by its read
    /// before that read asks the site (`reads_rest::issue::blueprint`,
    /// the shape [`Handle::batch`] keeps for the aliased reads).
    fn several(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        depth: wit_site::Depth,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::Blueprint>)> {
        let _call = in_call("blueprints.several");
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        let mut answers = Vec::with_capacity(nos.len());
        for no in nos {
            let answer = crate::reads_rest::issue::blueprint(&mut host, &no, &depth)
                .map_err(|outcome| self.recorded("blueprints", outcome));
            answers.push((no, answer));
        }
        answers
    }

    /// The issue's rest read, then one page of its comments, whole or
    /// `Unread(Cut)` (`reads_rest::issue::comments`).
    fn comments(
        &self,
        no: wit_site::BlueprintNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeComment> {
        let _call = in_call("blueprints.comments");
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::comments(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("blueprints", outcome))
    }

    /// Each comment read by its REST number, one `comments.get` each,
    /// in the order asked, each with its own answer, held to the comment
    /// asked (`reads_rest::issue::comments_by_id`); each failure is
    /// recorded on the tally.
    fn comments_by_id(
        &self,
        ids: Vec<wit_site::CommentId>,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::Comment>)> {
        let _call = in_call("blueprints.comments_by_id");
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::comments_by_id(&mut host, &ids)
            .into_iter()
            .map(|(id, got)| (id, got.map_err(|o| self.recorded("blueprints", o))))
            .collect()
    }

    /// The edits of one body, oldest first: the number is checked before
    /// any request and the blueprint answered held to it
    /// ([`Handle::asked_number`], [`Handle::held`]). A history too large
    /// for one answer is `Unread(Cut)`.
    fn body_edits(
        &self,
        no: wit_site::BlueprintNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        let _call = in_call("blueprints.body_edits");
        let number = self.asked_number("blueprints", Some(&no))?;
        let (answered, item) = self
            .read_met(
                "blueprints",
                "body-edits",
                no_words(),
                Some(ASKED_ALONE),
                read_body_edits,
            )
            .map_err(|met| match met {
                Outcome::Unread(Unread::TooLarge) => Outcome::Unread(Unread::Cut),
                met => met,
            })
            .map_err(|outcome| self.recorded("blueprints", outcome))?;
        let edits = self.held("blueprints", &number, &answered, item)?;
        self.within("blueprints", edits, bound)
    }

    /// The host fills each alias from the numbers asked, alias i the i-th
    /// number; each number has one answer in the order asked, a history
    /// that does not read whole, or one longer than the bound, unread for
    /// that number alone ([`Blueprints::histories`]).
    fn body_edits_of(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)> {
        let _call = in_call("blueprints.body_edits_of");
        let shared = self.batch_met(
            "blueprints",
            "body-edits-of",
            no_words(),
            &nos,
            body_no,
            read_body_edits_of,
        );
        each_key(&nos, self.histories(&nos, shared, bound))
    }

    /// As `body-edits-of`, but a failure the site names no one number
    /// for fails the read: a failed request, an error that is no NOT_FOUND
    /// of an alias, an alias the answer leaves out or holds past the
    /// numbers ([`Blueprints::histories`], which records it once on the
    /// tally).
    /// Every word the alias names one number for stays with that number:
    /// a number the site holds not is `NotFound`, and a history that does
    /// not read whole, or one longer than the bound, is that number's
    /// `Unread` alone.
    fn body_edits_together(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Answer<Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)>> {
        let _call = in_call("blueprints.body_edits_together");
        let shared = self.batch_met(
            "blueprints",
            "body-edits-together",
            no_words(),
            &nos,
            body_no,
            read_body_edits_of,
        );
        self.histories(&nos, shared, bound)
    }

    /// The site's search beside the tickets' own: the one-page document
    /// asked with the string the component composes itself from the
    /// caller's words, the place and the state, the named instance's
    /// repository first and whole ([`Handle::search_call`]); the host
    /// fills the `first` alone. No naming and no word of the caller
    /// refuse before any ask, as the tickets' search does.
    fn search(
        &self,
        words: String,
        within: wit_site::Within,
        open: Option<bool>,
        first: u32,
    ) -> Answer<wit_site::TookBlueprintHit> {
        let _call = in_call("blueprints.search");
        let call = self.search_call("blueprints", &words, within, open)?;
        let (took, given) = self.read_words("blueprints", "search", call, read_blueprint_hits)?;
        self.at_most("blueprints", given, first)?;
        Ok(took)
    }

    /// The files the blueprint's text links to on the site's own store:
    /// the blueprint of the number as `blueprint` reads it at the depth
    /// of no notes, its body through
    /// [`crate::web_words::attachments_in`], so the ids are those the
    /// pure `attachments-in` gives for the same text. The read is the
    /// blueprint's alone: the files ask no request of their own, and the
    /// number is checked by the read before any request. A blueprint
    /// that fails is the whole answer's outcome, recorded.
    fn attachments(&self, no: wit_site::BlueprintNo) -> Answer<wit_site::WholeAttachment> {
        let _call = in_call("blueprints.attachments");
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        let depth = wit_site::Depth::Cut(world::DepthCut { notes: 0 });
        let blueprint = crate::reads_rest::issue::blueprint(&mut host, &no, &depth)
            .map_err(|outcome| self.recorded("blueprints", outcome))?;
        Ok(crate::web_words::attachments_in(&blueprint.body))
    }

    /// The files the text links to on the site's own store
    /// ([`crate::web_words::attachments_in`]), once the host has named
    /// the project; while none is named, the store is a word of a site
    /// the component does not know, and no file is named. No request.
    fn attachments_in(&self, text: String) -> Vec<wit_site::Attachment> {
        instance().map_or_else(Vec::new, |_| crate::web_words::attachments_in(&text))
    }

    /// A sink like [`download`](wit_site::GuestCodeHost::download): the
    /// file a text linked to on the site's own stores, answered by the
    /// read of its shape. Before any request: the walk of the factory's
    /// link rule ([`crate::reads_fetch`]) holds the link to one of the
    /// five whole shapes, refusing in the ports' `Refused(Invalid)` a
    /// link of no shape, of more segments than its shape, of a part
    /// that would leave the folder, and of a folder of another project
    /// than the named one, the project words of a repository link held
    /// to the naming; the caller's limit must be a size within the
    /// sink route's own byte limit, the same refusal. With no naming
    /// the ports' `Refused(Unsupported)` stands before any ask: whose
    /// files a link stands on is a word of the named project. The
    /// request then goes through the shell with the walk's words alone:
    /// no token (the credential is the gate's), no query of the link,
    /// and no hop followed by the component, the gate holding the
    /// redirect to the storage origins the manifest names.
    fn fetch(&self, a: wit_site::AttachmentId, limit: String) -> Answer<wit_site::Outbound> {
        let _call = in_call("blueprints.fetch");
        let Some(words) = instance() else {
            return Err(self.recorded("blueprints", Outcome::Refused(Refusal::Unsupported)));
        };
        let (owner, repo) = words.words();
        let Some(plan) = crate::reads_fetch::plan(&a, owner, repo) else {
            return Err(self.recorded("blueprints", Outcome::Refused(Refusal::Invalid)));
        };
        let Serving::Ask { mapping, operation } = serving("blueprints", plan.method) else {
            return Err(self.answered("blueprints", plan.method));
        };
        checked_on(self, "blueprints", sink_limit(mapping, &operation, &limit))?;
        let call = Call {
            arguments: plan.arguments,
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        routes::request(mapping, &operation, &call)
            .map_err(|_| self.recorded("blueprints", Outcome::Refused(Refusal::Invalid)))
    }

    /// The blueprints since a cursor, oldest first up to the bound, on
    /// the realm half of the cursor and readers
    /// ([`crate::reads_delta`]): the issues the site lists beside the
    /// comments on them from the repository's comments list, each
    /// comment's markers read apart from its body. A comment stands on
    /// a blueprint when the issue link its list row carries names one
    /// (the list holds no pull request link, tehas-factory#5006), and a
    /// comment of another project is passed over and said once. A
    /// cursor this module did not write is the ports'
    /// `Refused(Invalid)`, recorded, before any request; past the pages
    /// one list may read in a pass the read answers what it has, with
    /// `more`, never the cut. With no naming the read answers the
    /// ports' `Refused(Unsupported)` before any ask: whose items the
    /// comments stand on is a word of the named project.
    fn delta(
        &self,
        from: Option<wit_site::Cursor>,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::BlueprintDelta> {
        let _call = in_call("blueprints.delta");
        let Some(words) = instance() else {
            return Err(self.recorded("blueprints", Outcome::Refused(Refusal::Unsupported)));
        };
        let mut asker = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        let mut host = |operation: &str, call: Call| {
            let (route, call) = super::tickets::delta_words(operation, call);
            asker.ask(&route, call)
        };
        crate::reads_delta::blueprints(&mut host, &words, from.as_deref(), bound)
            .map_err(|outcome| self.recorded("blueprints", outcome))
    }
}
