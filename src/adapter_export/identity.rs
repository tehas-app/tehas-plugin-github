use super::*;

impl wit_site::GuestIdentity for Identity {
    /// The identity realm's handle opens: the opening makes the handle
    /// and asks nothing of the site, no request and no made-up account
    /// (10.2). The reads on it answer through the funnel, and the gates
    /// keep the ports' `Refused(Unsupported)` over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Identity> {
        Ok(wit_site::Identity::new(Identity {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// A served graphql read: the body names the persisted operation
    /// `Viewer` and gives no variable, and the 2xx answer reads into
    /// the ports' account; every other arm reads by the two tables.
    fn me(&self) -> Answer<wit_site::Account> {
        self.read_words("identity", "me", no_words(), read_viewer)
    }

    /// A served read of two questions (`reads_identity::standing`): the
    /// account read of the id, then the collaborator permission read by
    /// the login that id has now, its grant word read through the cap;
    /// the whole number rule of the id holds before any request.
    fn standing(&self, who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        let mut host = IssueAsk {
            port: "identity",
            caller: self.caller.clone(),
        };
        crate::reads_identity::standing(&mut host, &who)
            .map_err(|outcome| self.recorded("identity", outcome))
    }

    fn account(&self, _who: wit_site::AccountId) -> Answer<wit_site::Account> {
        Err(self.answered("identity", "account"))
    }

    /// A served read of one question (`reads_identity::account_by_login`):
    /// REST's account of the login as given, held to the login asked;
    /// a login GitHub never gives is `Refused(Invalid)` before any
    /// request.
    fn account_by_login(&self, login: wit_site::Login) -> Answer<wit_site::Account> {
        let mut host = IssueAsk {
            port: "identity",
            caller: self.caller.clone(),
        };
        crate::reads_identity::account_by_login(&mut host, &login)
            .map_err(|outcome| self.recorded("identity", outcome))
    }

    fn is_organisation(&self, _name: wit_site::Login) -> Answer<bool> {
        Err(self.answered("identity", "is-organisation"))
    }

    /// A served read (`reads_identity::assignable`): the account read
    /// of the id, then GitHub's assignee check of the login it has now;
    /// the whole number rule of the id holds before any request.
    fn assignable(&self, who: wit_site::AccountId) -> Answer<bool> {
        let mut host = IssueAsk {
            port: "identity",
            caller: self.caller.clone(),
        };
        crate::reads_identity::assignable(&mut host, &who)
            .map_err(|outcome| self.recorded("identity", outcome))
    }

    fn sign_in_link(&self, _state: wit_site::SignInState) -> Answer<wit_site::WebLink> {
        Err(self.answered("identity", "sign-in-link"))
    }
}
