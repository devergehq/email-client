# REQ-RDR-28 — VoiceOver reads the message body in order

## Why no test
The acceptance is a VoiceOver listening check. Document order is tested in code: `rdr_28_body_text_in_document_order` (riffle-render). The AccessKit exposure of the reader view is tested in riffle-app: `rdr_28_accesskit_exposes_body_text_in_document_order` (the body is one `Document` node whose value is the text in document order).

## Steps
1. Build and run Riffle (`cargo run -p riffle-app`), and open a fixture HTML message with a heading, two paragraphs and a table.
2. Turn on VoiceOver (⌘F5), focus the reader body, and press VO-A (read all).
3. Pass if VoiceOver reads the heading, the paragraphs and the table cells in document order, with no skipped or repeated text.
