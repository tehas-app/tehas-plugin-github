use super::*;
use crate::bindings::exports::tehas::adapter::credential as wit_credential;

impl wit_site::GuestIdentity for Identity {
    /// The identity realm's handle opens: the opening makes the handle
    /// and asks nothing of the site, no request and no made-up account
    /// (10.2). The reads on it answer through the funnel, and the gates
    /// keep the ports' `Refused(Unsupported)` over what is not served.
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Identity> {
        Ok(wit_site::Identity::new(Identity {
            by: Some(by),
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
    /// The one exception is the handle of a person (tehas-
    /// app/tehas-plugin-github#296): no stored query may ride a person's
    /// credential, so that handle asks the account of its own token by
    /// the rest row of class person (`reads_identity::me`), and the
    /// factory's handle changes not at all.
    fn me(&self) -> Answer<wit_site::Account> {
        let _call = in_call("identity.me");
        if matches!(self.by, Some(wit_site::Actor::Person(_))) {
            let mut host = IssueAsk {
                port: "identity",
                caller: self.caller.clone(),
            };
            return crate::reads_identity::me(&mut host)
                .map_err(|outcome| self.recorded("identity", outcome));
        }
        self.read_words("identity", "me", no_words(), read_viewer)
    }

    /// A served read of two questions (`reads_identity::standing`): the
    /// account read of the id, then the collaborator permission read of
    /// that account under the credential the call took, its login the
    /// host's own word, its grant word read through the cap; the whole
    /// number rule of the id holds before any request.
    fn standing(&self, who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        let _call = in_call("identity.standing");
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
        let _call = in_call("identity.account_by_login");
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
        let _call = in_call("identity.assignable");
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
/// them from its own rows (tehas-app/tehas-plugin-github#120). The
/// realm below stands beside the site on this export: each export asks
/// its rows of the credential port through the component's one shell,
/// and reads only what the provider's knowledge needs of the answers,
/// which the host reads whole. The two reads that have them give their
/// facts and their bool; the mint, the sign-in and the making give
/// unit: no value of theirs ever crosses this export, and no secret,
/// token, key or code stands in the component to give. Nothing on them
/// is recorded: a credential call opens no handle, and the host that
/// fills the rows and holds the credential keeps the tally of its own
/// call.
impl wit_credential::Guest for Site {
    /// What the site says of the App: its four rows in order, their
    /// answers read by the realm's own arms. The host reads the App's
    /// account beside them for itself.
    fn app() -> Answer<wit_credential::AppFacts> {
        crate::credential::app(&mut CredentialAsk).map_err(crate::bindings::outcome_to_world)
    }

    /// Whether the name the account row names is a group: the one
    /// account read, its type word the answer.
    fn is_group() -> Answer<bool> {
        crate::credential::is_group(&mut CredentialAsk).map_err(crate::bindings::outcome_to_world)
    }

    /// A token of the App for this project alone: the installation of
    /// the instance's project, then the token of it. The token, its
    /// scope, its project and the project's id stay in the answers,
    /// which the host reads; the export gives back that nothing
    /// refused.
    fn mint() -> Answer<()> {
        crate::credential::mint(&mut CredentialAsk).map_err(crate::bindings::outcome_to_world)
    }

    /// The person behind a finished sign-in, and their token for the
    /// host's keyring: the exchange, then the person. The code never
    /// crosses this export, and no token does.
    fn signed_in() -> Answer<()> {
        crate::credential::signed_in(&mut CredentialAsk).map_err(crate::bindings::outcome_to_world)
    }

    /// The long-lived credentials of a new App, for the setup code
    /// that made it: the conversion alone. No key, client or secret is
    /// ever held by the component to give.
    fn app_made() -> Answer<()> {
        crate::credential::app_made(&mut CredentialAsk).map_err(crate::bindings::outcome_to_world)
    }
}

/// The asker of the credential realm: each row goes by its operation
/// name through the component's one shell, named by its template alone.
/// The component writes the row's method, origin and path as the
/// committed mapping holds them and no word of its own: every variable
/// of a credential row is the host's, filled at the last trusted hop
/// from the call in flight, and the gate renders the row from those
/// values alone (tehas-app/tehas-factory#5179). A row the mapping does
/// not name, or names out of the realm, is the host's refusal of a
/// route it does not hold, and nothing is sent.
struct CredentialAsk;

impl crate::credential::Ask for CredentialAsk {
    fn ask(&mut self, operation: &str, call: Call) -> Result<transport::Answer, transport::Error> {
        // The realm asks every row with no words of its own: a word
        // here is the export filling a row of the host's, which the
        // world refuses. The one word it gives is the page of a row
        // that lists its paging keys, the App's installations, held to
        // the keys and types the row lists below.
        debug_assert!(
            call.arguments.is_empty()
                && call.variables.is_empty()
                && call.body.is_none()
                && call.trigger.is_none()
        );
        let refused = || transport::Error::Refused(transport::Rule::Route);
        let Some(mapping) = mapping() else {
            return Err(refused());
        };
        // Only the credential rows of the committed mapping answer
        // here, asked by the realm's own names.
        if !operation.starts_with("credentials.") {
            return Err(refused());
        }
        let Some(route) = mapping.route(operation) else {
            return Err(refused());
        };
        // A row of another shape names no method and no template to
        // stand on: not the realm's to ask.
        let (Some(method), Some(path)) = (route.method.clone(), route.path.clone()) else {
            return Err(refused());
        };
        // A query key the row does not list, or a value not of its
        // type, is refused as the host refuses it, before any byte.
        let listed = call.query.iter().all(|(key, value)| {
            route
                .keys
                .iter()
                .any(|(k, ty)| k == key && routes::check_value(ty, value).is_ok())
        });
        if !listed {
            return Err(transport::Error::Refused(transport::Rule::Query));
        }
        shell(None).request(&Outbound {
            origin: route.origin.clone(),
            method,
            path,
            args: Vec::new(),
            query: call.query,
            headers: Vec::new(),
            body: None,
        })
    }
}
