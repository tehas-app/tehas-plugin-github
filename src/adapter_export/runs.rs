use super::*;

impl wit_site::GuestRuns for Runs {
    /// Refused as unsupported before any request: this site does not
    /// serve the runs yet, and the world refuses them at the opening.
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::Runs> {
        Err(crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Unsupported,
        )))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    fn list_runs(&self, _filter: wit_site::RunFilter, _first: u32) -> Answer<wit_site::TookRun> {
        Err(self.recorded("runs", Outcome::Refused(Refusal::Unsupported)))
    }

    fn run(&self, _id: wit_site::RunId) -> Answer<wit_site::Run> {
        Err(self.recorded("runs", Outcome::Refused(Refusal::Unsupported)))
    }
}
