### Changes

- The status table tells a request GitHub refuses for its content
  (422 Validation Failed, 400 Bad Request) as the ports'
  `Refused(Invalid)`, the refusal for content, where it before told it
  as an answer that cannot be read.
- The status table reads a 301, should one reach it, as the ports'
  `Conflict(Lost::Elsewhere)`, "moved to another project", where it
  before read it as an answer that cannot be read. Through the
  factory's host none reaches it: the host follows a read's redirect
  only onto a route of the call in flight and refuses any other once
  sent, which the plugin reads as `Unavailable`. A REST read of an
  issue moved to another repository, which GitHub redirects to a
  `/repositories/` path no route names, is therefore told as
  unavailable, not as moved.
- A check run whose App no longer exists (the site answers
  `"app": null`) is kept: the run reads as no run of any standing App,
  and the list beside it stays readable, where it before made the
  whole checks list unread.
- A ticket closed by a project board (the closing event answers a
  `ProjectV2` closer, or no actor) is read, not lost: the ticket is
  closed and its closer is the ports' `Closer::Unknown`, where the
  reading before held the entry unread.
- A comment whose last editor deleted their account (the answer names
  the last edit and withholds the editor) reads as the site's ghost,
  the account a gone editor leaves behind, where the edits page
  before told the whole page as disagreeing with itself.
- An installation that belongs to an enterprise (GitHub's enterprise
  account, a slug and no login), or whose account is null, is left out
  of the App's installations and the list beside it stays readable,
  where it before made the whole facts of the App unread; an
  enterprise's slug is never told as an organisation's login.
- The App's installations past GitHub's first page of thirty (a Link
  holding a next page) read as the ports' `Unread(Cut)`, where the
  first thirty were before told as all of them. Past thirty
  installations the list is cut and nothing is assumed: an App
  installed more than thirty times gets no facts at all until the
  list is paged.
- A waiting list the site promises more of (a Link holding a next page
  beside the thirty it answers by default) reads as the ports'
  `Unread(Cut)`, past the cap: a wait beyond the answered page is
  never told as gone, and nothing is sent on a half-read list.
- A wait or a parent in another repository is held by owner, name and
  number together, not by the number alone, read from the
  `repository` object or the `repository_url` GitHub gives the issue,
  a url cut by its fixed shape from its end, so a repository named
  `issues` or one owned by the login `repos` keeps its own waits:
  a waiting member or a parent the site names in another repository
  no longer matches a local number, where it before could tell a wait
  as already there or a parent as already held. A waiting member whose
  repository reads in no shape GitHub gives is left out alone, and the
  list stands.
- An archived label (GitHub's `archived_at` set) no longer counts as
  ready: the bring asks the site for it afresh, and the one `PATCH`
  that puts it back un-archives it (`archived` false), where an
  archived label of the right name, colour and text before stood left
  as held.
- A login of an Enterprise Managed Users member, `handle_shortcode`
  on github.com, is a login, where every underscore was before
  refused as no login before any request.
- A recent list or a count narrowed to a milestone asks the search by
  the milestone's title, the word the site's own search takes, the
  filter's number resolved against the site's milestones first (the
  milestones route listed in both reads' entries of the methods map,
  as the host asks of every route a call sends); an
  unknown target is the ports' `NotFound` told before the search asks,
  where the string before sent `milestone:<number>`, which the search
  reads as the title of a milestone no project has.
- The open work (`board.open_work`) lists in its entry two documents
  it asks, `IssueEventsLast` for a busy ticket and `OneTicketNotes` for
  the notes of any ticket, which the host would before have refused, so
  the open work could not be read whole. This widens that
  method's entry by those two routes; the fault was older than this
  change and was found by its new law that holds every request to the
  entry of its call.
