### Changes

- The open work of the board reads an open issue with a long history of marks and titles: its events and its notes are read in documents of their own after the queue's last page. What is read for one issue, and for all such issues in one read, has a limit. An issue past it is given as unread, never as whole, and every other issue of the queue is still answered
- A part of one issue that is refused, or that the time or the rate limit of the read leaves no room for, leaves that issue unread, and the rest of the open work is answered beside it. The reason is in the reports of the read. A refusal of the queue's own document still ends the read, and so does GitHub's answer that the App is signed out or denied. When that answer comes to the read of a single issue, the log names the issue
- The newest events of one ticket, asked by `tickets.history` and by the ticket read with a window of history, are read with the issue's number on every page
- A 403 that carries `retry-after`, or GitHub's earlier words for a secondary limit, is read as a rate limit, not as a denied access
