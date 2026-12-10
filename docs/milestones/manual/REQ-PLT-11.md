# REQ-PLT-11: manual evidence

## Why no test

The Acceptance line needs a real logout and login with Riffle registered through `SMAppService.mainApp`. That needs the installed, signed bundle. A session cannot log a user out.

## Steps

1. Install the release build, open Settings → General, and turn on "Open at login".
2. Log out and back in.
3. `pgrep -x Riffle` prints a pid, no Riffle window is open, and the menu bar status item is present.
4. In System Settings → General → Login Items, turn Riffle off, then activate Riffle. Its "Open at login" toggle reads off.

### Tests covering the testable part

Logic tests run in `cargo test -p riffle-platform`:
- `plt_11_toggle_reflects_real_service_status_including_approval`
- `plt_11_login_launch_is_hidden`
- `plt_11_macos_main_app_service_reports_a_status` (the real `SMAppService.mainApp` call)
