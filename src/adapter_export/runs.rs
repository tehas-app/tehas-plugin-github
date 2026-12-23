use super::*;

impl Runs {
    /// The project a run is held to, `owner/name` as the host names the
    /// instance. While it names none, no run can be known as the
    /// project's own: `Refused(Unsupported)`, before any request.
    fn project(&self) -> Answer<String> {
        let Some(words) = instance() else {
            return Err(self.recorded("runs", Outcome::Refused(Refusal::Unsupported)));
        };
        let (owner, name) = words.words();
        Ok(format!("{owner}/{name}"))
    }

    fn asker(&self) -> IssueAsk {
        IssueAsk {
            port: "runs",
            caller: self.caller.clone(),
        }
    }
}

impl wit_site::GuestRuns for Runs {
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Runs> {
        Ok(wit_site::Runs::new(Runs {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// The newest `first` runs the filter takes
    /// ([`crate::reads_runs::list`]): the filter's words and a `first` of
    /// none are held before any request, `Refused(Invalid)`, and every
    /// failure is recorded.
    fn list_runs(&self, filter: wit_site::RunFilter, first: u32) -> Answer<wit_site::TookRun> {
        let _call = in_call("runs.list_runs");
        checked_on(self, "runs", crate::reads_runs::askable(&filter, first))?;
        let ours = self.project()?;
        crate::reads_runs::list(&mut self.asker(), &ours, &filter, first)
            .map_err(|outcome| self.recorded("runs", outcome))
    }

    /// One run, by its number ([`crate::reads_runs::one`]).
    fn run(&self, id: wit_site::RunId) -> Answer<wit_site::Run> {
        let _call = in_call("runs.run");
        checked_on(self, "runs", crate::reads_runs::askable_run(&id))?;
        let ours = self.project()?;
        crate::reads_runs::one(&mut self.asker(), &ours, &id)
            .map_err(|outcome| self.recorded("runs", outcome))
    }
}
