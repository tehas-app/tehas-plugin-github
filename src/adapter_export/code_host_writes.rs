use super::*;

impl wit_site::GuestCodeHostWrites for CodeHostWrites {
    /// The code host writes' handle opens, bound to the host's instance and the
    /// actor it names; the opening makes the handle and asks nothing of
    /// the site (10.2).
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::CodeHostWrites> {
        Ok(wit_site::CodeHostWrites::new(CodeHostWrites {
            reports: RefCell::default(),
            by: Some(by),
            caller: Some(caller),
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    fn open_change(&self, new: wit_site::NewChange) -> Answer<wit_site::PostedChangeNo> {
        let mut given = body_words(&new.body);
        given.extend([new.head.clone(), new.base.clone(), new.title.clone()]);
        given.extend(new.closes.iter().cloned());
        self.wrote("code-host-writes.open_change", given, |w| {
            writes_change::open_change(w, &new)
        })
    }

    fn edit_change(
        &self,
        no: wit_site::ChangeNo,
        title: Option<String>,
        body: Option<String>,
        markers: wit_site::MarkerEdit,
    ) -> Answer<wit_site::WebLink> {
        let mut given = some_words([title.as_ref(), body.as_ref()]);
        given.push(no.clone());
        let given = marked(given, &markers.set);
        self.wrote("code-host-writes.edit_change", given, |w| {
            writes_change::edit_change(w, &no, title.as_deref(), body.as_deref(), &markers)
        })
    }

    fn mark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote("code-host-writes.mark_change", given, |w| {
            writes_marks::mark_change(w, &no, &mark)
        })
    }

    fn unmark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote("code-host-writes.unmark_change", given, |w| {
            writes_marks::unmark_change(w, &no, &mark)
        })
    }

    fn comment_change(
        &self,
        no: wit_site::ChangeNo,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let given = marked(vec![no.clone(), body.clone()], &markers);
        self.wrote("code-host-writes.comment_change", given, |w| {
            writes_change::comment_change(w, &no, &body, &markers)
        })
    }

    fn close_change(&self, no: wit_site::ChangeNo) -> Answer<()> {
        self.wrote("code-host-writes.close_change", vec![no.clone()], |w| {
            writes_change::close_change(w, &no)
        })
    }

    fn merge(
        &self,
        no: wit_site::ChangeNo,
        head: wit_site::CommitId,
        how: wit_site::MergeHow,
    ) -> Answer<()> {
        self.wrote(
            "code-host-writes.merge",
            vec![no.clone(), head.clone()],
            |w| writes_change::merge(w, &no, &head, how),
        )
    }

    /// Nothing is made: the proposal stops at its first part, the branch.
    fn propose(
        &self,
        _p: wit_site::Proposal,
    ) -> Result<wit_site::Proposed, wit_site::AppliedProposalPart> {
        Err(wit_site::AppliedProposalPart {
            done: Vec::new(),
            stopped: Some((
                wit_site::ProposalPart::Branch,
                self.answered("code_host_writes", "propose"),
            )),
        })
    }

    fn tag(&self, name: wit_site::TagName, at: wit_site::CommitId) -> Answer<()> {
        self.wrote(
            "code-host-writes.tag",
            vec![name.clone(), at.clone()],
            |w| writes_change::tag(w, &name, &at),
        )
    }

    fn set_status(&self, _at: wit_site::CommitId, _status: wit_site::Status) -> Answer<()> {
        Err(self.answered("code_host_writes", "set-status"))
    }

    fn new_release(&self, _new: wit_site::NewRelease) -> Answer<wit_site::PostedReleaseId> {
        Err(self.answered("code_host_writes", "new-release"))
    }

    fn upload(
        &self,
        _release: wit_site::ReleaseId,
        _name: wit_site::FileName,
        _file: wit_site::Sum,
    ) -> Answer<()> {
        Err(self.answered("code_host_writes", "upload"))
    }

    fn publish_release(&self, _release: wit_site::ReleaseId) -> Answer<()> {
        Err(self.answered("code_host_writes", "publish-release"))
    }
}
