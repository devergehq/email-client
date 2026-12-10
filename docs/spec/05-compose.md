# 05 — Compose (CMP)

Writing mail in Riffle: new messages, reply, reply-all, forward, drafts, signatures per alias, choosing the From address, send and undo-send, send-later, Markdown compose, quoting, attachments while composing, recipient autocomplete across accounts, and the review flow for drafts written by agents.

Related: shortcuts in `09-keyboard-commands.md` (KEY), compose window geometry in `10-window-layout.md` (WIN), attachment handling in depth in `06-attachments.md` (ATT), the MCP `create_draft` tool in `08-agents-mcp.md` (AGT), provider tiers in `02-accounts-providers.md` (PRV), signature and compose settings in `12-settings.md` (SET).

## Context

Patrick's mail is mostly machine mail. He keeps conversations in chat apps, so compose is used less often than triage. When he does write, it is usually a short reply to a person or to a business: an invoice query, a contract reply, a client message sent from the right alias. Compose therefore has to be:

- **Fast to start and fast to finish.** `R`, type, `Cmd-Enter`. No dialog, no format bar, no mouse.
- **Correct about identity.** He sends from several accounts (personal, Deverge, client Workspaces) and several aliases within them. Sending a client reply from his personal address is the worst common mistake an email client allows. The From address and its signature must come out right without him thinking about it.
- **Consistent with Gmail.** Apple Mail ignores Gmail signatures, which is one of the stated pain points. Riffle uses the signature Gmail holds for each send-as alias. Drafts are Gmail drafts, so the Gmail iOS app sees them.
- **Safe with agents.** Agents may draft. Only a human, inside a compose view that shows the whole message, can send. VISION.md states this as a principle: Riffle has no code path that lets an agent send.

v1 targets Gmail and Google Workspace through the Gmail API. Where Microsoft Graph, IMAP/SMTP or JMAP differ, this file states the equivalent so the `Provider` trait has the right shape from the start.

## Behaviour overview

| Action | Default surface | Key | Draft storage |
|---|---|---|---|
| New message | Compose window (separate GPUI window) | `C` | Provider draft |
| Reply | Inline, at the foot of the thread in the reader | `R` | Provider draft, in-thread |
| Reply all | Inline | `A` | Provider draft, in-thread |
| Forward | Inline | `F` | Provider draft, in-thread |
| Pop out an inline draft | Compose window | `Cmd-Shift-O` | Same draft, moved |
| Send | either | `Cmd-Enter` | Held for the undo window, then sent |
| Send and mark done | either | `Cmd-Shift-Enter` | as Send, plus Done on the thread |
| Send later *(Later)* | either | `Cmd-Shift-L` | Provider-dependent (see Limitations) |
| Review agent drafts | Agent Drafts view | `G A` | Local queue until approved |

## Decisions

### D1. Inline reply, windowed new message

**Chosen:** replies and forwards open inline at the foot of the thread, so the message being answered stays visible above them. A new message opens in its own compose window, which can sit beside the main window, and several can be open at once. Any inline draft can be popped out into a window (`Cmd-Shift-O`).

**Rejected:**
- *Always a separate window (Apple Mail).* Each reply covers the thread it answers and adds a window to manage. It is slower for the short replies that make up most of Patrick's writing.
- *Always inline or modal over the reader (Superhuman).* While writing a new message you cannot look at another thread, which you often need to do (finding an invoice number, copying a link).

### D2. Markdown and plain text, converted to HTML; no rich-text editor in v1

**Chosen:** the body is edited as plain text with Markdown syntax (CommonMark plus the GFM extensions for tables, strikethrough and autolinks). At send it is converted to HTML with `pulldown-cmark`, styles are inlined, and the message goes out as `multipart/alternative`: a `text/plain` part carrying the Markdown source, which reads well as plain text, and a `text/html` part. A per-message *Plain text only* toggle sends just the text part. A preview (`Cmd-Opt-P`) shows the HTML exactly as it will be sent.

**Rejected:**
- *Rich-text (WYSIWYG) editor in GPUI.* GPUI has no mature rich-text editing component. Building one with selection, IME, undo, lists, links, paste-from-web sanitising and accessibility is a project of its own, and nothing in MVP needs it.
- *A `contenteditable` editor in WKWebView.* The reading-pane spike (RDR) already records that a WebView draws above GPUI and takes keyboard focus. The command palette could not cover the editor, and `Cmd-K` and the compose shortcuts would have to be routed back across the WebView boundary.
- *Plain text only.* Links and lists would arrive bare, and a reply into an HTML thread would look broken to the recipient.

### D3. Signatures come from the provider, per alias

**Chosen:** for Gmail, the signature for each From address is the `signature` field of that alias in `users.settings.sendAs`. Riffle reads it and does not edit it in v1. It is fetched at account connect, again at every launch, and when the user picks *Refresh signatures*. For other providers:

| Provider | Alias source | Signature source |
|---|---|---|
| Gmail / Workspace | `users.settings.sendAs.list` | `sendAs.signature` (HTML) |
| Microsoft Graph | primary address plus aliases and shared mailboxes the user adds in Settings | Riffle-held signature per address, pasted or written in Settings. Graph exposes no signature API. |
| IMAP/SMTP | addresses the user adds in Settings | Riffle-held signature per address |
| JMAP | `Identity/get` | `Identity.htmlSignature` / `textSignature` |

**Rejected:**
- *Riffle-only signatures for every provider.* This is the Apple Mail failure Patrick named: signatures drift from Gmail and differ between the phone and the desktop.
- *Editing Gmail signatures from Riffle in v1.* It needs the `gmail.settings.basic` scope as well, which widens the consent screen, and Gmail's web settings already do the job. Planned for later.

### D4. Drafts are provider drafts, autosaved

**Chosen:** every draft, inline or windowed, is a provider draft (Gmail `users.drafts`), created on the first keystroke and updated 2 seconds after typing stops, on blur, and on close. A draft started in Riffle can be finished in the Gmail iOS app, and the reverse. Agent drafts are the one exception (D8).

**Rejected:** *local-only drafts that are uploaded at send.* They would break the "Gmail is the source of truth" principle and lose work if the Mac dies.

### D5. Undo-send is a local hold

**Chosen:** pressing Send puts the message into a local hold for the undo window (default 10 s; options Off, 5, 10, 20 and 30 s). The provider send call happens only when the hold expires. Undo within the window cancels the send and reopens the draft where it was.

**Rejected:** *relying on Gmail's Undo Send.* It is a feature of the Gmail web UI. The API's `drafts.send` and `messages.send` send at once.

### D6. From address is inferred, and always visible

**Chosen:** a reply is sent from the address the original was sent to, matched in order against `Delivered-To`, `To` and `Cc` across every alias of the receiving account. If none matches, the account's default send-as is used. A new message uses the account currently in focus. In the unified view it uses the *Default account for new mail* setting. The From field is always shown, coloured with the account colour (APP), and never hidden behind a disclosure.

**Rejected:** *always using the account default* (wrong alias on client mail); *asking every time* (slow, and people learn to click through it).

### D7. Quoted content passes through untouched

**Chosen:** a reply quotes the original's HTML byte for byte inside a Gmail-compatible `<div class="gmail_quote">` with an attribution line ("On {date}, {name} <{addr}> wrote:"). In the editor the quote is a single collapsed block that can be expanded to read, removed whole, or cut down to a selection: if text is selected in the reader when `R`, `A` or `F` is pressed, only that selection is quoted. The quoted HTML is not editable in v1.

**Rejected:** *converting the quote to Markdown so it can be edited.* That loses the sender's formatting, and a converted quote misrepresents what they wrote.

### D8. Agent drafts are held in a local review queue

**Chosen:** a draft created through MCP `create_draft` goes into Riffle's Agent Drafts queue in the local store. It does not become a Gmail draft. When a human approves it, it becomes an ordinary provider draft open in compose, and the human sends it from there with the normal keys. No send action exists in the queue itself.

**Rejected:**
- *Writing agent drafts straight to Gmail drafts.* An unreviewed draft would then show in Gmail iOS beside the human's own drafts, where one tap sends it. That breaks "agents draft, humans send" in practice, even though it holds in the code.
- *An "Approve and send" button in the queue.* A send must happen where the whole message (recipients, From, body, attachments, quote) is in view.

## Limitations and how they are overcome

### L1. No rich-text editing in v1

**Limitation:** the user cannot make text bold with `Cmd-B` over a selection and see it change in place, and cannot edit the formatting of quoted HTML.

**Plan:**
1. **v1 (MVP):** Markdown with a live preview toggle. `Cmd-B`, `Cmd-I` and `Cmd-Shift-K` (link) wrap the selection in Markdown syntax, so the familiar keys still work.
2. **v1.x:** a *styled Markdown* editor. Markdown source stays the model, but the GPUI text input renders emphasis, headings, lists and links with inline styling (the Bear and Typora approach). This builds on the GPUI text element's highlight runs and needs no HTML editing.
3. **Later:** revisit true rich text if a GPUI rich-text crate matures, or if Blitz (chosen or rejected in the RDR spike) gains editing. The trigger to reopen this is a GPUI rich-text component with IME and undo support in production use.

### L2. Send-later needs something awake at the due time

**Limitation:** the Gmail API has no scheduled send. Gmail's own *Schedule send* is not exposed to API clients. A message scheduled in Riffle can only go out if a Riffle process with the account's token is running at the due time. Tokens live only in the macOS Keychain (VISION, Accounts and auth), so a cloud worker would mean moving a refresh token off the machine.

**How it is overcome, per provider:**
- **Microsoft Graph:** real server-side send-later. The message is sent with the MAPI deferred-send property (`PidTagDeferredSendTime`, Graph extended property `SystemTime 0x3FEF`). Exchange holds it, and the Mac can be off.
- **Gmail (Later milestone):** a background agent, `riffle-sendd`, installed as a login item. It keeps running after the main window quits and sends due messages while the Mac is awake. Messages scheduled while the Mac sleeps go out on wake.
- **Overdue protection:** if a scheduled message is more than 15 minutes overdue when Riffle next runs, it is not sent automatically. The user is asked to *Send now*, *Reschedule* or *Edit*. Sending a "Monday 9 am" message at 6 pm Tuesday without asking is worse than not sending it.
- **Not chosen for now:** a self-hosted always-on worker (for example a container on the user's own cloud account holding a copy of the refresh token). Recorded as an option if the always-on gap proves painful in daily use.
- The scheduling UI states the limitation in place: *"Gmail: sends when this Mac is awake. Graph: sends from the server."*

### L3. Graph and IMAP do not expose signatures or aliases

**Limitation:** there is no API to read Outlook roaming signatures, and listing aliases needs directory permissions Riffle does not request.

**Overcome by:** Riffle-held signatures and aliases for those accounts, edited in Settings → Signatures & Compose, with a one-time *Paste signature from Outlook* helper that sanitises pasted HTML.

### L4. Attachment size limits

**Limitation:** Gmail rejects messages above 25 MB once encoded.

**Overcome by:** compose measures the encoded size (base64 adds about 33%) as files are added and refuses to send over the limit, with a clear message. Offering a Drive or OneDrive link instead is specified in ATT.

## Requirements

### Surfaces

- **REQ-CMP-01** `R`, `A` and `F` on a selected or open thread open an inline reply, reply-all or forward composer at the foot of the thread in the reader, with the cursor in the body.
  Acceptance: With a thread open, pressing `R` shows the composer below the last message within 100 ms, and typed characters appear in its body with no click.
- **REQ-CMP-02** `C` opens a new message in its own compose window. Several compose windows can be open at once, each bound to its own draft.
  Acceptance: Pressing `C` three times opens three windows, and the Drafts view shows three distinct drafts once text has been typed in each.
- **REQ-CMP-03** `Cmd-Shift-O` in an inline composer moves that draft into a compose window without losing text, recipients, attachments or cursor position.
  Acceptance: After typing a body and adding a recipient and an attachment inline, `Cmd-Shift-O` shows a window with identical content, and the inline composer is gone.
- **REQ-CMP-04** Leaving a thread with an open inline draft keeps the draft and marks the thread row with a draft indicator. Reopening the thread restores the composer.
  Acceptance: Type in an inline reply, press `Esc` then `J`, then return to the thread: the row shows the draft marker and the composer reopens with the text intact.

### Reply, reply-all, forward

- **REQ-CMP-05** Replies set `In-Reply-To` and `References` according to RFC 5322 §3.6.4 and the provider thread id, so the sent message joins the original thread in both the sender's and the recipient's clients.
  Acceptance: A reply sent from Riffle appears in the same thread in Gmail web, and its raw source shows `In-Reply-To` equal to the original `Message-ID`.
- **REQ-CMP-06** Reply-all sends to `Reply-To` (or else `From`) plus the original `To` and `Cc`, with duplicates removed, and leaves out every address that belongs to any connected account or alias.
  Acceptance: Reply-all to a message sent to two of Patrick's aliases and one colleague addresses only the original sender and the colleague.
- **REQ-CMP-07** If the user received the original only as Bcc, reply-all shows a warning that replying to everyone reveals they were Bcc'd. Send needs a second `Cmd-Enter` to confirm.
  Acceptance: On a message where the user's address appears in no `To` or `Cc` header, `A` then `Cmd-Enter` shows the warning instead of sending, and a second `Cmd-Enter` sends.
- **REQ-CMP-08** Forward includes a "Forwarded message" header block (From, Date, Subject, To) and the original body, and attaches the original's attachments, each of which can be removed before send.
  Acceptance: Forwarding a message with two PDFs shows both as removable chips, and the recipient receives both files and the header block.

### Drafts

- **REQ-CMP-09** Drafts are stored as provider drafts. They are created on the first edit and saved 2 s after typing stops, on blur and on close.
  Acceptance: Type a reply and wait 3 s; the draft text appears in Gmail web Drafts with no further action in Riffle.
- **REQ-CMP-10** A draft edited on another device updates in Riffle on the next sync if Riffle holds no unsaved local edits. If both changed, Riffle keeps both versions and shows a banner to choose one.
  Acceptance: Edit a draft in Gmail iOS while it is closed in Riffle, and Riffle shows the new text within one sync interval. Edit it in both at once, and the banner offers "Keep this" and "Use other".

### Identity: From, aliases, signatures

- **REQ-CMP-11** A reply's From address defaults to the alias the original was delivered to, matched in order against `Delivered-To`, `To` and `Cc`, falling back to the account's default send-as.
  Acceptance: A message addressed to `billing@` (an alias of the Deverge account) gets a reply whose From is `billing@`, not the account's primary address.
- **REQ-CMP-12** The From field is always visible, shows the account colour, and lists every send-as address of every connected account. `Cmd-Shift-M` focuses it for keyboard selection.
  Acceptance: `Cmd-Shift-M` opens a list containing all aliases from all accounts, grouped by account. Choosing one with arrows and `Enter` updates the field.
- **REQ-CMP-13** Changing From to an address in a different account moves the draft: it is created in the new account's drafts and deleted from the old one.
  Acceptance: After switching From from the personal account to the Deverge account, the draft exists only in Deverge's Gmail Drafts.
- **REQ-CMP-14** For Gmail accounts, the signature appended for each From address is that alias's `users.settings.sendAs` signature, fetched at connect, at each launch and on *Refresh signatures*.
  Acceptance: Change an alias's signature in Gmail web, choose *Refresh signatures*, and a new draft from that alias shows the new signature.
- **REQ-CMP-15** Changing From replaces the current signature with the new address's signature and leaves the body text unchanged.
  Acceptance: Switching From between two aliases with different signatures swaps the signature block, and the typed body is identical before and after.
- **REQ-CMP-16** For Graph and IMAP accounts, Settings → Signatures & Compose lets the user add aliases and a signature for each address. For JMAP, identities and signatures come from `Identity/get`.
  Acceptance: On an IMAP account, adding an alias with a signature in Settings makes it selectable in From, and its signature appears in new drafts.

### Body, Markdown, quoting

- **REQ-CMP-17** The body is edited as Markdown (CommonMark plus GFM tables, strikethrough and autolinks) and sent as `multipart/alternative`, with the Markdown source as `text/plain` and the rendered, style-inlined HTML as `text/html`.
  Acceptance: Sending `**bold** and a [link](https://example.com)` delivers a message whose raw source has both parts, with a `<strong>` and an `<a href>` in the HTML part.
- **REQ-CMP-18** `Cmd-Opt-P` toggles a preview of the exact HTML that will be sent, including signature and quote. The *Plain text only* toggle sends only the `text/plain` part.
  Acceptance: With Plain text only on, the sent message's raw source has a single `text/plain` part and no HTML part.
- **REQ-CMP-19** `Cmd-B`, `Cmd-I` and `Cmd-Shift-K` in the body wrap the selection in Markdown bold, italic and link syntax.
  Acceptance: Selecting "word" and pressing `Cmd-B` changes the text to `**word**`.
- **REQ-CMP-20** Replies and forwards carry the original HTML unmodified inside a `gmail_quote` block, shown in the editor as one collapsed block. `Space` expands it, and `Delete` removes it when the block is focused.
  Acceptance: The quoted part of a sent reply is byte-identical to the original message's HTML body.
- **REQ-CMP-21** If text is selected in the reader when `R`, `A` or `F` is pressed, only that selection is quoted.
  Acceptance: Selecting one sentence of a long message and pressing `R` produces a quote block containing only that sentence.

### Attachments in compose

- **REQ-CMP-22** Files can be attached by dragging onto the composer, by `Cmd-Shift-A` (file picker) or by paste. Pasted images are inserted inline as `cid:` parts (RFC 2392) at the cursor, and other pasted files become attachments.
  Acceptance: Pasting a screenshot shows it inline in the preview, and the recipient sees it inline rather than as a separate file.
- **REQ-CMP-23** Compose shows the running encoded size and blocks Send when it exceeds the provider limit (Gmail 25 MB), naming the limit and the current size.
  Acceptance: Attaching files totalling 20 MB raw (about 27 MB encoded) disables Send and shows "27 MB of 25 MB limit".
- **REQ-CMP-24** If the body or subject contains an attachment word ("attached", "attachment", "enclosed" in the UI language) and nothing is attached, Send asks for confirmation once.
  Acceptance: Sending "Please see attached" with no attachments shows the prompt, and `Cmd-Enter` again sends.

### Recipients

- **REQ-CMP-25** Recipient autocomplete draws on addresses from the headers of synced mail in all connected accounts. It ranks by how recently and how often the user has sent to an address, then received from it, and shows which account knows the contact.
  Acceptance: Typing "ka" lists a contact first if Patrick has sent to them most often, whichever account the mail was in, and the suggestion shows that account's colour.
- **REQ-CMP-26** Pasting a list of addresses (comma, semicolon or newline separated, RFC 5322 forms) turns them into recipient tokens. An invalid address is shown in red and blocks Send.
  Acceptance: Pasting `a@x.com; "B" <b@y.com>, bad@` gives two valid tokens and one red token, and Send is disabled until the red token is fixed.
- **REQ-CMP-27** `Cmd-Shift-C` and `Cmd-Shift-B` reveal and focus the Cc and Bcc fields. They stay hidden when empty.
  Acceptance: A new message shows no Cc or Bcc rows, and `Cmd-Shift-B` shows the Bcc row with the cursor in it.

### Send, undo-send, outbox

- **REQ-CMP-28** `Cmd-Enter` sends the message after a local hold equal to the undo window (default 10 s; Off, 5, 10, 20 or 30 s). During the hold a toast counts down with an Undo action.
  Acceptance: After `Cmd-Enter`, no message appears in Gmail Sent for 10 s, and the toast is visible for that time.
- **REQ-CMP-29** During the hold, `U`, `Cmd-Z` or the toast's Undo cancels the send and reopens the draft with its content and cursor position unchanged.
  Acceptance: Pressing `U` 3 s after Send reopens the composer, and nothing ever reaches the recipient.
- **REQ-CMP-30** `Cmd-Shift-Enter` sends and marks the thread Done (removes `INBOX`) once the send completes. Undo reverses both.
  Acceptance: After Send-and-Done the thread leaves the inbox. Undo within the window restores the thread to the inbox and reopens the draft.
- **REQ-CMP-31** A send that fails, or that is attempted offline, stays in a visible Outbox with the provider's error text. It retries with backoff when connectivity returns and is never silently dropped.
  Acceptance: With networking off, a sent message appears in Outbox marked "Offline — will send". Turning networking on delivers it, and Outbox empties.
- **REQ-CMP-32** *(Later)* `Cmd-Shift-L` schedules a send for a chosen time. Graph accounts use server-side deferred delivery. Gmail accounts are sent by the `riffle-sendd` login-item agent, and the picker states which applies.
  Acceptance: Scheduling on a Graph account, then quitting Riffle and sleeping the Mac, still delivers on time. The Gmail picker shows "sends when this Mac is awake".
- **REQ-CMP-33** *(Later)* A Gmail scheduled message more than 15 minutes overdue is not sent automatically. The user is offered Send now, Reschedule or Edit.
  Acceptance: Schedule a message, keep the Mac asleep 30 minutes past the time, then wake it: the prompt appears and nothing has been sent.

### Agent drafts

- **REQ-CMP-34** Drafts created through MCP `create_draft` go to the local Agent Drafts queue (`G A`), not to provider drafts. Each entry shows the agent's name, the thread, the recipients and the full rendered body.
  Acceptance: After an MCP client creates a draft, it appears in Agent Drafts with the agent name, and it is absent from Gmail web Drafts.
- **REQ-CMP-35** The Agent Drafts queue offers Approve (opens the draft as an ordinary provider draft in compose), Edit and Discard, and has no send action. Sending happens only from compose, by a human key or click.
  Acceptance: No control in the Agent Drafts view sends mail, and `Cmd-Enter` there does nothing. After Approve the draft is in Gmail Drafts and in a composer.
- **REQ-CMP-36** In an agent draft, any recipient not present in the original thread's headers is highlighted, and Approve asks for confirmation of those recipients.
  Acceptance: An agent draft replying to a thread between A and B but addressed to C shows C highlighted, and Approve displays "C was not in this thread".
- **REQ-CMP-37** An agent cannot set a From address outside the account that owns the thread. Riffle chooses From by the same rule as for human replies.
  Acceptance: An MCP `create_draft` naming a From address from another account is stored with the inferred From of the owning account, and the audit log records the override.

## References

- Gmail API, `users.settings.sendAs` (aliases and signatures): https://developers.google.com/gmail/api/reference/rest/v1/users.settings.sendAs
- Gmail API, creating and sending drafts: https://developers.google.com/gmail/api/guides/drafts
- Gmail API, `users.drafts` resource: https://developers.google.com/gmail/api/reference/rest/v1/users.drafts
- Gmail API, sending email: https://developers.google.com/gmail/api/guides/sending
- Gmail API, uploads (simple, multipart, resumable): https://developers.google.com/gmail/api/guides/uploads
- Microsoft Q&A, signatures not available through Graph: https://learn.microsoft.com/en-us/answers/questions/1093518/user-email-signature-management-via-graph-api
- Microsoft 365 Developer Platform idea, Graph support for roaming signatures: https://techcommunity.microsoft.com/idea/microsoft365developerplatform/graph-api-support-for-roaming-signatures/4106799
- Microsoft Graph, `message: createReply`: https://learn.microsoft.com/en-us/graph/api/message-createreply
- PnP sample, delaying message delivery through Graph with `PidTagDeferredSendTime`: https://pnp.github.io/script-samples/graph-delay-message-delivery/README.html
- MS-OXOMSG, `PidTagDeferredSendTime`: https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxomsg/718cf9a3-3276-4f77-9f65-2b8dcf536bad
- RFC 8621, JMAP for Mail (Identity, EmailSubmission): https://www.rfc-editor.org/rfc/rfc8621
- RFC 5322, Internet Message Format (§3.6.4 identification fields): https://www.rfc-editor.org/rfc/rfc5322
- RFC 2392, Content-ID and Message-ID URLs: https://www.rfc-editor.org/rfc/rfc2392
- CommonMark spec: https://spec.commonmark.org/ — GitHub Flavored Markdown spec: https://github.github.com/gfm/
- `pulldown-cmark`: https://github.com/pulldown-cmark/pulldown-cmark
- Mimestream, using aliases (From selection and preference): https://mimestream.com/help/user-guide/aliases
- Mimestream, keyboard shortcuts (Send and Archive `⇧⌘⏎`): https://mimestream.com/help/user-guide/keyboard-shortcuts
- Superhuman, Speed Up With Shortcuts: https://help.superhuman.com/hc/en-us/articles/45191759067411-Speed-Up-With-Shortcuts
- Apple Mail keyboard shortcuts: https://support.apple.com/guide/mail/keyboard-shortcuts-mlhlb94f262b/mac
