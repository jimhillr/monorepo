# What stays out of the repository

This repository is public. Before anything from the original AV4 was
added, both archives were searched for personal data, secrets and other
companies' software (2026-12-24). This is what was found. None of it is in
the repository, and none of it may be added.

## Real people's data

- Many of the database files in the two archives are representatives'
  real databases, kept for testing and support. They hold customer
  records: names, home addresses, phone numbers and email addresses.
- The original could store a customer's payment card details, and some
  of those databases have them.
- Some file names are people's names.

The port stores card details only encrypted
([AVF-009](../requirements.md)), and encrypts them when a database is
imported.

Tests use made-up customers only. Where the port was checked against what
the old program saved (the tax rounding in
[order math](order-math.md)), the databases were read on the machine doing
the work and only counts and amounts were kept.

## Keys and secrets

- **Registration.** The values the registration check depends on, and the
  tool that makes registration codes. The port keeps the check
  ([AVF-113](../requirements.md)); its secret values come from the
  secrets store at release build and are never written in the repository.
- **Product file protection.** The code and key files that protected the
  product price files SierraSoft sold.
- **Web macro logs** that may hold what was typed into the company's
  ordering site.

No FTP password or server address was found written into the source.

## Other companies' software

The archives hold installers and runtime files that are not Jim's to
publish: Microsoft Jet and DAO, the Visual Basic 6 runtime, Data Dynamics
ActiveReports, ComponentOne (APEX) True DBGrid and SizerOne controls,
Microsoft Common Controls, iOpus Internet Macros, Adobe Reader, Crystal
Reports, Palm Desktop, HandBase and RegClean. The port uses none of them.

## The original source code

The Visual Basic source itself is Jim's, but it carries the registration
key code and was never public. Until Jim decides otherwise it stays
private, and this folder describes it instead of copying it. Short
expressions are quoted where a rule depends on their exact form.

## Where the originals are kept

In the project's private file store, as uploaded: `AV4.zip` and
`Archive.zip`. They were opened and read, never changed.
