use super::*;
use crate::wit_shell::BlobGate;
use crate::writes_propose::{self, Files};

/// The blobs gate's read, named once as the shell names the http gate
/// (`SHELL`): naming where the call that must survive reaches it keeps
/// the world's `blobs.read` import a fact of the bytes.
type BlobAsk = fn(&mut BlobGate, &world::Sum, u32, u32) -> Did<Vec<u8>>;

static BLOBS: OnceLock<BlobAsk> = OnceLock::new();

/// The answerer of the propose realm's file reads: the shell's blobs
/// gate (wit_shell, the one answerer of [`Files`]). The unit laws drive
/// the handles themselves: there the reads answer from the fake files
/// the law sets for its thread, as the fake host answers the shell's
/// requests, and never reach the world's import, which a native build
/// lacks.
struct Blobs;

impl Files for Blobs {
    fn read(&mut self, file: &world::Sum, at: u32, len: u32) -> Did<Vec<u8>> {
        let ask = *BLOBS.get_or_init(|| <BlobGate as Files>::read);
        // The unit laws drive the handles: there the reads answer from
        // the fake files the law sets for its thread.
        #[cfg(test)]
        {
            let _ = ask;
            super::code_host_writes_tests::blobs::faked(file, at, len)
        }
        #[cfg(not(test))]
        {
            ask(&mut BlobGate, file, at, len)
        }
    }
}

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
        let _call = in_call("code-host-writes.open_change");
        let mut given = body_words(&new.body);
        given.extend([new.head.clone(), new.base.clone(), new.title.clone()]);
        given.extend(new.closes.iter().cloned());
        self.wrote(routes::write_methods::CODE_HOST_OPEN_CHANGE, given, |w| {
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
        let _call = in_call("code-host-writes.edit_change");
        let mut given = some_words([title.as_ref(), body.as_ref()]);
        given.push(no.clone());
        let given = marked(given, &markers.set);
        self.wrote(routes::write_methods::CODE_HOST_EDIT_CHANGE, given, |w| {
            writes_change::edit_change(w, &no, title.as_deref(), body.as_deref(), &markers)
        })
    }

    fn mark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let _call = in_call("code-host-writes.mark_change");
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote(routes::write_methods::CODE_HOST_MARK_CHANGE, given, |w| {
            writes_marks::mark_change(w, &no, &mark)
        })
    }

    fn unmark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let _call = in_call("code-host-writes.unmark_change");
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote(routes::write_methods::CODE_HOST_UNMARK_CHANGE, given, |w| {
            writes_marks::unmark_change(w, &no, &mark)
        })
    }

    fn comment_change(
        &self,
        no: wit_site::ChangeNo,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let _call = in_call("code-host-writes.comment_change");
        let given = marked(vec![no.clone(), body.clone()], &markers);
        self.wrote(
            routes::write_methods::CODE_HOST_COMMENT_CHANGE,
            given,
            |w| writes_change::comment_change(w, &no, &body, &markers),
        )
    }

    fn close_change(&self, no: wit_site::ChangeNo) -> Answer<()> {
        let _call = in_call("code-host-writes.close_change");
        self.wrote(
            routes::write_methods::CODE_HOST_CLOSE_CHANGE,
            vec![no.clone()],
            |w| writes_change::close_change(w, &no),
        )
    }

    fn merge(
        &self,
        no: wit_site::ChangeNo,
        head: wit_site::CommitId,
        how: wit_site::MergeHow,
    ) -> Answer<()> {
        let _call = in_call("code-host-writes.merge");
        self.wrote(
            routes::write_methods::CODE_HOST_MERGE,
            vec![no.clone(), head.clone()],
            |w| writes_change::merge(w, &no, &head, how),
        )
    }

    /// Not served yet: refused as unsupported before any request. Its
    /// two GraphQL mutations take the change's node id, which the
    /// factory's host cannot carry yet
    /// (tehas-app/tehas-plugin-github#372).
    fn set_draft(&self, _no: wit_site::ChangeNo, _draft: bool) -> Answer<()> {
        Err(self.recorded(Self::PORT, Outcome::Refused(Refusal::Unsupported)))
    }

    /// The merge into the base named, with its subject. The base is held
    /// by the read before it and goes in no request, so it is none of the
    /// words a body may carry. Asked to drop the head, it answers the
    /// branch that still stands, or may still stand.
    fn merge_as(
        &self,
        no: wit_site::ChangeNo,
        head: wit_site::CommitId,
        base: wit_site::Branch,
        how: wit_site::MergeHow,
        subject: Option<String>,
        drop_head: bool,
    ) -> Answer<Option<wit_site::Branch>> {
        let _call = in_call("code-host-writes.merge_as");
        let mut given = vec![no.clone(), head.clone()];
        given.extend(subject.clone());
        self.wrote(routes::write_methods::CODE_HOST_MERGE_AS, given, |w| {
            writes_change::merge_as(w, &no, &head, &base, how, subject.as_deref(), drop_head)
        })
    }

    /// `code_host_writes.propose`: the proposal `p` made whole by the
    /// realm module, on the write-capped path the module's other writes
    /// take: the words of the call, the proposal itself, the shell's
    /// blobs gate answering the realm's file reads, and the count of
    /// writes the method's entry of the methods map names, which bounds
    /// the whole call — the change's open shares the count with the git
    /// writes, and is refused before any send when what the git part
    /// left cannot fit it. The tally says how the call stood: a stopped
    /// part writes its outcome, a standing change that differs of its
    /// title or draft alone writes its conflict, and a call that
    /// brought the proposal about writes nothing.
    fn propose(
        &self,
        p: wit_site::Proposal,
    ) -> Result<wit_site::Proposed, wit_site::AppliedProposalPart> {
        let _call = in_call("code-host-writes.propose");
        let mut given = body_words(&p.change.body);
        given.extend([
            p.change.head.clone(),
            p.change.base.clone(),
            p.change.title.clone(),
            p.base.clone(),
            p.branch.clone(),
            p.message.clone(),
        ]);
        given.extend(p.files.iter().map(|(path, _)| path.clone()));
        given.extend(p.change.closes.iter().cloned());
        let Some(mapping) = mapping() else {
            // No mapping loaded: no route is named, and no write may be
            // made. The call stops at its first part, fail closed.
            return Err(wit_site::AppliedProposalPart {
                done: Vec::new(),
                stopped: Some((
                    wit_site::ProposalPart::Branch,
                    self.recorded(Self::PORT, Outcome::Refused(Refusal::Unsupported)),
                )),
            });
        };
        let most = mapping
            .writes_of(routes::write_methods::CODE_HOST_PROPOSE)
            .unwrap_or(0);
        let mut shell = shell(Some(Meter {
            caller: self.caller().cloned().unwrap_or_default(),
            port: Self::METER_PORT.to_string(),
            pool: Pool::Writes,
        }));
        let mut blobs = Blobs;
        match writes_propose::propose(&mut shell, mapping, &given, &p, &mut blobs, most) {
            Ok(stood) => {
                if stood.differs {
                    // The standing change answers the ask, but of its
                    // title or its draft it is not what was asked: the
                    // answer is success, and the host is told on the
                    // tally, in the report rows it takes.
                    self.recorded(Self::PORT, Outcome::Conflict(tehas_ports::Lost::Changed));
                }
                Ok(stood.proposed)
            }
            Err(part) => {
                if let Some((_, outcome)) = &part.stopped {
                    self.recorded(Self::PORT, crate::bindings::outcome_from_world(*outcome));
                }
                Err(part)
            }
        }
    }

    fn tag(&self, name: wit_site::TagName, at: wit_site::CommitId) -> Answer<()> {
        let _call = in_call("code-host-writes.tag");
        self.wrote(
            routes::write_methods::CODE_HOST_TAG,
            vec![name.clone(), at.clone()],
            |w| writes_change::tag(w, &name, &at),
        )
    }
}
