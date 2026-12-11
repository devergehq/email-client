# REQ-USR-19: manual evidence

## Why no test

The acceptance is five consecutive working days of Patrick using Riffle as his only desktop mail client, with his personal Gmail, the Deverge Workspace and the client Workspace "Client A" connected, and no blocking defect recorded. That is a judgement about daily use with real accounts and a real client's admin consent (D4); no fixture can stand in for it.

## Steps

Setup, once (under 5 minutes):

1. In Settings › Accounts, confirm three accounts are connected: personal Gmail, Deverge Workspace, and the client Workspace, with the client one labelled "Client A".
2. Write the client's real name and the date its admin marked the BYO OAuth client Trusted and gave written consent at the top of a note titled "REQ-USR-19 record".
3. Quit any other desktop mail client (Mail, Outlook, Spark) and remove it from the Dock and Login Items.

Each working day, at the end of the day (under 2 minutes):

4. Add a line to the record: the date, "Riffle only: yes/no", and any defect met. Mark a defect **blocking** if it made you open web mail or another client to get something done.

After day five:

5. The requirement passes when the record shows five consecutive working days with "Riffle only: yes", names the client, and lists no blocking defect. Attach the record's path here.

### Tests covering the testable part

`cargo test -p riffle-app usr_06_triage_read_reply_compose_search_and_settings_by_keys_only` runs the daily flows end to end in the app's window model; `cargo test -p riffle-app sec_27_usr_10` runs a fixture session against a Gmail mock. Neither replaces a week of real use.
