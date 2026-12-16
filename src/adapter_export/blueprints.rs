use super::*;

impl wit_site::GuestBlueprints for Blueprints {
    /// The blueprints realm's handle opens, bound to the host's
    /// instance and actor; the opening makes the handle and asks
    /// nothing of the site (10.2). The reads on it answer through the
    /// funnel, and the gates keep the ports' `Refused(Unsupported)`
    /// over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Blueprints> {
        Ok(wit_site::Blueprints::new(Blueprints {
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

    /// The issue's rest read, its last edit where it changed, and the
    /// pages of its comments the depth takes
    /// (`reads_rest::issue::blueprint`).
    fn blueprint(
        &self,
        no: wit_site::BlueprintNo,
        depth: wit_site::Depth,
    ) -> Answer<wit_site::Blueprint> {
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
    /// ([`Handle::asked_number`], [`Handle::read_numbered`]).
    fn body_edits(
        &self,
        no: wit_site::BlueprintNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        let number = self.asked_number("blueprints", Some(&no))?;
        let edits = self.read_numbered(
            "blueprints",
            "body-edits",
            number,
            ASKED_ALONE,
            read_body_edits,
        )?;
        self.within("blueprints", edits, bound)
    }

    fn comment_edits(
        &self,
        _id: wit_site::CommentId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        self.read_words("blueprints", "comment-edits", no_words(), read_note_edits)
    }

    /// The host fills each alias from the numbers asked, alias i the i-th
    /// number; each number has one answer in the order asked, a history
    /// that does not read whole, or one longer than the bound, unread for
    /// that number alone ([`Handle::batch`]).
    fn body_edits_of(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)> {
        let answers = self.batch(
            "blueprints",
            "body-edits-of",
            &nos,
            |no| Some(no.as_str()),
            read_body_edits_of,
        );
        each_key(&nos, answers.map(|answers| edits_within(answers, bound)))
    }

    /// As `body-edits-of`, but a failure the site names no one number
    /// for fails the read: a failed request, an error that is no NOT_FOUND
    /// of an alias, an alias the answer leaves out or holds past the
    /// numbers ([`Handle::batch`], which records it once on the tally).
    /// Every word the alias names one number for stays with that number:
    /// a number the site holds not is `NotFound`, and a history that does
    /// not read whole, or one longer than the bound, is that number's
    /// `Unread` alone.
    fn body_edits_together(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Answer<Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)>> {
        let answers = self.batch(
            "blueprints",
            "body-edits-together",
            &nos,
            |no| Some(no.as_str()),
            read_body_edits_of,
        )?;
        Ok(edits_within(answers, bound))
    }

    fn comment_edits_of(
        &self,
        ids: Vec<wit_site::CommentId>,
        _bound: wit_site::Bound,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::WholeEdit>)> {
        // Not served while the document names no comment's repository:
        // the refusal, recorded once, is each asked id's answer, one
        // answer per id in the order asked.
        match self.read_words(
            "blueprints",
            "comment-edits-of",
            no_words(),
            read_comment_edits_of,
        ) {
            Ok(asked) => match comment_edits_by_ids(&ids, asked) {
                Ok(answers) => answers,
                Err(outcome) => {
                    let outcome = self.recorded("blueprints", outcome);
                    ids.into_iter().map(|id| (id, Err(outcome))).collect()
                }
            },
            Err(outcome) => ids.into_iter().map(|id| (id, Err(outcome))).collect(),
        }
    }

    fn search(
        &self,
        _words: String,
        _within: wit_site::Within,
        _open: Option<bool>,
        first: u32,
    ) -> Answer<wit_site::TookBlueprintHit> {
        let (took, given) =
            self.read_words("blueprints", "search", no_words(), read_blueprint_hits)?;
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

    fn fetch(&self, _a: wit_site::AttachmentId, _limit: String) -> Answer<wit_site::Outbound> {
        Err(self.answered("blueprints", "fetch"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(self.answered("blueprints", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::BlueprintDelta> {
        Err(self.answered("blueprints", "delta"))
    }
}
