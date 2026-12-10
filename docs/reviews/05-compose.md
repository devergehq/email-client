Reviewer-session: 81759493-72a4-4695-ae2d-e2bd26e4186d
Reviewed: 95a36707062c392939853f8b6abb593edb5c2540
## Findings
- Status: open — Undo-send hold is not durable (D5, REQ-CMP-28, REQ-CMP-29). The hold is held in memory, and the spec does not say what happens to a held message in three cases: Riffle quits during the hold, the app crashes, or the Mac sleeps. Each case either silently drops the message, which breaks REQ-CMP-31's "never silently dropped", or sends it without the user knowing. `U` is also both triage Undo and undo-send. If the user presses `E` on another thread during the hold, it is not defined which action `U` reverses. Required changes:
  - Persist held messages in the local store, as part of the Outbox.
  - On quit during a hold, either send at once or keep the hold and finish it on the next launch, with the choice stated.
  - After a crash or wake, apply the overdue rule (L2) to a held message.
  - Specify that send is an entry on the one undo stack (REQ-TRI-25), so `U` reverses the most recent action whatever its kind.
  - Add Acceptance lines: Cmd-Q 2 s after Send, then relaunch, shows the documented outcome; Send, then `E` on another thread, then `U` restores that thread and leaves the send pending.
- Status: open — Signature placement and representation are undefined (D3, REQ-CMP-14, REQ-CMP-15, REQ-CMP-18). The Gmail `sendAs.signature` is HTML, but the body is Markdown and the `text/plain` part carries the Markdown source. The spec does not say:
  - how the signature appears in the `text/plain` part, and under *Plain text only*;
  - where it sits in a reply or forward (above the quote, as Gmail does, or below it);
  - whether the signature block is editable or removable per message;
  - what happens when the alias's signature is empty.

  Specify each point. Add an Acceptance line: a reply from an alias with an HTML signature, sent with Plain text only, has the signature as readable text above the quoted text and no HTML tags in the plain part.
- Status: open — Quoting breaks inline images and is undefined for plain-text originals (D7, REQ-CMP-08, REQ-CMP-20, REQ-CMP-21). The quoted HTML is passed through byte for byte, so it still refers to the original's `cid:` parts. Unless those parts are carried into the reply or forward, the recipient sees broken images. The spec also does not say what is quoted when the original has no HTML part. Nor does it say that remote images inside the quote stay blocked in Riffle's preview, as RDR and SEC require. Required changes:
  - Specify that every `cid:` part referenced by the quoted HTML is attached as an inline related part.
  - Specify that a `text/plain`-only original is quoted as escaped `<pre>` or `<blockquote>`, and as `> ` lines in the plain part.
  - Specify that the editor and preview render the quote under the same remote-content blocking as the reader.
  - Add an Acceptance line: replying to a message with an inline logo delivers the logo inline in the quote.
- Status: open — The draft lifecycle is incomplete (D4, REQ-CMP-09, REQ-CMP-10, REQ-CMP-13). Required changes:
  - Discard is bound in 09 (`Cmd-Shift-Delete`) but has no CMP requirement. Specify that it deletes the provider draft and that the deletion is undoable.
  - Specify opening an existing draft (from Drafts, from a thread row's draft marker, or one created in Gmail web) so it resumes in the correct surface.
  - REQ-CMP-13 moves a reply draft to another account, where the original thread does not exist. State that the draft keeps `In-Reply-To` and `References` but loses the provider `threadId`, and show a warning.
  - REQ-CMP-10's Acceptance ("edit it in both at once") cannot be reproduced. Give the sequence instead: edit in Riffle while offline, edit the same draft in Gmail iOS, then reconnect Riffle; the banner appears.
- Status: open — Replying to your own sent message is wrong under the rules as written (REQ-CMP-06, REQ-CMP-11). `R` on a message the user sent addresses the reply to themselves. From inference also matches nothing, because the user is the sender. Specify Gmail's behaviour: when `From` is a connected address, a reply goes to the original `To`, and From is that same address. Add an Acceptance line: following up from Sent addresses the original recipient.
- Status: open — Provider equivalents are missing for draft and send (Context promises them; D4, D5, REQ-CMP-09, REQ-CMP-31 are Gmail only). The behaviour differs by provider:
  - IMAP/SMTP: a draft is an `APPEND` to the Drafts mailbox, and a message sent over SMTP must also be appended to Sent, or it never appears in Sent.
  - Graph: `createReply` / `createForward`, then `send`.
  - JMAP: `EmailSubmission`.

  These differences shape the `Provider` trait now. Add a provider table and a REQ whose Acceptance line is: a message sent from an IMAP account appears in that account's Sent folder.
- Status: open — No compose from mailto (missing must-have). The brief requires a mailto default handler (PLT), and compose is where it lands. Add a REQ: a `mailto:` URL (RFC 6068) opens a compose window with To, Cc, Bcc, Subject and Body prefilled, using the *Default account for new mail*. Unknown header fields are ignored, and a `body` is never auto-sent. Acceptance: `open "mailto:a@x.com?subject=Hi&body=Test"` opens a prefilled window, and nothing is sent.
- Status: open — Spell checking is an unstated limitation. GPUI's text input has no spell checking. That is a normal compose function every macOS mail client has, and the absence of misspelling marks is a visible regression from Apple Mail and Superhuman. Add a Limitations entry with a plan (for example `NSSpellChecker` through `objc2` on macOS, with an equivalent such as Windows `ISpellChecker` or a Rust dictionary), and a REQ with Acceptance: a misspelt word in the body is underlined and offers corrections.
- Status: open — Agent Drafts are not keyboard operable, and `G A` collides with another view (REQ-CMP-34, REQ-CMP-35, behaviour table). Approve, Edit and Discard have no keys, which breaks VISION's "every action has a key". `G A` is also claimed by `06-attachments.md` for the attachment library. Assign keys to the queue actions, and agree a single owner for `G A` with 06 and 09. Approve must never be `Cmd-Enter`, per REQ-CMP-35. Add an Acceptance line that approves a draft using only the keyboard.
## Verdict
Verdict: CHANGES
