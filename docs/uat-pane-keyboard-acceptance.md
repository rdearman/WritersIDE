# Pane keyboard navigation: Alpha 85 human acceptance

On 3 December 2026 the author accepted Alpha 85 (`b63bb21`) over Windows
PowerShell SSH. Forward/reverse cycling, numbered selection, repeated focus
changes, pane closure and navigation after session restoration all passed.
This accepts the specific keyboard defect, not the outstanding pane architecture
work in issue #79.

## Actual cause

The Alpha 84 application log recorded `Char('\\')`, `CONTROL`, `Press`, with no
active modal. The event was recognized by the diagnostic prefix detector but
not by command registration: `Ctrl+\` configuration is represented as
`Char('4')` plus `CONTROL` for conventional terminal byte `0x1c`.
The production event normalizer handled Ctrl+/ but not the distinct enhanced
Ctrl+Backslash event. Prefix activation therefore failed and Tab went to
ordinary workspace handling with unchanged focus.

The successful raw PowerShell SSH probe (`0x1c`, then `0x09`) demonstrated basic
input transport, not the event encoding used after WIDE requests enhanced
keyboard input. The application enables `DISAMBIGUATE_ESCAPE_CODES`.
The observed application event is the decisive evidence; the precise enhanced
wire sequence was not captured by the legacy-byte-only relay.

`b63bb21` normalizes enhanced Ctrl+Backslash to the existing registered event
before dispatch. Bindings and user overrides remain unchanged. The debugger
now distinguishes received and normalized keys and uses default terminal colors.

## Why previous tests missed it

Earlier unit tests constructed Ctrl+4 directly. PTY journeys sent legacy `0x1c`
without an enhanced keyboard terminal. Both exercised the working representation,
not the human-observed `Char('\\')` event. Passing those tests did not disprove
the author's failure.

The retained `ctrl_backslash_prefix_is_keymap_configurable_and_does_not_override_user_bindings`
test now includes the exact enhanced event and verifies activation alongside
configuration/override behavior. Existing legacy PTY journeys are retained.
Subsequent diagnostic UAT must exercise both conventional and enhanced event
representations, including restored sessions; human acceptance is not inferred
from automated checks.
