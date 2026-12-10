# 03 — Inbox and triage (TRI)

Status: draft for review, 2026-12-10. Depends on `01-user-and-principles.md` (the four mail classes and the principles). Keys named here are the proposed defaults; `09-keyboard-commands.md` owns the final keymap and conflict checks.

## Context

Triage is the core loop of Riffle: open the app, see what needs Patrick across every account, clear it by keyboard, and close the app at inbox zero. Superhuman proved the loop (`E` to mark done, an Important split, nothing in the way). HEY proved that most mail should never reach the main view at all (Screener, Feed, Paper Trail). Riffle combines the two across several accounts, and adds a deterministic classifier plus an optional agent.

The four mail classes from `01-user-and-principles.md` drive everything here:

| Class | Short name | View | Label (Gmail) |
|---|---|---|---|
| 1 Critical | Critical | Critical band, pinned at the top of every inbox view | `riffle/class/critical` |
| 2 Important notification (and person-to-person mail) | Important | Important | `riffle/class/important` |
| 3 Unimportant notification | Notifications | Other › Notifications | `riffle/class/notification` |
| 4 Marketing and announcements | Marketing | Other › Marketing | `riffle/class/marketing` |

### Views

```
┌ Sidebar ───────────────┐ ┌ List ───────────────────────────────────────┐
│ Inbox (unified)     12 │ │ ▲ CRITICAL (2)  ─ pinned band, accent edge  │
│   Important          7 │ │   Deverge · DocuSign · Contract to sign     │
│   Other             41 │ │   Personal · Google · New sign-in, Windows  │
│     Notifications   33 │ │ ─────────────────────────────────────────── │
│     Marketing        8 │ │ Important (7)                               │
│ Screener             3 │ │   Client A · GitHub · Review requested #812 │
│ Starred                │ │   Deverge · Vercel · Production deploy fail │
│ Snoozed                │ │   ...                                       │
│ Muted                  │ └─────────────────────────────────────────────┘
│ ── Accounts ──         │   footer: E done · S star · Z snooze · U undo
│ ● Personal             │
│ ● Deverge              │
│ ● Client A        ⚠    │
└────────────────────────┘
```

- **Inbox (unified)** shows the Critical band, then the Important view. This is the default view and the frames `Window — Unified Inbox` and `Window — Critical Lane` in the design manifest.
- **Other** shows classes 3 and 4 together, with **Notifications** and **Marketing** as sub-views (frame `Window — Notifications Lane`).
- **Screener** holds first-time senders awaiting a decision (frame `Window — Screener`).
- **Starred, Snoozed, Muted** are label views.
- **Accounts** filter any view to one account.

### Gmail effect of each action

| Action | Key | Gmail effect | Reversal |
|---|---|---|---|
| Done | `E` | `threads.modify` remove `INBOX` | add `INBOX` |
| Star | `S` | toggle `STARRED` on the latest message | toggle back |
| Snooze | `Z` | add `riffle/snoozed`, remove `INBOX`; due time stored (see TRI-21) | remove `riffle/snoozed`, add `INBOX` |
| Mute | `Shift-M` | add `riffle/muted`, remove `INBOX` | remove `riffle/muted`, add `INBOX` |
| Reclassify | `C` then `1`–`4` | replace `riffle/class/*` | restore previous class label |
| Screen in / out | `Y` / `N` in Screener | remove `riffle/screener`; screened-out also removes `INBOX` and adds `riffle/screened-out` | restore labels |
| Undo | `U` (also `Cmd-Z`) | reverses the last action above | n/a |

For Microsoft 365 and IMAP accounts (later tiers, see `02-accounts-providers.md`) the same actions map to: Done = move to Archive; Star = flag; class, snooze and mute = categories (Graph) or keywords (IMAP) with the same names.

## How classification works

Classification runs on every new message during sync, before the message is shown, so a message never appears in one view and then jumps to another because of the deterministic layer. It is a fixed pipeline; the first stage that returns a class wins.

| Order | Stage | Source of decision | Examples |
|---|---|---|---|
| 1 | **User override** | The user reclassified this thread | `C 1` on a thread |
| 2 | **User rules** | Rules in Settings › Inbox & Triage, matched on account, from address or domain, to/alias, subject, List-Id, any header | `List-Id: <ci.example.github.com>` → Notifications |
| 3 | **Sender memory** | The class the user last chose for this sender or List-Id, when they ticked "always for this sender" | Reclassifying a Substack issue to Marketing with "always" |
| 4 | **Critical detectors** | Shipped detector packs (data files, editable) for security, money, legal | Google/Microsoft/GitHub/Apple sign-in and password alerts; DocuSign and Adobe Sign envelopes; Stripe/Xero "payment failed", "overdue"; ATO notices |
| 5 | **Notification packs** | Shipped packs for common services, reading service-specific headers | GitHub `X-GitHub-Reason: review_requested` or `assign` or `mention` → Important; `ci_activity`, `push`, `subscribed` → Notifications. Vercel/Netlify/Fly "deploy failed" → Important; "deployed" → Notifications |
| 6 | **Agent** | A registered MCP agent applied an `ai/class/*` label | Bob decides a vendor mail is an invoice → Important |
| 7 | **Header heuristics** | Standard headers and Gmail categories | `List-Unsubscribe` with `Precedence: bulk` or `CATEGORY_PROMOTIONS` → Marketing; `Auto-Submitted: auto-generated`, `List-Id`, `Precedence: list`, `CATEGORY_UPDATES`, `CATEGORY_SOCIAL`, `CATEGORY_FORUMS`, or a `noreply`/`no-reply` sender → Notifications |
| 8 | **Default** | None of the above | Mail with no list or bulk headers from a screened-in sender → Important; anything else → Notifications |

Rules about this pipeline:

- **Critical detectors require authentication.** A detector match counts only when DKIM passes with a domain aligned to the detector's sender domain (per Gmail's `Authentication-Results`, re-verified with `mail-auth`). A match that fails alignment is classed Important and flagged "looks like a security alert but failed authentication" in the row and the metadata panel.
- **Agents sit below user rules and detectors.** An agent may raise a message's class (for example Notifications → Critical) at any time, but may not lower a class set by stages 1–5. This stops a hostile email from instructing an agent to bury a real security alert.
- **Agent results can arrive late.** If an agent reclassifies a message after it is shown, the row moves with a short "moved by Bob" marker, and never while the row is selected or under the pointer.
- **The class is written to Gmail** as a `riffle/class/*` label (hidden from Gmail's label list with `labelListVisibility: labelHide`, visible in Gmail search), so every device running Riffle and every agent agrees, and Gmail search `label:riffle-class-critical` works on the phone.
- **Gmail's own `IMPORTANT` marker** is used only at stage 8: unclassified mail carrying `IMPORTANT` is classed Important. It never overrides stages 1–7, because Gmail marks much CI mail as important.

## Screener

Modelled on HEY's Screener. A **first-time sender** is an address (or, for mailing lists, a List-Id) that has never appeared in the user's Sent mail, has no prior Screener decision, and is not matched by a user rule.

- On first connection, Riffle seeds the screened-in list from the last 24 months of Sent mail for that account (recipients of anything the user sent), so the Screener starts small.
- A first-time sender's message gets `riffle/screener` and stays in Gmail's `INBOX`. Riffle shows it only in the Screener view, not in Important or Other. Keeping `INBOX` means the Gmail phone app still shows it, so nothing is lost if Riffle is not running.
- **Critical bypasses the Screener.** A message classed Critical by an authenticated detector appears in the Critical band even from a first-time sender, with a "new sender" marker.
- Screening in (`Y`) asks which class this sender's future mail should default to (Important by default; `2`/`3`/`4` pick another), like HEY's Imbox/Feed/Paper Trail choice.
- Screening out (`N`) removes `INBOX` from the sender's existing mail, adds `riffle/screened-out`, and does the same automatically for that sender's future mail at sync. Screened-out mail is still in All Mail, search and the Screened Out view.
- Screener decisions are stored per account in the local store and mirrored to a Riffle-owned settings label message (see Limitations) so they survive a reinstall.

## Inbox zero

When a view has no messages, it shows a calm empty state: the view name, "Nothing here", the time of the last successful sync for each account in view, and any account that is not healthy. No illustration, no celebration. If the Critical band is empty it collapses to a one-line "No critical mail" marker so the user knows it was checked, not hidden.

## Design decisions

| Decision | Chosen | Rejected options and why |
|---|---|---|
| Done semantics | Remove `INBOX` (archive), matching Superhuman | `riffle/done` label that leaves mail in Gmail's inbox: Gmail on the phone would never reach zero and the two clients would disagree. *Awaiting Patrick's confirmation, see VISION.md* |
| Class storage | `riffle/class/*` labels on Gmail | Local-only class: breaks "server is the source of truth", and agents on another machine would disagree. Gmail's own categories: cannot be created or renamed, and they do not separate urgent from noise |
| Critical presentation | A pinned band above every inbox view | A separate Critical tab: a tab can be ignored, which is the failure this class exists to prevent. Notifications alone: transient |
| Other split | Notifications and Marketing as sub-views of Other | Two top-level views: adds a key and a sidebar row for mail the user wants to ignore. One merged Other only: loses the bulk-clear of marketing |
| Classifier order | User > rules > memory > detectors > packs > agent > headers > default | Agent first: makes the deterministic layer advisory, and opens prompt-injection demotion. Headers first: a newsletter from a client contact would outrank a user rule |
| Screener default | On, seeded from Sent mail | Off by default: Patrick's mail is mostly machine mail from new senders, so this loses most of the benefit. On without seeding: hundreds of decisions on day one |
| Screener effect | Keep `INBOX`, add `riffle/screener` | Remove `INBOX` like HEY: unscreened mail, possibly from a new client, would disappear from the phone too |
| Undo model | Local action stack replaying inverse label changes | Provider history rollback: Gmail has no transactional undo. Confirmation dialogs: slow, and the opposite of Superhuman's feel |
| Snooze and mute | Riffle labels plus local enforcement | Gmail's native snooze and mute: not available through the public Gmail API |

## Limitations and how they are overcome

| Limitation | Effect | How Riffle overcomes it |
|---|---|---|
| The public Gmail API exposes no snooze and no mute | Gmail web and the phone do not treat Riffle's snoozed or muted threads natively | `riffle/snoozed` and `riffle/muted` labels carry the state to every device; Riffle enforces them at sync. While no Riffle instance runs, a muted thread's new message stays in Gmail's inbox until the next sync removes it. An always-on worker (later milestone) closes this gap |
| Snooze due times have no server field | The due time lives in the local store | The due time is also written into the snoozed label's companion record (one hidden state message per account, labelled `riffle/state`, holding snooze due times and Screener decisions as JSON), so a second machine or reinstall recovers it; if lost, the thread returns at the next launch, never later |
| Rules run only while Riffle runs | Classification lags when the Mac is asleep | On wake, a backlog sync classifies everything before showing the list; rules expressible as Gmail filters (from, to, subject, `list:`) can optionally be mirrored to Gmail filters so they run server-side (needs the `gmail.settings.basic` scope; off by default, decision for Patrick) |
| Deterministic classification misfiles some mail | A critical item could fall into Notifications | Detectors are tuned for recall; the Other view shows a "possibly critical" marker for unclassified mail containing money, legal or security keywords; reclassify teaches the sender in one keystroke |
| Gmail rate limits (250 quota units per user per second) | Bulk done of thousands of messages is throttled | Bulk actions use `messages.batchModify` in batches of 1,000 message IDs, are applied optimistically, and show progress |
| Thread-level vs message-level labels | A new message in a done thread comes back to the inbox | That is the intended behaviour, as in Gmail and Superhuman, except for muted threads |

## Requirements

- **REQ-TRI-01** The default view is a unified inbox that merges inbox mail from all connected accounts into one list sorted by most recent message time.
  Acceptance: With three accounts each holding inbox mail, the default view lists threads from all three interleaved in descending order of latest message time.
- **REQ-TRI-02** Each row in any list shows the account it belongs to as an account colour marker and the account's short name.
  Acceptance: In a list containing threads from three accounts, every row shows a colour marker and short name matching its account in Settings › Accounts.
- **REQ-TRI-03** Any view can be filtered to a single account, or a chosen subset of accounts, from the sidebar or by keyboard, and the filter persists across launches.
  Acceptance: Selecting one account in the sidebar shows only that account's threads in Important, Other and Screener; after quitting and relaunching, the same filter is active and shown in the toolbar.
- **REQ-TRI-04** Critical mail appears in a pinned band at the top of the unified inbox and every account-filtered inbox, above Important, with a distinct accent edge and count.
  Acceptance: A critical message is visible at the top of the inbox list without scrolling when 500 other inbox threads exist, and the band header shows the critical count.
- **REQ-TRI-05** The Important view shows inbox threads of the Important class (important notifications and person-to-person mail), plus any starred inbox thread of a non-critical class.
  Acceptance: A starred marketing thread and an unstarred important thread both appear in Important; an unstarred notification thread does not.
- **REQ-TRI-06** The Other view shows unimportant notifications and marketing, with Notifications and Marketing available as sub-views that each list only their class.
  Acceptance: Opening Other lists classes 3 and 4 together; opening Other › Marketing lists only class 4 threads; opening Other › Notifications lists only class 3 threads.
- **REQ-TRI-07** Each new message is classified by the ordered pipeline (user override, user rules, sender memory, critical detectors, notification packs, agent, header heuristics, default), and the first stage that decides sets the class.
  Acceptance: A test suite of 100 fixture messages, each designed to be decided by a specific stage, produces the expected class and deciding stage for all 100.
- **REQ-TRI-08** The deterministic classification stages complete before a new message is shown in any list.
  Acceptance: Across a sync of 1,000 new fixture messages, no message is rendered in a list before its class is assigned, verified by an instrumented build that logs render-before-classify events (zero expected).
- **REQ-TRI-09** Header heuristics read at least `List-Id`, `List-Unsubscribe`, `Precedence`, `Auto-Submitted`, the sender local part (`noreply` variants) and Gmail category labels.
  Acceptance: Fixture messages carrying each header alone produce the class given in the pipeline table: `List-Unsubscribe` with `Precedence: bulk` gives Marketing, and `Auto-Submitted: auto-generated` gives Notifications.
- **REQ-TRI-10** Critical detector and notification packs are data files shipped with the app, editable and extendable by the user, and include at least GitHub, Google, Microsoft, Apple, Stripe, Xero, DocuSign, Vercel and the Australian Taxation Office.
  Acceptance: The packs directory contains one file per listed service; adding a new pack file with a sender and subject pattern reclassifies matching fixture mail without rebuilding the app.
- **REQ-TRI-11** A critical detector match counts only when DKIM passes with a domain aligned to the detector's sender domain; otherwise the message is classed Important and flagged as a failed-authentication lookalike.
  Acceptance: A fixture Google sign-in alert with a valid aligned DKIM signature lands in Critical; the same message with the signature stripped lands in Important with the lookalike flag shown in the row.
- **REQ-TRI-12** An agent may raise a message's class but cannot lower a class set by user override, user rules, sender memory, critical detectors or notification packs.
  Acceptance: Through MCP, an agent's attempt to set a detector-classified critical message to marketing is rejected with an error and logged; its attempt to raise a notification to critical succeeds.
- **REQ-TRI-13** Agent classifications are written as `ai/class/*` labels, recorded in the audit log, and can be reverted per agent in bulk.
  Acceptance: After an agent classifies 20 messages, the audit log lists 20 entries for that agent, and "Revert all by this agent" restores all 20 to their prior classes.
- **REQ-TRI-14** The resolved class of every inbox message is stored on Gmail as exactly one `riffle/class/*` label, hidden from Gmail's label list.
  Acceptance: For any classified message, `messages.get` returns exactly one `riffle/class/*` label ID, and the label's `labelListVisibility` is `labelHide`.
- **REQ-TRI-15** The user can reclassify a thread with one key sequence (`C` then `1`–`4`) and optionally make the choice apply to all future mail from that sender or List-Id.
  Acceptance: Pressing `C 4` moves the thread to Marketing within one frame; choosing "Always for this sender" then classes the next fixture message from that sender as Marketing at stage 3.
- **REQ-TRI-16** First-time senders' messages go to the Screener view, keep Gmail's `INBOX` label, and do not appear in Important or Other until screened in.
  Acceptance: A message from a never-seen address shows only in Screener in Riffle, carries `INBOX` and `riffle/screener` in Gmail, and is absent from Important and Other.
- **REQ-TRI-17** When an account is first connected, every recipient of the account's Sent mail from the last 24 months is marked screened in.
  Acceptance: After connecting a fixture account whose Sent mail has 50 distinct recipients, a new message from any of those 50 bypasses the Screener.
- **REQ-TRI-18** Critical-class mail from a first-time sender bypasses the Screener and appears in the Critical band with a "new sender" marker.
  Acceptance: A DKIM-aligned DocuSign envelope from a never-seen sender appears in the Critical band, shows the "new sender" marker, and is absent from the Screener.
- **REQ-TRI-19** Screening in (`Y`) sets the sender's default class and moves their waiting mail into that class; screening out (`N`) removes `INBOX` from their existing and future mail and adds `riffle/screened-out`.
  Acceptance: Screening out a sender with three waiting messages removes `INBOX` from all three in Gmail; a fourth message from them arriving later never appears in any inbox view and is listed under Screened Out.
- **REQ-TRI-20** Done (`E`) removes `INBOX` from the whole thread on the provider and selects the next thread in the list.
  Acceptance: Pressing `E` on a thread removes it from the list, selects the thread below it, and within 60 seconds Gmail web shows the thread in All Mail without the Inbox label.
- **REQ-TRI-21** Snooze (`Z`) offers preset times (later today, tomorrow morning, next week, custom) and returns the thread to the inbox at the chosen time while Riffle runs, or at the next launch after the due time.
  Acceptance: Snoozing a thread for two minutes removes it from the inbox and adds `riffle/snoozed`; after two minutes it reappears at the top of its view with `INBOX` restored and `riffle/snoozed` removed.
- **REQ-TRI-22** Star (`S`) toggles `STARRED` and a starred thread appears in Important while it remains in the inbox.
  Acceptance: Starring a Notifications thread adds `STARRED` in Gmail and moves the thread to Important; unstarring returns it to Notifications.
- **REQ-TRI-23** Mute (`Shift-M`) removes the thread from the inbox and keeps any new message in that thread out of the inbox at sync, unless the new message is classed Critical.
  Acceptance: After muting a thread, a new reply to it arrives with `INBOX` removed by Riffle at the next sync and does not appear in any inbox view; a critical-class reply does appear in the Critical band.
- **REQ-TRI-24** Every triage action (done, star, snooze, mute, reclassify, screen in or out, bulk actions) applies in the UI optimistically, is queued to the provider, retries on transient failure, and reverts with a visible error if the provider rejects it.
  Acceptance: With the network disconnected, pressing `E` on five threads removes them at once and shows "5 changes waiting"; on reconnect the queue drains and Gmail reflects all five. A forced 403 reverts the affected row and shows an error banner.
- **REQ-TRI-25** Undo (`U` and `Cmd-Z`) reverses the most recent triage action, including bulk actions, and the undo stack holds at least the last 50 actions for the session across all accounts.
  Acceptance: After done, star and reclassify on three different accounts, pressing `U` three times restores all three to their prior state in Riffle and in Gmail; a toast shows what each undo reversed.
- **REQ-TRI-26** After each triage action a toast names the action and the undo key, and stays visible for at least five seconds.
  Acceptance: Pressing `E` shows "Done · U to undo" for five seconds; pressing `U` during that time restores the thread.
- **REQ-TRI-27** The user can mark every thread in the current view done with one confirmed command, and the command excludes the Critical band unless the user includes it explicitly.
  Acceptance: Running "Mark all in view done" in Other › Marketing with 200 threads clears all 200; running it in Inbox with 3 critical and 10 important threads clears the 10 and leaves the 3.
- **REQ-TRI-28** The sidebar shows, for each view and each account, the count of unread threads, and the Critical count is shown in the accent colour when greater than zero.
  Acceptance: With 2 unread critical, 7 unread important and 41 unread other threads, the sidebar shows 2, 7 and 41 against those views, and marking one critical thread done changes 2 to 1 within one frame.
- **REQ-TRI-29** The Dock badge shows the number of unread Critical plus Important threads by default, and the badge source is configurable (critical only, critical and important, all inbox, none).
  Acceptance: With 2 critical, 7 important and 41 other unread threads, the Dock badge reads 9; switching the setting to critical only changes it to 2.
- **REQ-TRI-30** An empty view shows an inbox-zero state with the view name, the last successful sync time per account in view, and any unhealthy account, and shows no illustration or celebration.
  Acceptance: Marking the last Important thread done shows "Nothing here" with per-account sync times; disconnecting one account's token adds that account's "auth needed" line to the same state.
- **REQ-TRI-31** When the Critical band is empty it collapses to a single "No critical mail" line rather than disappearing.
  Acceptance: With no critical threads, the top of the inbox list shows exactly one "No critical mail" line of row height or less.
- **REQ-TRI-32** A reclassification by an agent after a message is shown never moves the selected row or the row under the pointer, and a moved row shows which agent moved it.
  Acceptance: While a thread is selected, an agent reclassifies it; the row stays in place until selection leaves it, then moves and shows "Moved by Bob" in its view.
- **REQ-TRI-33** Every inbox message can be shown with the reason for its class, and the Other view marks unclassified messages that contain money, legal or security keywords as "possibly critical".
  Acceptance: A fixture message from an unknown bulk sender containing "final notice" and "overdue" appears in Other with a "possibly critical" marker; its metadata panel names the deciding stage.
- **REQ-TRI-34** Bulk triage actions on more than 100 threads run in provider batches within the provider's rate limits and show progress.
  Acceptance: Marking 3,000 marketing threads done completes without any 429 response going unretried, and a progress indicator reports the count applied until finished.

## References

- **Superhuman:** Split Inbox, Important/Other, `E` to mark done (archive), star as the importance signal, undo toast, snooze presets. Keys `E`, `S`, `Z`, `U`, `Shift-M` borrowed from its conventions.
- **HEY:** the Screener (Yes/No on first-time senders, choice of destination on Yes), Imbox / The Feed / Paper Trail as the model for Important / Marketing / Notifications. help.hey.com/article/722-the-screener; help.hey.com/article/759-imbox.
- **Gmail API:** labels and system categories (`CATEGORY_UPDATES`, `CATEGORY_PROMOTIONS`, `CATEGORY_SOCIAL`, `CATEGORY_FORUMS`), `threads.modify`, `messages.batchModify`, `labelListVisibility`. developers.google.com/gmail/api/guides/labels.
- **Mimestream:** label-faithful Gmail behaviour, so actions in Riffle look identical in Gmail web.
- **Spark:** Smart Inbox grouping of people, notifications and newsletters; pinned items.
- **Linear:** footer key hints, toast-with-undo, the feel of instant optimistic updates.
- **RFCs:** RFC 2919 (List-Id), RFC 2369 and RFC 8058 (List-Unsubscribe), RFC 3834 (Auto-Submitted).
