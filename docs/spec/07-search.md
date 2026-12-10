# 07 — Search (SRC)

Covers how a query is typed, which engine answers it (the provider's own search, Riffle's local index, or both), the operator language, unified search across accounts, saved searches, and the keyboard flow.

## Context

Patrick searches mail to find a specific thing: an invoice, the email with the API key, the contract a client sent, the last deploy failure. He already knows Gmail's operators (`from:`, `has:attachment`, `newer_than:`) and Superhuman's `/` to search. Two gaps in today's tools:

1. **Search is per account.** Gmail web and Superhuman search one account at a time. Finding "the invoice from Xero" means guessing which inbox it went to.
2. **Search needs the network.** Gmail search on a plane returns nothing.

VISION.md puts server-side search in the MVP ("Gmail search parity for free") and local full-text search later. This file specifies both, so the MVP's query path is built in a way the local index can join without a rewrite.

## Two engines, one query

**Provider-native search.** The query goes to each account's server.

- Gmail: `users.messages.list` and `users.threads.list` take a `q` parameter that supports most of the same syntax as the Gmail search box ([Gmail API guide](https://developers.google.com/gmail/api/guides/filtering); operators listed at [Gmail Help](https://support.google.com/mail/answer/7190?hl=en)).
- Microsoft Graph: `$search` on messages takes KQL property restrictions such as `from:`, `subject:` and `hasAttachments:`, defaults to from, subject and body, and returns at most 1,000 results ([Microsoft Learn](https://learn.microsoft.com/en-us/graph/search-query-parameter)).
- IMAP: `SEARCH` / `UID SEARCH` criteria (RFC 3501), with Gmail's `X-GM-RAW` extension when the server is Gmail.
- JMAP: `Email/query` filters (RFC 8621).

Strengths: complete (covers all mail on the server, not just what Riffle has cached), and the result set matches what Patrick sees in Gmail web and on his phone.

**Local index.** A [tantivy](https://github.com/quickwit-oss/tantivy) index over the messages Riffle has cached. Tantivy is an embeddable Rust library in the Lucene style with BM25 ranking, phrase queries, faceting and incremental indexing ([docs.rs](https://docs.rs/crate/tantivy/)). It is used for mail by other Rust projects, for example the RusMES mail server's search crate ([rusmes-search](https://docs.rs/crate/rusmes-search/0.1.2)).

Strengths: works offline, answers as you type (milliseconds), searches across every account in one query, and supports Riffle's own fields (`class:`, `account:`, agent labels).

**How they combine.**

| State | Behaviour |
|---|---|
| Online, MVP (no local index yet) | Fan the query out to every account's provider in parallel; stream and merge results by date. |
| Online, local index present | Local results paint first (as you type); provider results arrive and merge in, de-duplicated by provider message ID. Provider results are authoritative for completeness. |
| Offline | Local results only, with a banner: "Offline — searching mail cached since <date>". |
| An account's search fails | Results from the other accounts show; the failing account shows an error chip with the reason and a retry key. |

## Query language

Riffle's query language **is Gmail's**, with three Riffle extensions. Patrick already knows it, and the Gmail API accepts it as is, so the main path needs no translation.

**Gmail operators supported everywhere Riffle can support them:** `from:`, `to:`, `cc:`, `bcc:`, `subject:`, `label:`, `in:` (`inbox`, `sent`, `drafts`, `anywhere`, `trash`, `spam`), `is:` (`unread`, `read`, `starred`, `important`), `has:` (`attachment`, `drive`, `document`, `spreadsheet`, `pdf`), `filename:`, `larger:`, `smaller:`, `after:`, `before:`, `older_than:`, `newer_than:`, `list:`, `deliveredto:`, `rfc822msgid:`, `category:`, quoted phrases, `-` for NOT, `OR` and `{ }` for OR, parentheses for grouping, and `AROUND`.

**Riffle extensions** (stripped before the query goes to a provider and applied by Riffle):

| Operator | Meaning |
|---|---|
| `account:<name or address>` | Restrict to one or more accounts. With a single account, only that provider is queried. |
| `class:critical`, `class:important`, `class:notifications`, `class:marketing` | The four mail classes from `03-inbox-triage.md`. |
| `agent:<client name>` | Messages an agent labelled, summarised or drafted for, from the audit log. |

**Translation for non-Gmail providers.** A translator maps the parsed query to Graph KQL, IMAP `SEARCH` keys and JMAP filters. Operators a provider cannot express (Graph has no `AROUND`; IMAP has no `category:`) are dropped from the server query, applied locally to the results where the data exists, and shown as a chip: "`AROUND` not supported on Outlook — applied to cached mail only".

**Parsing.** One parser produces an AST that every engine consumes: the Gmail pass-through re-serialises it (with Riffle extensions removed), the translators map it, and the local engine compiles it to a tantivy query. A query that fails to parse is shown with the error position underlined and is never sent.

## Local index design

**What is indexed (immutable content).** From, to, cc and bcc (addresses and display names), subject, body text (HTML converted to text), attachment file names, `List-Id`, account, provider message and thread IDs, date, size, has-attachment, the mail class at index time. Extracted text from PDF and document attachments is added later (see `06-attachments.md`).

**What is not indexed (mutable state).** Labels, read, starred, inbox membership and snooze change all the time. Tantivy documents are immutable, so changing a field means deleting and re-adding the document. Riffle keeps mutable state only in the SQLite store and joins it at query time: tantivy returns candidate message IDs with scores, SQLite filters them by `label:`, `is:` and `in:`, and the results are ordered. Re-indexing a message body because a label changed would be wasteful.

**Where it lives.** A directory beside the SQLite store in Riffle's app data, under the same at-rest protection as the store (see `15-security-privacy.md`). It is derived data: deleting it triggers a rebuild from the store, in the background, with search falling back to provider-only until it completes.

**Coverage.** The index covers what the store has cached. The sync window is set in `14-platform-architecture.md`; search shows the covered range in offline mode and when a query's date range falls outside it.

**Account removal.** Removing or revoking an account deletes its documents from the index in the same operation that wipes its local data.

## Saved searches

Any query can be saved with a name. Saved searches appear in the sidebar under "Searches" with an unread count, are reachable from the command palette, and can be bound to a key (`09-keyboard-commands.md`). They are stored in Riffle's settings, not as Gmail filters, because a saved search changes nothing in the mailbox and so does not conflict with VISION's "no local-only triage state" principle. A saved search can be pinned as a split in the inbox (as Superhuman's custom splits do). Agents can list and run saved searches over MCP as read-only views.

## Search UX

Modelled on Superhuman, where `/` opens search and common operators are shown beside the box ([Superhuman Help](https://help.superhuman.com/hc/en-us/articles/40183187164051-Search)), and on Linear's palette feel.

- **`/` opens search** from any list or the reader. The current view is remembered.
- **As you type**, local results update on every keystroke (once the index exists); provider results update 300 ms after the last keystroke, cancelling the previous request.
- **Autocomplete** for operators (typing `fr` offers `from:`), for addresses after `from:`/`to:` (from contacts and recent senders, across accounts), for labels after `label:`, for accounts after `account:`, and for dates after `after:`/`before:` (accepting `yesterday`, `last week`, `march`).
- **Recent searches** appear when the box is empty; `↑`/`↓` pick one.
- **Results are a normal message list.** Every triage key (`E`, `S`, `U`, `J`/`K`) works on results. Each row shows its account marker.
- **Matched terms are highlighted** in result snippets and in the reader when a result is opened.
- **`Esc`** closes search and returns to the previous view with its selection intact.
- **Find in thread** (`⌘F` in the reader) searches the open thread's text, including collapsed messages and quoted text, which it expands to show the match.
- **Scope chips** above the results show which accounts answered, which are still loading, which failed, and which engine (server, local) contributed.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Query language | Gmail syntax plus `account:`, `class:`, `agent:` | A new Riffle syntax: Patrick and Gmail already speak this one, and the main provider accepts it unchanged. Graph KQL as canonical: weaker than Gmail's and unfamiliar. |
| MVP engine | Provider-native, fanned out across accounts | Local index in MVP: VISION puts it later, and provider search gives full coverage on day one. |
| Local engine | tantivy | SQLite FTS5 ([sqlite.org](https://sqlite.org/fts5.html)): one file and transactional with the store, which is attractive, but weaker ranking and no built-in fuzzy matching or faceting; mail search needs ranking that weighs subject and sender over body text. VISION's architecture sketch shows "SQLite+FTS"; this file replaces that with tantivy for content plus SQLite for state. |
| Mutable state in index | Kept in SQLite, joined at query time | Storing labels in tantivy: every label change deletes and re-adds the whole message document. |
| Saved searches | Riffle settings | Gmail filters: they act on mail (apply labels, skip inbox) rather than just finding it. Labels: would create local-only meaning inside Gmail. |
| Merging online results | Local first, provider authoritative, de-duplicated | Provider only when online: slow as you type. Local only when indexed: misses mail outside the sync window. |

## Limitations and how they are overcome

- **Gmail API search differs slightly from Gmail web.** The API cannot do thread-wide matching that the web UI does, and a `from:` search for a primary address may miss mail sent from an alias ([Gmail API guide](https://developers.google.com/gmail/api/guides/filtering)). Mitigation: Riffle searches threads with `users.threads.list` for the thread view, and expands `from:me` to the account's send-as aliases from `users.settings.sendAs`.
- **`q` cannot be used with the `gmail.metadata` scope** ([users.messages.list](https://developers.google.com/gmail/api/reference/rest/v1/users.messages/list)). Riffle requests a scope that allows it (see `02-accounts-providers.md`).
- **Graph returns at most 1,000 results per `$search`**, sorted by date ([Microsoft Learn](https://learn.microsoft.com/en-us/graph/search-query-parameter)). Riffle shows "showing newest 1,000" for that account and suggests narrowing with a date. A third-party guide reports `$search` cannot be combined with `$filter` or `$orderby` ([Nylas guide](https://cli.nylas.com/guides/microsoft-graph-mail-query)); Riffle applies those parts locally.
- **Provider indexes are eventually consistent.** A message that arrived seconds ago may not appear in server results. The local index (once present) covers it; before then, Riffle also matches the query against messages synced in the last five minutes.
- **The local index only knows cached mail.** The offline banner states the covered range; online, provider results fill the gap.
- **Translation to IMAP and Graph is lossy.** Unsupported operators are shown as chips rather than silently ignored.

## References

- Gmail API search and filtering: https://developers.google.com/gmail/api/guides/filtering
- Gmail users.messages.list: https://developers.google.com/gmail/api/reference/rest/v1/users.messages/list
- Gmail search operators: https://support.google.com/mail/answer/7190?hl=en
- Microsoft Graph $search: https://learn.microsoft.com/en-us/graph/search-query-parameter
- Graph mail query notes (third party): https://cli.nylas.com/guides/microsoft-graph-mail-query
- tantivy: https://github.com/quickwit-oss/tantivy — docs: https://docs.rs/crate/tantivy/
- rusmes-search (tantivy for mail): https://docs.rs/crate/rusmes-search/0.1.2
- SQLite FTS5: https://sqlite.org/fts5.html
- Superhuman search: https://help.superhuman.com/hc/en-us/articles/40183187164051-Search
- RFC 3501 (IMAP SEARCH): https://www.rfc-editor.org/rfc/rfc3501 — RFC 8621 (JMAP Mail): https://www.rfc-editor.org/rfc/rfc8621

## Requirements

- **REQ-SRC-01** `/` opens the search box from any message list or the reader, and `Esc` closes it and restores the previous view with its selection.
  Acceptance: From the inbox with the fifth row selected, `/` then `Esc` returns to the inbox with the fifth row still selected.
- **REQ-SRC-02** A query is sent to every connected account's provider in parallel and results are merged into one list ordered by date, each row marked with its account.
  Acceptance: With three test accounts each holding a message matching `subject:riffle-test`, the search returns all three in date order with three different account markers.
- **REQ-SRC-03** For Gmail accounts, the query with Riffle extensions removed is passed to the `q` parameter unchanged.
  Acceptance: A request log for `from:xero.com has:attachment newer_than:30d account:deverge` shows `q=from:xero.com has:attachment newer_than:30d` sent only to the Deverge account.
- **REQ-SRC-04** `account:`, `class:` and `agent:` are applied by Riffle and never sent to a provider.
  Acceptance: Request logs for queries using each of the three operators contain none of them, and the results are filtered correctly against a seeded store.
- **REQ-SRC-05** A failing account search shows an error chip with the reason and a retry action, while other accounts' results display normally.
  Acceptance: With one account's token revoked, a search shows results from the other accounts and an error chip for the revoked account naming the auth failure.
- **REQ-SRC-06** Results stream in as each account answers, and the first account's results appear without waiting for the slowest.
  Acceptance: With one account's responses delayed 3 s in a test proxy, the other accounts' results are visible within 1 s.
- **REQ-SRC-07** A query that does not parse is not sent, and the error position is underlined in the search box.
  Acceptance: Typing `from:(alice` shows an underline at the unclosed parenthesis and produces no network request.
- **REQ-SRC-08** For Microsoft Graph accounts the parsed query is translated to `$search` KQL, and operators Graph cannot express are listed in a chip and applied locally where data exists.
  Acceptance: `subject:invoice AROUND 3 overdue` against a Graph test account sends `$search="subject:invoice"` and shows a chip naming `AROUND`.
- **REQ-SRC-09** Operator autocomplete offers operators, addresses after `from:`/`to:`, labels after `label:`, and accounts after `account:`.
  Acceptance: Typing `fr` offers `from:`; typing `from:pat` offers addresses containing "pat" from all accounts; typing `label:` lists labels.
- **REQ-SRC-10** Recent searches (last 20) appear when the search box is empty and can be chosen with arrow keys and `Enter`.
  Acceptance: After running three searches, opening the empty box lists them newest first, and `↓ Enter` re-runs the second.
- **REQ-SRC-11** Search results support every triage and navigation key that the inbox supports.
  Acceptance: In a result list, `J`, `K`, `E`, `S` and `U` behave as in the inbox, and `E` removes `INBOX` from the selected message on Gmail.
- **REQ-SRC-12** Matched terms are highlighted in result snippets and in the reader when a result is opened.
  Acceptance: Searching `quarterly report` and opening a result highlights both words in the snippet and in the message body.
- **REQ-SRC-13** `⌘F` in the reader finds text within the open thread, including collapsed messages and quoted text, expanding them to show each match.
  Acceptance: In a thread where the term appears only in a collapsed earlier message's quote, `⌘F` finds it and expands that message and quote.
- **REQ-SRC-14** The local index uses tantivy and stores immutable message content only; labels and flags are read from the SQLite store at query time.
  Acceptance: Changing a label on 1,000 indexed messages causes zero index writes, verified by the index's segment count and write metrics, and `label:` queries reflect the change immediately.
- **REQ-SRC-15** When the local index exists, local results appear within 50 ms (p95) of each keystroke on an index of 500,000 messages.
  Acceptance: A benchmark replaying 200 typed queries against a 500,000-message synthetic index on an M1 reports p95 below 50 ms.
- **REQ-SRC-16** When online with a local index, local and provider results merge without duplicates, keyed on the provider message ID.
  Acceptance: A query matching 10 messages present both locally and on the server returns 10 rows, not 20.
- **REQ-SRC-17** When offline, search answers from the local index and shows a banner with the date from which mail is cached.
  Acceptance: With the network disabled, a query returns local results and the banner text includes the oldest cached message date.
- **REQ-SRC-18** The local index can be deleted and rebuilt from the store in the background, with provider-only search available during the rebuild.
  Acceptance: Deleting the index directory and relaunching starts a rebuild with progress shown, searches during it return provider results, and after it completes local results return.
- **REQ-SRC-19** Removing or revoking an account deletes all of its documents from the local index.
  Acceptance: After removing a test account, a query for a phrase unique to that account's mail returns no results with the network disabled.
- **REQ-SRC-20** Any query can be saved with a name, appears in the sidebar with an unread count, and is reachable from the command palette.
  Acceptance: Saving `from:github.com is:unread` as "GitHub" adds a sidebar entry whose count equals the number of matching unread messages, and the palette lists "GitHub".
- **REQ-SRC-21** A saved search can be pinned as an inbox split.
  Acceptance: Pinning the "GitHub" saved search shows a split tab in the inbox listing exactly its results.
- **REQ-SRC-22** Gmail `from:me` queries are expanded to include the account's send-as aliases.
  Acceptance: For an account with an alias, `from:me` returns a message sent from the alias that a plain `from:<primary>` Gmail API query misses.
- **REQ-SRC-23** Messages synced in the last five minutes are matched locally and merged into provider results, even before the local index exists.
  Acceptance: A message delivered 10 seconds before searching for its unique subject appears in the results on an MVP build with no local index.
- **REQ-SRC-24** Agents can run searches over MCP using the same query language, restricted to the accounts the client is scoped for.
  Acceptance: An MCP client scoped to one account runs `subject:riffle-test` and receives only that account's match, and `account:` naming another account returns no results.
