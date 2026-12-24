### The consent banner and the Privacy choices panel (design_system_dioxus
### `ConsentProvider` and `PrivacyChoices`). What someone agrees to is in
### these words, so a translation must promise exactly the same.

## Purposes

# The name of a purpose, on its switch.
ds-consent-measurement = Measurement
# What it means, after its name and a colon.
ds-consent-measurement-summary = count how the site is used
ds-consent-experiment = Experiments
ds-consent-experiment-summary = try one version of a page against another
# A recording of the visitor's screen on our site.
ds-consent-replay = Session recording
ds-consent-replay-summary = record visits to find problems

## The banner

# Read out by screen readers as the banner's name.
ds-consent-banner = Your consent
# $app (text): the app's name. Never translated.
ds-consent-works-the-same = { $app } works the same whatever you choose.
# Followed by a list of ds-consent-ask lines.
ds-consent-it-will-also = If you agree, it will also:
# One line of the list. The words between <b> and </b> are bold.
# $purpose (text): a purpose's name, such as Measurement.
# $summary (text): what it means, such as "count how the site is used".
ds-consent-ask = {"<b>"}{ $purpose }{"</b>"}: { $summary }.

## Buttons, equally prominent

ds-consent-accept = Accept
ds-consent-reject = Reject
# Opens the switches, one for each purpose.
ds-consent-choose = Choose
ds-consent-save = Save choices
# The words between <a> and </a> link to the privacy page.
ds-consent-more = {"<a>"}Privacy{"</a>"} says what each one keeps and sends. Change your mind any time under { ds-consent-panel }.

## The switches

# Above the switches: "Allow: Measurement, Experiments".
ds-consent-allow = Allow
# Beside a switch. The same arguments as ds-consent-ask.
ds-consent-switch = { $purpose }: { $summary }
# Opens a list of what a purpose stores and sends.
ds-consent-details = What it keeps and sends

## The Privacy choices panel

# Read out by screen readers as the panel's name.
ds-consent-panel = Privacy choices
ds-consent-saved = Saved.
# Global Privacy Control and Do Not Track are browser settings; use the names
# browsers use in your language.
ds-consent-signal = Your browser asks sites not to track you (Global Privacy Control or Do Not Track), so these stay off.
ds-consent-nothing = Nothing on this site needs your consent.
