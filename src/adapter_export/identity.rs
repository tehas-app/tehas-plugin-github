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

    fn standing(&self, _who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        Err(self.answered("identity", "standing"))
    }

    fn account(&self, _who: wit_site::AccountId) -> Answer<wit_site::Account> {
        Err(self.answered("identity", "account"))
    }

    fn account_by_login(&self, _login: wit_site::Login) -> Answer<wit_site::Account> {
        Err(self.answered("identity", "account-by-login"))
    }

    fn is_organisation(&self, _name: wit_site::Login) -> Answer<bool> {
        Err(self.answered("identity", "is-organisation"))
    }

    fn assignable(&self, _who: wit_site::AccountId) -> Answer<bool> {
        Err(self.answered("identity", "assignable"))
    }

    fn sign_in_link(&self, _state: wit_site::SignInState) -> Answer<wit_site::WebLink> {
        Err(self.answered("identity", "sign-in-link"))
    }
}
