# 06 — Attachments (ATT)

Covers how attachments are stored, previewed, dragged, saved and opened; inline images; large files and cloud links; the attachment library across every account; calendar invites; `winmail.dat`; and the safety rules for files that can run.

## Context

Patrick asked for attachments handled "very well". In his mail, attachments are mostly business documents: invoices and receipts (PDF), contracts and statements of work (PDF, DOCX), spreadsheets, screenshots, and calendar invites. The common jobs are:

- **Look at it now** without leaving the keyboard or opening another app.
- **Find it later**: "the PDF Xero sent in March", "the SOW from that client", across every account, without remembering which inbox it arrived in.
- **Move it somewhere**: drag into Finder, a Slack message, or a new email; save all to a folder.
- **Not get hurt**: an attachment is the most common way malware arrives by mail.

Apple Mail, Gmail and Outlook each do some of this. None has a library of attachments across accounts, and none keeps the keyboard flow while previewing.

## Model

Every attachment, inline part and cloud link is one record in the local store:

| Field | Notes |
|---|---|
| `id` | Riffle ID |
| `account`, `message_id`, `thread_id` | Where it came from |
| `part_id` / provider attachment ID | For lazy download (Gmail `users.messages.attachments.get`) |
| `filename` | As declared, after sanitising (below) |
| `declared_type`, `sniffed_type` | MIME type from the message, and from magic bytes once downloaded |
| `size` | Declared size, then actual |
| `sha256` | After download; used for de-duplication |
| `disposition` | attachment, inline, cloud link, extracted (from `winmail.dat` or an archive listing) |
| `content_id` | For `cid:` resolution |
| `sender`, `date`, `subject` | Copied from the message for fast library queries |
| `state` | metadata only, downloading, cached, pinned, failed |
| `risk` | none, caution, dangerous (below) |

Metadata for every attachment is recorded at sync time from the message structure, so the library and search work before anything is downloaded. Bytes are downloaded on demand (preview, open, save, drag), and also in the background for attachments under 10 MB on messages from the last 30 days, so most previews are instant. The cache has a size cap (default 5 GB) with least-recently-used eviction; pinned files are never evicted. MIME structure comes from [mail-parser](https://docs.rs/crate/mail-parser/latest), which exposes attachments as a flat list per RFC 8621.

## In the thread

Each message card has an attachment strip: one chip per attachment with a type icon or thumbnail, the file name, size and a risk marker. Keyboard: `Tab` moves focus from the body into the strip, arrow keys move between chips, `Space` previews, `Enter` opens, `⌘S` saves the focused chip, `⇧⌘S` saves all. These keys are confirmed against the full map in `09-keyboard-commands.md`.

**Inline images** (`Content-Disposition: inline` with a `Content-ID` referenced by the HTML) are drawn in the body, not in the strip. Inline parts that the HTML does not reference (common in Apple Mail and iOS messages) are shown in the strip, so nothing is hidden. Signature logos smaller than 10 KB that are referenced inline are never shown in the strip or the library.

## Quick Look

`Space` on a focused chip opens the system Quick Look panel ([QLPreviewPanel](https://developer.apple.com/documentation/quicklookui/qlpreviewpanel.md)), the same panel Finder uses. The panel is a single shared instance per app, driven through a data source and delegate; items conform to [QLPreviewItem](https://developer.apple.com/documentation/quicklookui/qlpreviewitem.md). Riffle bridges it with `objc2`: the data source is the list of attachments in the current message (or the current library selection), so the arrow keys in the panel step through them, and `Space` or `Esc` closes it and returns focus to the chip. `⌘Y` also toggles it, matching the long-standing Quick Look menu shortcut ([QuickLookDownloader sample](https://developer.apple.com/library/archive/samplecode/QuickLookDownloader/Listings/README_md.html)).

Quick Look needs a file on disk, so preview triggers a download if needed and shows progress in the chip. Quick Look generators run out of process in Apple's sandbox, which is why previewing is treated as safer than opening.

On Windows the equivalent is the shell preview handler interface. Where no handler exists for a type, Riffle falls back to its own preview for images, PDF (via the platform PDF renderer) and text, and "Open" for the rest.

## Drag out and drag in

**Out.** Dragging a chip (or several selected chips, or a library selection) onto Finder, the desktop, or another app delivers the files. Riffle uses [NSFilePromiseProvider](https://developer.apple.com/tutorials/data/documentation/appkit/supporting-drag-and-drop-through-file-promises.md) so a not-yet-downloaded attachment downloads at drop time rather than blocking the drag start. For targets that read only file URLs and ignore promises (a known gap reported on the [Apple developer forums](https://developer.apple.com/forums/thread/737417)), Riffle also offers a file URL when the file is already cached, which it is for most recent mail because of background download.

**In.** Dropping files onto a compose window attaches them. Dropping files onto the message list or the reader opens a new compose window with them attached. Dropping onto a reply-inline area attaches to that reply. Dropped folders are refused with a message offering to zip them.

## Save, Save all, Open with

- **Save** (`⌘S` on a chip) opens a save panel defaulting to the last-used folder.
- **Save all** (`⇧⌘S`) writes every attachment of the message to a chosen folder (default: Downloads), without a panel per file. Name collisions get ` (2)`, ` (3)` suffixes, never overwrite.
- **Open** (`Enter`) opens with the default app.
- **Open with** lists the apps that can open the file, from [NSWorkspace `URLsForApplications(toOpen:)`](https://developer.apple.com/documentation/appkit/nsworkspace.md), opened with `open(_:withApplicationAt:configuration:completionHandler:)`. Riffle remembers the last choice per file type.
- **Copy** (`⌘C` on a chip) puts the file on the pasteboard, ready to paste into Finder or another app.
- **Reveal** shows the cached file in Finder.

Every file Riffle writes outside its own cache carries the quarantine flag (below).

## Large files and cloud links

Gmail caps the attachments of one message at 25 MB in total, and replaces larger files with a Google Drive link ([Gmail Help](https://support.google.com/mail/answer/6584?hl=en)). Microsoft Graph represents OneDrive and SharePoint links as a `referenceAttachment` ([Microsoft Learn](https://learn.microsoft.com/en-us/graph/api/resources/referenceattachment?view=graph-rest-1.0)).

On receipt, Riffle detects cloud links (Google Drive and Docs, OneDrive and SharePoint, Dropbox, Box, WeTransfer) in the message body and in provider metadata, and shows each one as a chip in the attachment strip with a cloud marker, the file name where the provider gives one, and "Open in browser". Cloud chips are included in the library with disposition "cloud link". Riffle does not download cloud files, because doing so needs Drive or OneDrive scopes Riffle does not request.

On send, compose (see `05-compose.md`) warns before the provider limit is reached and offers to remove the attachment or to insert a link the user has copied. Uploading to Drive from Riffle is a later feature, because it needs an extra OAuth scope.

Large downloads (over 50 MB) show progress in the chip, can be cancelled, and resume after a network drop using HTTP range requests where the provider supports them.

## Attachment library

A view (`G A`, confirmed in `09-keyboard-commands.md`) lists every attachment across every account in one place.

- **Layouts.** A list (name, type, size, sender, account, date, subject) and a thumbnail grid. `V` switches between them.
- **Filters.** Type group (images, PDFs, documents, spreadsheets, presentations, archives, calendar, audio/video, other), account, sender or sender domain, date range, size range, cached only, risk level.
- **Search.** Free text matches file name, sender, subject and, once local indexing exists, text extracted from PDFs and documents (see `07-search.md`). The operators `filename:`, `has:attachment` and `larger:` work here as they do in mail search.
- **De-duplication.** Files with the same SHA-256 appear once, marked "in 4 messages", with the list of messages one key away. This collapses a contract that went back and forth five times.
- **Actions.** Every action from the thread (preview, open, open with, save, drag, copy) works on a library selection, including multiple selection. `Enter` with `⌥` jumps to the source message.
- **Speed.** The library is queried from the local store, so it works offline for every attachment whose metadata has synced.

## Calendar invites (`.ics`)

`text/calendar` parts and `.ics` attachments are parsed (RFC 5545 with iTIP methods from RFC 5546). The Rust options are [icalendar](https://github.com/hoodie/icalendar) for general parsing and [mailrs-ical](https://docs.rs/crate/mailrs-ical/2.0.0), which models iTIP methods such as `REQUEST`, `REPLY` and `CANCEL` directly.

A message with an invite shows an invite card above the body: title, organiser, time in the local time zone (with the original zone shown when it differs), location, video link, attendee count, and whether it is new, updated or cancelled. Actions:

- **Add to Calendar** opens the `.ics` with the default calendar app.
- **Accept / Tentative / Decline** send an iTIP `REPLY`. That is sending mail, so it is a human action only: it goes through the same send path and undo window as any reply, and it is not available to agents over MCP.
- For Gmail accounts, Google Calendar usually adds the event itself; the card says "Already on your Google Calendar" when the invite came from Google and the account is the attendee.

## `winmail.dat` (TNEF)

Outlook can send attachments wrapped in a TNEF file named `winmail.dat` ([Wikipedia](https://en.wikipedia.org/wiki/Transport_Neutral_Encapsulation_Format)). Riffle decodes it and shows the files inside as ordinary chips marked "from winmail.dat", plus the RTF body converted to text when the message has no other body. Two Rust options exist: [`tnef`](https://docs.rs/crate/tnef/latest), a pure-Rust low-level attribute reader, and [`ytnef`](https://docs.rs/crate/ytnef/latest/source/src/lib.rs), bindings to the C libytnef. Riffle uses the pure-Rust crate, adding the attachment-extraction layer itself, so no C parser handles untrusted input; the decoder runs with size limits and is fuzzed. The original `winmail.dat` stays available under "Show original".

## Safety

**Quarantine flag.** Every file Riffle writes outside its private cache (save, save all, drag out, open, open with) carries the `com.apple.quarantine` extended attribute, so Gatekeeper checks executables on first launch ([Eclectic Light explainer](https://eclecticlight.co/2021/12/11/explainer-quarantine/)). Riffle sets `LSFileQuarantineEnabled` in its Info.plist so the system applies it, and also writes it explicitly through the Launch Services quarantine API with Riffle as the agent and the sender's address in the origin. The flag is never removed by Riffle. On Windows, the equivalent is the Mark of the Web (`Zone.Identifier` alternate data stream), written for the same set of operations.

Command-line tools and archive extractors often fail to set this flag ([Eclectic Light](https://eclecticlight.co/2020/10/29/quarantine-and-the-quarantine-flag/)), and malware commonly strips it ([MITRE ATT&CK T1553.001](https://attack.mitre.org/techniques/T1553%2F001/)), so Riffle's own risk rules below do not rely on it alone.

**Risk levels.**

| Level | Examples | Behaviour |
|---|---|---|
| Dangerous | `.app`, `.pkg`, `.dmg`, `.command`, `.sh`, `.tool`, `.scpt`, `.jar`, `.exe`, `.msi`, `.bat`, `.ps1`, `.vbs`, `.js`, `.iso`, `.terminal`, `.webloc` to a file URL; any file whose sniffed type is an executable or Mach-O; a double extension (`invoice.pdf.app`); a file name containing a right-to-left override character | Red chip. `Open` and `Open with` require a confirmation that names the real type. Not opened by Quick Look in the library grid thumbnails. Never auto-downloaded in the background. |
| Caution | Office files with macros (`.docm`, `.xlsm`, `.pptm`); archives (`.zip`, `.7z`, `.rar`) whose listing contains a dangerous file; HTML attachments; files whose sniffed type differs from their declared type or extension | Amber chip with the reason. Open works with no extra prompt; the reason is in the chip tooltip and the library. |
| None | Everything else | No marker. |

The risk is raised, never lowered, when a message fails DMARC or comes from a first-time sender (see `03-inbox-triage.md` for the Screener).

**File names.** Declared names are sanitised before any file is written: path separators and `..` removed, control and bidirectional-override characters removed, leading dots removed, length limited to 255 bytes, and Windows-reserved names (`CON`, `NUL`) renamed. The original name is kept in metadata and shown on hover.

**Agents.** Over MCP, agents can list attachment metadata and, with a read scope, fetch text extracted from documents (fenced as untrusted, as all message content is). Agents can never open, save, execute or forward attachments.

## Decisions

| Decision | Chosen | Rejected, and why |
|---|---|---|
| Preview | System Quick Look panel | Riffle's own previewer for every type: years of work to match Quick Look's format coverage. Open in Preview.app: leaves the keyboard flow. |
| Download policy | Metadata at sync; bytes on demand plus background for small recent files | Download everything: gigabytes of cache for files never opened. Download nothing ahead: Quick Look waits on the network for every preview. |
| Drag out | File promises plus file URL when cached | File URL only: drag start blocks on download. Promises only: some targets ignore promises. |
| Library storage | Same local store as mail, de-duplicated by SHA-256 | Separate database: duplicate sync logic. No de-duplication: a contract that bounced five times clutters the library. |
| TNEF | Pure-Rust `tnef` crate plus Riffle's extraction layer | `ytnef` C bindings: a C parser on untrusted input. Ignoring `winmail.dat`: Outlook users' files become unreachable. |
| RSVP | Human-only, through the normal send path | Agent RSVP over MCP: an RSVP is outbound mail, and agents never send. |
| Cloud files | Link chips; no download | Downloading Drive and OneDrive files: needs extra scopes and conflicts with Riffle's minimal-scope stance. |

## Limitations and how they are overcome

- **Quick Look is macOS-only.** On Windows, preview handlers cover common types; Riffle's own image, PDF and text preview covers the rest.
- **Some drop targets ignore file promises.** Background download of recent small files means a file URL is usually available; for the rest, Riffle shows "Downloading…" on the chip and the user drags again once it is ready.
- **Gatekeeper checks only executables.** The quarantine flag does nothing for a macro document. Riffle's caution level covers those, independent of Gatekeeper.
- **The library depends on the synced window.** Attachments from mail older than the local sync window are not in the library until that mail is synced. The library header states the covered date range and offers "search older on server", which runs a provider-native `has:attachment` search (see `07-search.md`).
- **Provider attachment limits are hard.** Riffle cannot send past 25 MB through Gmail. Compose warns early and offers a link instead.

## References

- QLPreviewPanel: https://developer.apple.com/documentation/quicklookui/qlpreviewpanel.md — QLPreviewItem: https://developer.apple.com/documentation/quicklookui/qlpreviewitem.md
- File promises for drag and drop: https://developer.apple.com/tutorials/data/documentation/appkit/supporting-drag-and-drop-through-file-promises.md — forum report on promise-ignoring targets: https://developer.apple.com/forums/thread/737417
- NSWorkspace (Open With): https://developer.apple.com/documentation/appkit/nsworkspace.md
- Quarantine flag: https://eclecticlight.co/2021/12/11/explainer-quarantine/ and https://eclecticlight.co/2020/10/29/quarantine-and-the-quarantine-flag/
- MITRE ATT&CK T1553.001, Gatekeeper bypass: https://attack.mitre.org/techniques/T1553%2F001/
- Gmail attachment limits: https://support.google.com/mail/answer/6584?hl=en
- Microsoft Graph referenceAttachment: https://learn.microsoft.com/en-us/graph/api/resources/referenceattachment?view=graph-rest-1.0
- TNEF: https://en.wikipedia.org/wiki/Transport_Neutral_Encapsulation_Format — tnef crate: https://docs.rs/crate/tnef/latest — ytnef crate: https://docs.rs/crate/ytnef/latest/source/src/lib.rs
- iCalendar crates: https://github.com/hoodie/icalendar and https://docs.rs/crate/mailrs-ical/2.0.0
- mail-parser: https://docs.rs/crate/mail-parser/latest

## Requirements

- **REQ-ATT-01** Attachment metadata (file name, type, size, sender, account, date, disposition) is stored for every synced message without downloading attachment bytes.
  Acceptance: After a fresh sync of a test account, the library lists every attachment with correct metadata while the attachment cache directory is empty except for background downloads.
- **REQ-ATT-02** Attachments under 10 MB on messages from the last 30 days are downloaded in the background, except files of the dangerous risk level.
  Acceptance: After sync, a recent 2 MB PDF is cached, a recent 20 MB file and a 60-day-old 2 MB file are not, and a recent `.dmg` is not.
- **REQ-ATT-03** The attachment cache respects a configurable size cap (default 5 GB) with least-recently-used eviction, and never evicts pinned files.
  Acceptance: With the cap set to 100 MB, downloading 150 MB of files evicts the least recently used unpinned files until the cache is at or under 100 MB, and a pinned file remains.
- **REQ-ATT-04** `Space` on a focused attachment opens the system Quick Look panel; arrow keys step through the message's attachments; `Space` or `Esc` closes it and returns focus to the chip.
  Acceptance: In a message with three attachments, Space previews the first, Right previews the second, Esc closes the panel, and the second chip has keyboard focus.
- **REQ-ATT-05** Inline images referenced by `cid:` are drawn in the body and not shown in the attachment strip; inline parts not referenced by the HTML are shown in the strip.
  Acceptance: A message with two referenced and one unreferenced inline image shows two in the body and one chip in the strip.
- **REQ-ATT-06** Dragging one or more attachments to Finder writes the files at the drop location, downloading them at drop time if they are not cached.
  Acceptance: Dragging an uncached 5 MB attachment and a cached one to a Finder window produces both files there with SHA-256 matching the provider's bytes.
- **REQ-ATT-07** Dropping files onto a compose window attaches them, and dropping files onto the message list or reader opens a new compose window with them attached.
  Acceptance: Dropping two files on each target produces a compose window with exactly those two attachments.
- **REQ-ATT-08** Save all writes every attachment of a message to one chosen folder without overwriting, adding numbered suffixes on name collisions.
  Acceptance: Saving a message with `a.pdf` twice into a folder that already contains `a.pdf` results in `a.pdf`, `a (2).pdf` and `a (3).pdf`, with the original unchanged.
- **REQ-ATT-09** Open with lists the applications the system reports can open the file, opens it in the chosen one, and remembers the choice per file type.
  Acceptance: For a `.csv` the menu lists the same apps as Finder's Open With; choosing Numbers opens it there, and the next `.csv` lists Numbers first.
- **REQ-ATT-10** Every file Riffle writes outside its private cache carries the `com.apple.quarantine` attribute naming Riffle as the agent.
  Acceptance: `xattr -p com.apple.quarantine` on files produced by save, save all, drag out and open returns a value whose agent field is Riffle, for each of the four operations.
- **REQ-ATT-11** On Windows, the same four operations write a `Zone.Identifier` stream marking the file as from the Internet zone.
  Acceptance: On Windows 11, `Get-Content -Stream Zone.Identifier` on a saved attachment shows `ZoneId=3`.
- **REQ-ATT-12** Files of the dangerous risk level are shown with a red marker and require a confirmation naming the real file type before Open or Open with proceeds.
  Acceptance: Opening a test `invoice.pdf.app` shows a confirmation stating it is an application; cancelling leaves nothing launched.
- **REQ-ATT-13** Double extensions, right-to-left override characters in file names, and a sniffed type that differs from the declared type each raise the attachment's risk level and show the reason.
  Acceptance: Three test attachments, one for each condition, show the reason text in the chip tooltip and the library row.
- **REQ-ATT-14** Archives are listed without extraction, and an archive containing a dangerous file is marked caution with the inner file named.
  Acceptance: A `.zip` containing `setup.command` shows an amber marker with "contains setup.command" and the archive is not unpacked on disk.
- **REQ-ATT-15** Attachment file names are sanitised before writing: path separators, `..`, control characters and bidirectional overrides are removed, and the result is at most 255 bytes.
  Acceptance: A declared name of `../../etc/passwd` saves as `etc_passwd` (or equivalent with no separators) inside the chosen folder, verified by a unit test over a list of hostile names.
- **REQ-ATT-16** The attachment library lists attachments from every connected account in one view, in list and grid layouts.
  Acceptance: With three accounts connected, the library shows attachments from all three, each with its account marker, and `V` switches layout.
- **REQ-ATT-17** The library filters by type group, account, sender or domain, date range, size range, cached state and risk level, and filters combine.
  Acceptance: Filtering PDFs from one sender domain over the last 90 days returns exactly the matching set from a seeded test store.
- **REQ-ATT-18** Library search matches file name, sender and subject and supports the `filename:`, `has:attachment` and `larger:` operators.
  Acceptance: Searching `filename:sow larger:1M` in a seeded store returns only attachments whose names contain "sow" and that are over 1 MB.
- **REQ-ATT-19** Attachments with identical SHA-256 appear once in the library with a count of the messages that contain them.
  Acceptance: The same PDF attached to four messages appears as one library row marked "in 4 messages", listing all four.
- **REQ-ATT-20** Cloud links to Google Drive, OneDrive or SharePoint, Dropbox, Box and WeTransfer in a message body, and Graph `referenceAttachment` items, appear as cloud chips in the strip and the library.
  Acceptance: A test message containing one link of each kind shows five cloud chips, each opening its URL in the default browser.
- **REQ-ATT-21** Downloads over 50 MB show progress, can be cancelled, and resume after a network interruption where the provider supports range requests.
  Acceptance: Interrupting the network during a 100 MB download and restoring it completes the download without restarting from zero, and the final SHA-256 matches.
- **REQ-ATT-22** A calendar invite shows an invite card with title, organiser, local time (and original zone when different), location, and new/updated/cancelled state.
  Acceptance: An invite sent in `America/New_York` shows the Sydney local time and the New York time, and a `METHOD:CANCEL` message shows the cancelled state.
- **REQ-ATT-23** Accept, Tentative and Decline on an invite send an iTIP reply through the normal send path with undo, and are not exposed to agents over MCP.
  Acceptance: Accepting a test invite shows the undo bar and then delivers a `METHOD:REPLY` with `PARTSTAT=ACCEPTED`; the MCP tool list contains no RSVP tool.
- **REQ-ATT-24** A `winmail.dat` attachment is decoded and the files inside are shown as ordinary attachments marked "from winmail.dat", with the original still available.
  Acceptance: The libytnef sample `winmail.dat` shows each embedded file as a chip, each saving with correct bytes, and "Show original" saves the `.dat` file.
- **REQ-ATT-25** The TNEF decoder rejects malformed input without crashing and has a fuzz target run in CI.
  Acceptance: The fuzz target runs for 10 minutes in CI with no crash, and a truncated `winmail.dat` shows "could not decode" with the original still saveable.
- **REQ-ATT-26** Agents over MCP can list attachment metadata and, with read scope, fetch extracted text, and cannot open, save, execute or forward attachments.
  Acceptance: The MCP tool list contains attachment listing and text extraction only, and the extracted text is returned inside an untrusted-content fence.
