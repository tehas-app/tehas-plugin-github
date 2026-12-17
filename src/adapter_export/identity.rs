use super::*;
use crate::bindings::exports::tehas::adapter::credential as wit_credential;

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
    /// account read of the id, then the collaborator permission read of
    /// that account under the credential the call took, its login the
    /// host's own word, its grant word read through the cap; the whole
    /// number rule of the id holds before any request.
    fn standing(&self, who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        let mut host = IssueAsk {
            port: "identity",
            caller: self.caller.clone(),
        };
        crate::reads_identity::standing(&mut host, &who)
            .map_err(|outcome| self.recorded("identity", outcome))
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
}

/// The realm of a person's standing keeps no tokens and no sign-in:
/// those left the identity port with the credential port, which answers
/// them from its own rows. The realm below stands beside the site on
/// this export, and the plugin never answers one of its calls itself:
/// each export is the ports' `Refused(Unsupported)`, the one answer the
/// gates give an operation they do not serve, with no request and no
/// value. Nothing on them is recorded: a credential call opens no
/// handle, and the host that fills the rows and holds the credential
/// keeps the tally of its own call.
impl wit_credential::Guest for Site {
    /// What the site says of the App: refused here, never read. The
    /// host answers this call on the App's rows, and the App's account
    /// it reads for itself.
    fn app() -> Answer<wit_credential::AppFacts> {
        Err(credential_refused())
    }

    /// Whether the name the row names is a group: refused here, and
    /// asks no credential anywhere on this export.
    fn is_group() -> Answer<bool> {
        Err(credential_refused())
    }

    /// A token of the App for this project alone: refused here. The
    /// token, its scope, its project and the project's id come out of
    /// the host's answer, which the component never sees.
    fn mint() -> Answer<()> {
        Err(credential_refused())
    }

    /// The person behind a finished sign-in, and their token for the
    /// host's keyring: refused here. The code never crosses this
    /// export, and no token does.
    fn signed_in() -> Answer<()> {
        Err(credential_refused())
    }

    /// The long-lived credentials of a new App, for the setup code
    /// that made it: refused here. No key, client or secret is ever
    /// held by the component to give.
    fn app_made() -> Answer<()> {
        Err(credential_refused())
    }
}

/// The one answer of every credential export: the ports'
/// `Refused(Unsupported)`, in the world's words, made fresh for the
/// call that asks it.
fn credential_refused() -> wit_site::Outcome {
    crate::bindings::outcome_to_world(Outcome::Refused(Refusal::Unsupported))
}
