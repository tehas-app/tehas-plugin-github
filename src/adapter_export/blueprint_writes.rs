use super::*;

impl wit_site::GuestBlueprintWrites for BlueprintWrites {
    /// The blueprint writes' handle opens, bound to the host's instance and the
    /// actor it names; the opening makes the handle and asks nothing of
    /// the site (10.2).
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::BlueprintWrites> {
        let _call = in_call("blueprint-writes.open");
        Ok(wit_site::BlueprintWrites::new(BlueprintWrites {
            reports: RefCell::default(),
            by: Some(by),
            caller: Some(caller),
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    fn open_blueprint(&self, new: wit_site::NewBlueprint) -> Answer<wit_site::PostedBlueprintNo> {
        let mut given = body_words(&new.body);
        given.push(new.title.clone());
        let given = marked(given, &new.markers);
        self.wrote(routes::write_methods::BLUEPRINT_OPEN, given, |w| {
            writes_blueprints::open_blueprint(w, &new)
        })
    }

    fn edit(
        &self,
        no: wit_site::BlueprintNo,
        title: Option<String>,
        body: Option<String>,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let _call = in_call("blueprint-writes.edit");
        let mut given = some_words([title.as_ref(), body.as_ref()]);
        given.push(no.clone());
        let given = marked(given, &markers.set);
        self.wrote(routes::write_methods::BLUEPRINT_EDIT, given, |w| {
            writes_blueprints::edit(w, &no, title.as_deref(), body.as_deref(), &markers, &since)
        })
    }

    fn comment(
        &self,
        no: wit_site::BlueprintNo,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let _call = in_call("blueprint-writes.comment");
        let given = marked(vec![no.clone(), body.clone()], &markers);
        self.wrote(routes::write_methods::BLUEPRINT_COMMENT, given, |w| {
            writes_blueprints::comment(w, &no, &body, &markers)
        })
    }

    fn edit_comment(
        &self,
        id: wit_site::CommentId,
        body: String,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let _call = in_call("blueprint-writes.edit_comment");
        let given = marked(vec![id.clone(), body.clone()], &markers.set);
        self.wrote(routes::write_methods::BLUEPRINT_EDIT_COMMENT, given, |w| {
            writes_blueprints::edit_comment(w, &id, &body, &markers, &since)
        })
    }
}
