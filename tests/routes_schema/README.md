# tests/routes_schema/

A byte copy of the host's route table schema,
`api/adapter-routes.schema.json` from tehas-factory, from the commit
that let a variable carry `words` rows, its rows objects that each name
a kind the caller's rule makes, by the word the call gives it, and the
site's word it stands for, taken for tehas-app/tehas-plugin-github#230.
It still carries a few of our own words taken ahead of the factory: a
route variable says who gives its value with one word of a closed list
that holds `adapter`, `carried` since
tehas-app/tehas-plugin-github#208, and `taken` and `holder` since
tehas-app/tehas-plugin-github#131, the words the rows of the credential
ports spell, beside the factory's `instance`, `argument` and `intent`;
a variable takes its value under another of the call's words with a
`from` word; a variable's name may hold a hyphen, the words
`{client-id}`, `{client-secret}` and `{account-login}` spelling theirs;
and a variable's type may name `cursor`, the page mark's word. The
factory lets a variable carry no rows as it lets it carry none, and the
copy keeps our own rule that a list of rows never stands empty; the
factory lets a method carry `app` or `taken` as the class of its
credential, and the copy keeps our own rule that a method carries the
factory's, the person's or none, until a served method asks otherwise.
`tests/test_methods.py` reads `src/routes.json` against the copy, so
the table and its `methods` map are held to the host's own words here,
not first at the host's vetting. The manifest's `adapter.reach` says
which routes may stand at all, and `tests/test_methods.py` reads the
table's paths against it.

The test pins the copy's sha256. Do not edit the copy. To take a newer
one, copy the file again from tehas-factory, move the pin in
`tests/test_methods.py`, and name the issue that changed it; when the
factory's own copy carries the reach's variable words, take it in place
of the additions above.
