# 02 — Accounts and providers (PRV)

Status: draft for review, 2026-12-10. Source of truth: `docs/VISION.md`, `docs/GOAL-BRIEF.md`.

## Context

Patrick's mail lives in several Google accounts (personal Gmail, the Deverge Workspace, client Workspaces) and some Microsoft 365 tenants run by clients. The product promise is one inbox across all of them without friction. Riffle has no server of its own, so every provider is reached directly from the desktop app, and every account authorises Riffle with its own OAuth grant.

Providers do not share one model. Gmail has labels and threads. Microsoft Graph and IMAP have folders, and a message lives in exactly one. JMAP has mailboxes that behave like labels. Sync, identifiers, aliases and signatures differ too. This file decides which providers Riffle supports and in what order, how each one authorises, how they map onto a single internal model, and how each one stays in sync.

### The honest call on "generic"

A fully generic client (any IMAP server, any OAuth provider, zero setup) is not achievable at Riffle's quality bar, for three reasons:

1. **OAuth is per-provider, not generic.** Each provider needs its own registered client, its own scopes and its own consent rules. Google needs a client registered in Google Cloud; Microsoft needs an Entra app registration; Yahoo and AOL only issue OAuth clients to approved partners. The IETF work on OAuth for open public clients (`draft-ietf-mailmaint-oauth-public`, dynamic client registration) would fix this, but it is still a draft and only Fastmail and a few others implement it.
2. **Password IMAP is disappearing.** Google Workspace stopped accepting username-and-password sign-in for IMAP, SMTP and POP on 1 May 2025, apart from app passwords. Microsoft is switching off Basic auth for SMTP AUTH in Exchange Online by default at the end of December 2026.
3. **IMAP flattens the features Riffle is built on.** Gmail over IMAP exposes labels as folders. That breaks "Done = remove `INBOX`" and the Important split, unless the client uses Gmail's `X-GM-*` extensions, and then it is no longer generic.

So Riffle **tiers** its providers, ships **Google first**, and treats every other tier as additive. No tier may delay Tier 1.

| Tier | Provider | Transport | Auth | Ships in |
|---|---|---|---|---|
| 1 | Gmail and Google Workspace | Gmail REST API | OAuth 2.0 + PKCE, bring-your-own Google client | MVP |
| 2 | Microsoft 365 and Outlook.com | Microsoft Graph REST | OAuth 2.0 + PKCE, Entra public client | Milestone after MVP |
| 3a | Generic IMAP/SMTP (iCloud, Yahoo, self-hosted, Exchange IMAP) | IMAP4rev1/rev2 + SMTP submission | XOAUTH2/OAUTHBEARER where a client is configured, otherwise app password | Later |
| 3b | Fastmail and other JMAP hosts | JMAP (RFC 8620/8621) | Fastmail API token, or OAuth once Riffle has a registered client | Later, opportunistic ("where cheap") |

Gmail is never reached over IMAP, even after Tier 3a ships: the REST API is strictly better for labels, threads and history.

## Decisions

### D1. Tier the providers; Gmail API first

- **Chosen:** Gmail REST API for v1, behind a `Provider` trait that Graph, IMAP and JMAP implement later.
- **Rejected: IMAP for everything, Gmail included.** It is one code path, but Gmail labels become folders, threads have to be rebuilt by the client, and IMAP needs the `https://mail.google.com/` scope, which is the broadest restricted scope Google has.
- **Rejected: a hosted sync service (like Superhuman or Spark).** It would let the server hold one OAuth client and push changes. It also makes Riffle a server that stores restricted Gmail data, which needs an annual CASA assessment, and it breaks the "no server, no cloud" principle.

### D2. Bring-your-own Google OAuth client

- **Chosen:** each user creates a Google Cloud project, creates a "Desktop app" OAuth client, and pastes the client ID and secret into Riffle. Riffle ships step-by-step onboarding with deep links into the Cloud Console.
- **Why:** the scopes Riffle needs (`gmail.modify`) are **restricted**. Any app that distributes one shared client to the public needs restricted-scope verification. If the data is stored on, or sent through, a server, the app also needs a yearly security assessment (CASA) by a Google-approved assessor. A personal project used by its own owner stays outside both.
- **Publishing status:** the user's project is set to **In production** and left unverified. In **Testing**, consent and refresh tokens expire seven days after consent, and the project is capped at 100 test users. In production and unverified, the user sees an "unverified app" warning screen once per grant. That project is also limited to 100 users, which is irrelevant for one person.
- **Workspaces Patrick administers (Deverge):** the project's consent screen can be **Internal**. Internal apps skip the unverified warning and verification for users in that organisation.
- **Rejected: a Riffle-owned verified client.** It means verification, a CASA assessment, a yearly re-assessment and a published privacy policy. That cost only makes sense if Riffle is distributed to the public, and that is not the v1 goal.
- **Rejected: Testing mode.** A weekly forced re-auth breaks the "fail visibly, never stall" principle every seven days.

### D3. Microsoft: one Riffle-owned public client registration, with a BYO override

- **Chosen:** Riffle ships one multi-tenant **public client** (no secret) registered in Entra, with delegated Graph scopes `Mail.ReadWrite`, `Mail.Send`, `MailboxSettings.Read`, `User.Read`, `offline_access`, and it accepts personal Microsoft accounts. Settings let a user swap in their own client ID.
- **Why:** Microsoft has no restricted-scope or CASA regime that matches Google's for delegated mail scopes. Whether a user can consent is decided by **their tenant's** user-consent policy. A public client holds no secret, so shipping it is safe.
- **Rejected: BYO-only for Microsoft.** It is consistent with Google, but registering an Entra app is harder for a non-admin than creating a Google project. A client tenant's admin would have to consent to an app the user made, which is no easier than consenting to Riffle's.
- **Who owns the registration** (Deverge's tenant, with publisher verification through a Microsoft partner ID, or no verification) is a decision for Patrick. Until he decides, Riffle assumes a registration in the Deverge tenant without publisher verification.

### D4. Poll, don't push, in v1

- **Chosen:** poll Gmail `history.list` every 30–60 s while the app runs, with a short interval when the window is focused. Poll the Graph `delta` per tracked folder every 60 s. Use IMAP `IDLE` on INBOX for Tier 3a.
- **Rejected: Gmail `users.watch` and Cloud Pub/Sub.** It works with a pull subscription and no public endpoint, but it adds a Pub/Sub topic, IAM grants and billing to every BYO project for a gain of a few seconds.
- **Rejected: Graph change notifications.** They need a public HTTPS webhook, which a desktop app does not have.

### D5. One internal model: labels are the superset

- **Chosen:** the internal model is label-shaped: a message has a set of mailbox memberships. Folder providers are the special case where that set has exactly one element. Triage verbs (`Done`, `Star`, `Important`) are defined on the internal model and translated per provider (table below).
- **Rejected: a folder-shaped model.** It cannot represent a Gmail message that is in `INBOX` and `Clients/Acme` at once without lying to Gmail.

| Riffle verb | Gmail | Graph | IMAP | JMAP |
|---|---|---|---|---|
| Done | remove `INBOX` | move to Archive well-known folder | `MOVE` to `\Archive` special-use (RFC 6154), else configured folder | remove role `inbox`, add role `archive` |
| Star | toggle `STARRED` | `flag.flagStatus = flagged` | `\Flagged` | keyword `$flagged` |
| Important (signal) | `IMPORTANT` label | `inferenceClassification = focused` or `importance = high` | rules only | rules only |
| Label | add/remove label | Graph categories (do not move the message) | IMAP keyword if `PERMANENTFLAGS` allows `\*`, else rules-only local label | add/remove mailbox |

On folder providers, Riffle labels map to **Graph categories** or **IMAP keywords**, never to folder copies. So the message stays in one place on the server, and the provider's own apps see the label.

## Unified data model

- **Account:** `account_id` (Riffle UUID), provider kind, primary address, display name, colour, order, auth state, sync state, data-owner class (own or client; see SEC).
- **Mailbox:** `(account_id, provider_mailbox_id)`, kind (`system` or `user`), role (`inbox`, `sent`, `drafts`, `archive`, `trash`, `spam`, `starred`, `important`, or none), and shape (`label` or `folder`).
- **Thread:** `(account_id, provider_thread_id)`. Gmail `threadId`, Graph `conversationId`, JMAP `threadId`. IMAP has no thread ID, so Riffle builds threads with the JWZ algorithm over `Message-ID`, `In-Reply-To` and `References`, and uses server `THREAD=REFERENCES` where offered.
- **Message:** `(account_id, provider_message_id)`, plus the RFC 5322 `Message-ID` for cross-account deduplication. Graph messages are requested with `Prefer: IdType="ImmutableId"` on every call, so a move does not change the ID. IMAP messages are keyed by `(mailbox, UIDVALIDITY, UID)`.
- **Unified threads are per account.** A message received in two accounts (cc'd to both) appears once per account, with a "also in <account>" marker found by `Message-ID`. Riffle does not merge threads across accounts, because triage writes back to each provider separately.

## Sync per provider

| Provider | Initial | Incremental | Lost cursor |
|---|---|---|---|
| Gmail | `messages.list` (newest first, paged) + batched `messages.get` (metadata first, bodies on demand) | `history.list` from the stored `historyId` | `404` from `history.list` → resumable full sync |
| Graph | `messages/delta` per tracked folder | stored `@odata.deltaLink` per folder | `410 Gone` / `syncStateNotFound` → refetch that folder's delta from empty |
| IMAP | `SELECT`/`FETCH` by UID range, newest first | `CONDSTORE`/`QRESYNC` (RFC 7162) `CHANGEDSINCE` + `VANISHED`; `IDLE` (RFC 2177) on INBOX; poll other folders | `UIDVALIDITY` change → resync that folder |
| JMAP | `Email/query` + `Email/get` | `Email/changes`, `Mailbox/changes` from stored `state`; EventSource push where offered | `cannotCalculateChanges` → requery |

A Gmail `historyId` is normally valid for at least a week, and sometimes only for hours. So a laptop that was shut for a fortnight takes the full-sync path, and that path must be routine, resumable and visible. It must not be treated as an error.

## Re-authentication

Tokens die for ordinary reasons: the user changed their password, an admin revoked the grant, a Testing-mode project hit its seven-day expiry, a client's admin blocked the app, or Microsoft rotated a conditional-access policy. Riffle shows each of these as an account state, never as a silent stall:

- `ok`: syncing normally.
- `needs_reauth`: the refresh failed with `invalid_grant` or an equivalent error. The account's rows stay readable from the cache, queued writes are held (not dropped), and a banner offers one-key re-auth.
- `blocked_by_admin`: Google `admin_policy_enforced` or `access_denied` for an unconfigured app, or Microsoft `AADSTS65001`/`AADSTS90094` (admin consent required). The banner explains who has to act and what to ask for, with the client ID ready to copy.
- `offline`: there is no network. This is not an auth problem, and Riffle does not prompt.

### Workspace and tenant admin blocking

- **Google Workspace:** an admin can block unconfigured third-party apps, or restrict the Gmail service so only apps marked **Trusted** can reach it. A BYO client in a client's Workspace then needs that admin to add the client ID as Trusted. The GOAL-BRIEF also requires the client's written consent (see SEC).
- **Microsoft Entra:** a tenant can turn off user consent, or allow it only for low-impact permissions and verified publishers. The user then sees "Need admin approval", and if the tenant has the admin consent workflow switched on, they can send a request from the prompt.

## Aliases and send-as

- **Gmail:** `users.settings.sendAs.list` returns every verified send-as address with its display name, reply-to and **HTML signature**. Riffle imports these and refreshes them daily and on demand. This fixes the Apple Mail gap named in the GOAL-BRIEF.
- **Graph:** there is no documented API that lists send-as rights or returns Outlook signatures. Riffle offers the primary address and lets the user add aliases and a signature by hand. A failed send-as (`ErrorSendAsDenied`) shows on the draft and the draft is kept.
- **IMAP/SMTP and JMAP:** aliases are added by hand (IMAP), or come from `Identity/get` (JMAP).
- A reply's default From is the address the original was sent to, if that address is an alias of the receiving account. Otherwise it is the account's primary address.

## Account colours and ordering

Each account has a colour and a position. The colour marks its rows in the unified list and its compose window. The position orders the sidebar, the account switcher, the `G 1`…`G 9` jumps and the default From for a new message. Colours come from a fixed palette of eight tokens defined in `13-appearance.md`, each checked for contrast in light and dark modes.

## Limitations and how they are overcome

| Limitation | Effect | How Riffle overcomes it |
|---|---|---|
| `gmail.modify` is a restricted scope | A shared, published client needs verification and CASA | Bring-your-own client (D2); Riffle never sends Gmail data to a server it runs |
| Testing-mode tokens die after 7 days | A weekly forced re-auth | Onboarding walks the user through setting In production, and warns when the token response shows a short refresh-token lifetime (REQ-PRV-05) |
| Unverified warning screen | Looks alarming at sign-in | Onboarding shows a screenshot of the screen in advance and explains it is the user's own project |
| Client Workspace admins block unconfigured apps | Sign-in fails for client accounts | A `blocked_by_admin` state with a copyable client ID and an admin-request text |
| Entra tenants restrict user consent | "Need admin approval" | The same state, plus the admin consent workflow link |
| Graph has no signature or send-as list API | Signatures are not imported | Manual signatures per alias; send-as failures are shown on the draft |
| History and delta cursors expire | A full resync is needed | Full sync is resumable and runs in the background; the cache stays readable meanwhile |
| Yahoo/AOL OAuth needs partner approval; iCloud has no third-party OAuth | No OAuth for them | App password over IMAP/SMTP (Tier 3a), stored like a token |
| Exchange Online SMTP AUTH Basic is off by default from end of 2026 | App passwords fail for M365 SMTP | M365 always goes through Graph (Tier 2); Tier 3a never offers Basic auth for `*.office365.com` |
| Gmail API per-user quota | Bursts (bulk Done) can hit 429 | Batched `messages.batchModify` (up to 1,000 IDs per call), with exponential backoff and a visible "catching up" state |

## Requirements

- **REQ-PRV-01** Riffle implements every provider behind one `Provider` trait in `riffle-core`, and the UI, triage and MCP layers never call a provider crate directly.
  Acceptance: `cargo tree` and a grep of `riffle-app` and `riffle-mcp` show no dependency on `riffle-gmail` or any other provider crate; they depend only on `riffle-core`.
- **REQ-PRV-02** The MVP supports Gmail and Google Workspace accounts through the Gmail REST API only, and never opens an IMAP connection to Google.
  Acceptance: with two Gmail accounts connected, a packet capture over a full sync and triage session shows TLS connections to `gmail.googleapis.com` and `oauth2.googleapis.com` and none to `imap.gmail.com:993`.
- **REQ-PRV-03** Adding a Google account requires a user-supplied OAuth client ID (and its desktop client secret); Riffle ships no embedded Google client ID.
  Acceptance: a string search of the signed release binary finds no `*.apps.googleusercontent.com` value, and the Add Google Account flow cannot be completed with the client ID field empty.
- **REQ-PRV-04** Google sign-in uses the authorization code flow with PKCE (S256) and a loopback redirect on `127.0.0.1` with an OS-assigned port, and requests the scopes `gmail.modify`, `openid` and `email` only.
  Acceptance: the logged authorization URL (with secrets redacted) contains `code_challenge_method=S256`, a `redirect_uri` of `http://127.0.0.1:<port>`, and a `scope` value with exactly those three scopes.
- **REQ-PRV-05** Google onboarding warns the user to publish their project to In production when the token response carries a `refresh_token_expires_in` of seven days or less, and records the refresh token's issue time so that a token lost within eight days is reported as a likely Testing-mode expiry.
  Acceptance: with a project in Testing, adding an account shows a warning naming "In production" with a link to the Cloud Console consent screen page; with a project in production, no warning is shown; a revoked token six days after issue shows the Testing-mode hint in the re-auth banner.
- **REQ-PRV-06** Microsoft 365 and Outlook.com accounts connect through Microsoft Graph with delegated scopes `Mail.ReadWrite`, `Mail.Send`, `MailboxSettings.Read`, `User.Read` and `offline_access`, using a public client with PKCE and no client secret.
  Acceptance: a work account and a personal outlook.com account both complete sign-in, and the token response's `scp` claim lists exactly those delegated scopes.
- **REQ-PRV-07** Settings allow the Microsoft client ID to be replaced with a user-supplied Entra application ID per account.
  Acceptance: entering a different client ID and re-authenticating produces tokens whose `appid` claim equals the entered value.
- **REQ-PRV-08** A provider error meaning admin consent or an admin allow-list is required moves the account to a `blocked_by_admin` state with an explanation, the client ID ready to copy, and the text of a request to send to the admin.
  Acceptance: simulated Google `admin_policy_enforced` and Microsoft `AADSTS65001` responses each show the `blocked_by_admin` banner with a Copy Client ID button, and the account does not retry sign-in automatically.
- **REQ-PRV-09** A refresh failure of type `invalid_grant` (or the provider's equivalent) moves the account to `needs_reauth` within one sync cycle, and does not stall silently.
  Acceptance: revoking Riffle's grant at the provider makes the account show `needs_reauth` in the sidebar within 90 seconds, with no unhandled error in the log.
- **REQ-PRV-10** Re-authentication from `needs_reauth` takes one keystroke (`R`) on the account banner, and keeps the local cache and every queued write.
  Acceptance: with three triage actions queued while in `needs_reauth`, pressing `R` and completing consent applies all three to the provider, and no cached message is re-downloaded.
- **REQ-PRV-11** Each account shows exactly one of the states `ok`, `syncing`, `full_resync`, `needs_reauth`, `blocked_by_admin` or `offline` in the sidebar, and each state has its own visual treatment.
  Acceptance: forcing each state in a debug build shows a distinct icon and tooltip, and the screen reader label names the state.
- **REQ-PRV-12** Gmail incremental sync uses `users.history.list` from the stored `historyId`, polled every 30 seconds while the window is focused and every 60 seconds otherwise.
  Acceptance: a label added in Gmail web appears in Riffle within 35 seconds with the window focused, and request logs show `history.list` calls at the configured intervals.
- **REQ-PRV-13** A `404` from `history.list` starts a resumable full sync. During it the cache stays readable and triage keeps working, and the account shows `full_resync` with progress.
  Acceptance: with a stored `historyId` replaced by a value older than the retention window, the account enters `full_resync`, a quit and relaunch mid-way continues from the last completed page, and `E` on a cached message succeeds during the resync.
- **REQ-PRV-14** Graph incremental sync stores one `@odata.deltaLink` per tracked folder, and replays it every 60 seconds.
  Acceptance: moving a message between two tracked folders in Outlook on the web shows that move in Riffle within 75 seconds, and the stored delta links change after each round.
- **REQ-PRV-15** Every Graph request that returns or addresses a message sends `Prefer: IdType="ImmutableId"`, so a message keeps its Riffle identity when it moves folders.
  Acceptance: a message moved from Inbox to Archive in Outlook keeps the same `provider_message_id` in Riffle's store, and the request log shows the header on every `/messages` call.
- **REQ-PRV-16** Tier 3a IMAP sync uses `QRESYNC` when the server advertises it, else `CONDSTORE`, else UID-range fetch with a flag rescan; it uses `IDLE` on INBOX when advertised, and treats a `UIDVALIDITY` change as a resync of that folder only.
  Acceptance: against Dovecot with QRESYNC enabled, the protocol log shows `SELECT ... (QRESYNC (...))`; against a server without either extension, flag changes still appear within one poll interval; changing `UIDVALIDITY` in a test server resyncs only that folder.
- **REQ-PRV-17** Tier 3a authenticates with SASL `XOAUTH2` or `OAUTHBEARER` (RFC 7628) when an OAuth client is configured for the host, and otherwise with an app password, and never sends a plain account password to a host on the known OAuth-only list (Google, Microsoft 365).
  Acceptance: adding `imap.gmail.com` or `outlook.office365.com` as a generic IMAP account is refused with a message pointing to the native Gmail or Microsoft provider.
- **REQ-PRV-18** Tier 3b JMAP accounts authenticate with a Fastmail API token supplied by the user, and sync with `Email/changes` and `Mailbox/changes` from the stored state strings.
  Acceptance: a Fastmail account added with an API token lists its mailboxes, and a keyword change made in Fastmail web appears in Riffle within one poll interval.
- **REQ-PRV-19** The store models mailbox membership as a set per message, and records per account whether mailboxes are label-shaped or folder-shaped.
  Acceptance: a Gmail message carrying `INBOX` and two user labels has three membership rows; a Graph message has exactly one; a schema test enforces at most one membership for folder-shaped accounts.
- **REQ-PRV-20** Done, Star and Label translate to each provider's operation as given in the D5 mapping table, and a folder provider never gets a label as a copy of the message into another folder.
  Acceptance: an integration test per provider runs Done, Star and Label on one message and checks the provider-side state against the table; for Graph, Label produces a category and the message count of the account is unchanged.
- **REQ-PRV-21** Threads use the provider's thread ID where one exists; for IMAP, Riffle builds threads with the JWZ algorithm over `Message-ID`, `In-Reply-To` and `References`.
  Acceptance: a fixture mailbox of 50 IMAP messages in 12 known conversations produces exactly 12 threads.
- **REQ-PRV-22** A message delivered to two connected accounts shows once per account, marked "also in <account>" by matching `Message-ID`, and triage on one copy does not change the other.
  Acceptance: a message sent to both a Gmail and a Workspace address shows two rows with the marker, and `E` on one row leaves the other in its inbox.
- **REQ-PRV-23** For Gmail accounts Riffle imports every verified send-as address with its display name, reply-to and HTML signature from `users.settings.sendAs.list` when the account is added, daily, and from a Refresh button.
  Acceptance: a send-as alias with a signature created in Gmail settings appears in Riffle's From menu with that signature after Refresh, with no restart.
- **REQ-PRV-24** A reply's default From address is the alias the original was addressed to when it belongs to the receiving account, and otherwise the account's primary address.
  Acceptance: replying to a message sent to `alias@domain` (a verified alias) pre-fills From with `alias@domain` and that alias's signature.
- **REQ-PRV-25** For Graph, IMAP and JMAP accounts, aliases and signatures can be added by hand, and a send rejected for lack of send-as rights keeps the draft and shows the provider's error on it.
  Acceptance: sending from an alias without SendAs rights on an M365 account leaves the draft in Drafts with an inline error containing `ErrorSendAsDenied`.
- **REQ-PRV-26** Each account has a colour from the eight-colour account palette and a position. Both can be changed in Settings → Accounts, and a new account gets the first unused colour.
  Acceptance: adding a third account assigns palette colour 3; changing it to colour 6 updates the list row marker and the sidebar dot at once and survives relaunch.
- **REQ-PRV-27** Account position sets the sidebar order, the account switcher order, the `G 1`–`G 9` shortcuts and the default From for a new message (position 1).
  Acceptance: dragging account B above account A in Settings → Accounts makes `G 1` open B's inbox and makes a new compose window default to B's primary address.
- **REQ-PRV-28** A 429 or `rateLimitExceeded` from any provider triggers exponential backoff with jitter. Riffle uses batch operations (`messages.batchModify` up to 1,000 IDs) for bulk triage, and the account shows "catching up" rather than an error.
  Acceptance: marking 2,000 Gmail messages Done issues at most two `batchModify` calls, and a simulated 429 results in a retry after backoff with the operation completing and no error toast.
- **REQ-PRV-29** The Add Account picker lists Google, Microsoft, Fastmail (JMAP) and Other (IMAP), and marks the providers that are not in the current build as unavailable rather than hiding them.
  Acceptance: in an MVP build, the picker shows four tiles with only Google enabled, and the others carry a "coming later" label.

## References

- Google, OAuth app publishing status, 100 test users and 7-day expiry in Testing: https://support.google.com/cloud/answer/15549945
- Google, production readiness overview: https://developers.google.com/identity/protocols/oauth2/production-readiness/overview
- Google, restricted scope verification: https://developers.google.com/identity/protocols/oauth2/production-readiness/restricted-scope-verification
- Google, security assessment (CASA): https://support.google.com/cloud/answer/13465431
- Gmail API scopes (`gmail.modify` restricted): https://developers.google.com/workspace/gmail/api/auth/scopes
- Google Workspace user data policy: https://developers.google.com/gmail/api/policy
- Gmail sync guide (`history.list`, 404, full sync): https://developers.google.com/workspace/gmail/api/guides/sync
- `users.history.list`: https://developers.google.com/workspace/gmail/api/reference/rest/v1/users.history/list
- Gmail API quota: https://developers.google.com/workspace/gmail/api/reference/quota
- Gmail `users.settings.sendAs`: https://developers.google.com/workspace/gmail/api/reference/rest/v1/users.settings.sendAs
- Workspace, control which third-party apps access data: https://support.google.com/a/answer/60757 and https://support.google.com/a/answer/13152743
- Workspace, transition from less secure apps to OAuth (1 May 2025): https://knowledge.workspace.google.com/admin/sync/transition-from-less-secure-apps-to-oauth and https://support.google.com/a/answer/6260879
- Microsoft Graph, incremental changes to messages: https://learn.microsoft.com/en-us/graph/delta-query-messages and https://learn.microsoft.com/en-us/graph/api/message-delta
- Microsoft Graph, immutable IDs: https://learn.microsoft.com/en-us/graph/outlook-immutable-id
- Microsoft Graph throttling: https://learn.microsoft.com/en-us/graph/throttling-limits
- Microsoft Entra, user and admin consent: https://learn.microsoft.com/en-us/entra/identity/enterprise-apps/user-admin-consent-overview
- Microsoft Entra, admin consent workflow: https://learn.microsoft.com/en-us/entra/identity/enterprise-apps/admin-consent-workflow-overview
- Microsoft, IMAP/POP/SMTP with OAuth (XOAUTH2, Outlook resource scopes): https://learn.microsoft.com/en-us/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth
- Exchange Online SMTP AUTH Basic auth timeline (updated January 2026): https://techcommunity.microsoft.com/blog/Exchange/updated-exchange-online-smtp-auth-basic-authentication-deprecation-timeline/4489835
- Fastmail developer documentation (JMAP, API tokens, OAuth): https://fastmail.com/dev/ and https://www.fastmail.help/hc/en-us/articles/5254602856719
- IETF draft, OAuth profile for open public clients: https://datatracker.ietf.org/doc/draft-ietf-mailmaint-oauth-public/
- RFC 7162 (CONDSTORE/QRESYNC), RFC 2177 (IDLE), RFC 6851 (MOVE), RFC 6154 (special-use), RFC 7628 (OAUTHBEARER), RFC 8620/8621 (JMAP), RFC 7636 (PKCE), RFC 8252 (OAuth for native apps): https://www.rfc-editor.org/
- JWZ threading algorithm: https://www.jwz.org/doc/threading.html
