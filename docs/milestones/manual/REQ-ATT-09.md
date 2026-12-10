# REQ-ATT-09: manual evidence

## Why no test

The list of apps comes from Launch Services (`NSWorkspace URLsForApplicationsToOpenURL:`) and depends on what is installed on the machine. Comparing it with Finder's Open With menu, and seeing the file open in Numbers, needs a real Mac with those apps and a display. What Riffle controls is tested with a recording desktop: showing the apps the system reports, opening in the chosen app, and remembering the choice per file type.

## Steps

1. Make sure Numbers is installed. Open Riffle and open a message with a `.csv` attachment (`data.csv`).
2. In Finder, right-click any `.csv` file and open Open With. Note the list of apps.
3. In Riffle, right-click the `data.csv` chip and open Open With. It lists the same apps as step 2.
4. Choose Numbers. The file opens in Numbers.
5. Open another message with a different `.csv` attachment and open Open With on its chip. Numbers is listed first.
6. Open Open With on a `.pdf` chip. Its list is ordered as Launch Services reports it, not with Numbers first.

### Tests covering the testable part

`cargo test -p riffle-app att_09_open_with_lists_system_apps_and_remembers_choice_per_type` asserts the following. The list is exactly what the desktop layer reports for the type. Choosing Numbers hands a decrypted copy to that app. The next `.csv`, in any letter case, lists Numbers first, and a `.pdf` is unaffected. `cargo test -p riffle-app att_12_dangerous_file_needs_confirmation_naming_its_real_type` covers Open With on a dangerous file asking first.
