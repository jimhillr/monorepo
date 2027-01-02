# 0009. Blue Eel gets native apps, built from the web app's own code

- Status: Accepted (Jim, 2026-12-25: "Approve as written"); items 3 and 4
  changed 2026-12-29 at Jim's ask
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24: "Yes let's design and roadmap launching iOS
  and android apps for iPads and Android tablets. Also lets include
  support for windows, Linux and macos"
- Builds on: [SPRK-006](../requirements.md) (nothing a learner types or
  draws leaves the device), [SPRK-007](../requirements.md) (installs like
  an app), [decision 0006](0006-guardian-learner-expert-rights.md) (consent
  levels), [the native sign-in plan](../../../auth_sdk/docs/plans/2026-11-native-sign-in.md),
  [AV4 decision 0001](../../../av4/docs/decisions/0001-port-av4-to-rust.md)
  (Dioxus desktop), [deploy decision 0004](../../../deploy/docs/decisions/0004-deploy-deliver-distribute.md)
- Roadmap: [Native apps](../roadmap.md#native-apps). To-dos: epic "Blue Eel
  native apps" in [`../../issues/`](../../issues/)

## Context

Blue Eel is a website. People can add it to a home screen, but it is in
no app store and needs a connection for its first visit. Nothing in it is
a native build.

It is written with Dioxus 0.7, which also makes desktop and mobile apps.
Those run the Rust natively and draw the page in the system's own web
view: WebKit on Apple devices and Linux, Chromium on Android and Windows.

**It already runs.** On 2026-12-24 the current code was built for a Linux
desktop window in a throwaway branch. The changes were the Dioxus feature,
about 30 lines of Rust that pass each call to the web view, and Blue Eel's
three JavaScript files loaded into the page. The home page opened, the
letter b was demonstrated and traced with the mouse, the check answered
"Great job!" and moved to c, and after a restart the home page offered
**Carry on with letters**. That works because every device call already
goes through one place, `blue_eel/src/device.rs`. Sign-in, iPad, Android,
Windows, macOS, touch and pens have not been tried.

## Options

| | Money | Effort | For | Against |
| --- | --- | --- | --- | --- |
| A. Stay a website | $0 | None | Nothing to do | Not in any store, first visit needs a connection |
| **B. Dioxus native, same crate** | Store fees below | About 12 threads | One code base, one language; proven above; AV4 and Cahokia use it too | Dioxus mobile is younger than Tauri's; some store packaging is ours to write |
| C. Tauri around today's web bundle | Same | About the same | Runs the exact web build; more mature mobile tooling | A second app framework to keep current; closer to the "repackaged website" Apple refuses |
| D. A Swift app and a Kotlin app | Same | Several times B | Best pen feel | Two more languages, against our Rust rule, and three products to keep equal |
| E. The Bevy practice screen as the app | Same | More than B | Drawn on the graphics chip | Every other screen would be rewritten; its experts' trial (HUM-Y5EJ) is still open |

## Decision

Choose **B**. Each item is a default, so Jim can answer "yes to all".

1. **One crate, one set of screens.** `sparkhill/blue_eel` gains a
   `native` feature beside `web`. Letters, checks, screens and wording
   stay shared. If Dioxus mobile fails the exit test in phase 2, option C
   is the fallback: it reuses the web build, and the stores, accounts and
   listings carry over.
2. **Tablets first, then computers.** iPad and Android tablets, then
   Linux, Windows and macOS. Phones keep the web app. Linux is built
   first, but only as the test bench, because agents can run it.
3. **The app is the website's app** (Jim, 2026-12-29: "The native app
   should work exactly like the webapp. It should be basically the same
   code. Only minor changes for platform reasons."). It has every page, for
   learners, guardians, educators, experts and the admin, behind the same
   flags. The first release has them all. The only differences allowed are
   the ones in [What differs, and why](#what-differs-and-why). This
   replaces the first version of this item, a practice-only release with
   accounts in a fourth phase, chosen so the first app would collect
   nothing.
4. **Progress is kept in a file by the app, and stays on the tablet.** The
   app writes what the web keeps in `localStorage` to its own data folder,
   because we found no promise from Apple that web view storage is kept.
   The file is left out of iCloud and Google backups: a learner's name in
   a cloud backup would break SPRK-006. The cost is that a lost tablet
   loses its progress, and progress on the website doesn't move over.

   **Only the store differs; the logic is one Rust module** (Jim,
   2026-12-29: "Why not just use a small sqlite? ... research a pattern
   that is more consistent. We want as much shared logic as possible."; he
   chose this over SQLite). Everything that decides what is kept (carrying
   over a guest's practice, forgetting a learner, settings during a
   session, the learners a device knows, putting a place back) is written
   once in Rust and used by the website and the app. Under it is a store
   with four calls: get, set, remove and list the keys. On the website the
   store is `localStorage`; in the app it is the file. `device.js` keeps
   only those four calls, and one set of cases tests the logic. See
   [Why not SQLite](#why-not-sqlite).
5. **Fingers and pens.** Today's touch and palm rules carry over and are
   checked on a real iPad with Apple Pencil and a real Android tablet with
   a pen before release. The canvas stays; Bevy is still the experts' call.
6. **Everything ships inside the app.** It loads no page or script from
   the network. Apple forbids downloading code that changes features
   ([2.5.2](https://developer.apple.com/app-store/review/guidelines/#software-requirements)),
   and it keeps today's content security policy.
7. **Where each one is offered:**

   | Platform | Where | Package | Signed by |
   | --- | --- | --- | --- |
   | iPad | App Store, Kids category | `.ipa` | Us, with Apple's certificate |
   | Android tablet | Google Play | `.aab` | Google (Play App Signing); we hold the upload key |
   | macOS | Mac App Store | `.app` in a `.pkg` | Us, with Apple's certificate |
   | Windows | Microsoft Store | MSIX | Microsoft, free |
   | Linux | Download from our own site | AppImage and `.deb` | Checksums we publish |

   **Not Flathub for now.** Its
   [rules](https://github.com/flathub-infra/documentation/blob/main/docs/02-for-app-authors/02-requirements.md)
   bar AI-written manifests and submissions opened by agents, and ask for
   any AI-written code to be disclosed. Agents never submit there; Jim
   could, by hand.
8. **The seller is Jim, as an individual, to start.** The App Store shows
   an individual's legal name as the seller. An organization needs a legal
   entity and a D-U-N-S number, and Apple refuses trade names, so
   "jimhillr" can't be the seller without a company. A new personal Google
   Play account must also run a
   [closed test](https://support.google.com/googleplay/android-developer/answer/14151465)*
   with 12 testers for 14 days in a row before release; that test also
   takes phones, so the testers don't all need a tablet. If Jim would rather his name not be public, phase 2's
   store step waits for a company; nothing before it does.
9. **App identifiers are not names.** A bundle or package ID can't change
   after release, so it is `com.jimhillr.a<8 random characters>` with a
   resource record ([NAM-202, NAM-203](../../../standards/docs/name-mutability.md)).
   The name people see, "Blue Eel", can change.
10. **Signing keys never meet build code.** One job builds without
    secrets; a second signs and uploads what the first made. Keys are
    minted and approved under [secrets/AGENTS.md](../../../secrets/AGENTS.md).
    AV4's Windows release uses the same lane, though it needs its own
    certificate because it isn't a Store app.
11. **Releases are deliberate, not every landing.** A native release is
    cut from a commit on `main`, goes to testers (TestFlight, a Play
    closed test), then to a share of people where the store allows it, then
    everyone. Old versions stay on tablets for years, so the API Worker
    must keep answering them.
12. **No analytics or crash reporter, ever, in any of them** (SPRK-006).

## What differs, and why

Anything not here works as on the website. A new difference needs a row
and a platform reason.

| On the website | In the app | Why |
| --- | --- | --- |
| Sign-in replaces the page | Sign-in opens the system's own browser, then comes back to the app; on an iPad, in Apple's own sign-in sheet over the app | The [native sign-in plan](../../../auth_sdk/docs/plans/2026-11-native-sign-in.md): an app must not see the password |
| Signing out goes to Auth0 and back | The browser is signed out of Auth0 as soon as sign-in finishes (an iPad's sheet forgets it by itself), and signing out in the app forgets the token | A session's end must not open a web page in front of a child, and nobody should inherit the sign-in left in the browser |
| The page calls the API Worker and sends Ask for help and Send feedback to its own address | The app's Rust code sends the same requests to the same addresses | The window has no web address of its own, and its policy names no website |
| Settings and progress are in `localStorage` | They are in a file in the app's own folder; the code that decides what is kept is the same | Item 4 |
| Links out open a tab | They open the system's browser | A window has no tabs |
| Invitation, claim, setup and private help links open Blue Eel | One someone is sent opens the website, until the app can take it over; one pressed inside the app opens there | Needs each store's app identifier first |
| Sign-in, grown-ups' pages, pages whose form sends something and links out open with a press | A grown-up answers a short question first, such as "What is 7 times 8?". It asks again once a learner's page has opened, and keeps no answer. It is not consent | Apple's Kids category (1.3) asks for a parental gate before links out |
| Back is the browser's | On Android, the Back button closes a grown-up check, opens the page before, or shows the home screen from the first page | Android tablets have the button, and the window has no pages of its own to go back through |
| A sign-in finishes however long it takes | On Android, one that Android closed the app during says it started somewhere else, and to start again | What finishes a sign-in is only in memory, and is never kept |
| A file is saved to the browser's downloads | On a tablet, its own screen asks where | An app may only write where the person says |
| A photo of a signed form can be taken as it is uploaded | On an iPad the form is chosen from the Files app, which can scan one | Taking it in the app needs a camera permission, and the app asks for none |
| Installs from the browser, and is always the newest version | Comes from a store or a download, and can be an old version | Item 11 |
| The Bevy practice screen can be tried | It can't yet | It is a web build on trial with the experts (HUM-Y5EJ) |

Without a connection, practice, Practice settings, Help and Privacy work.
Everything else needs one, and says so.

## Why not SQLite

Jim asked on 2026-12-29 whether a small SQLite database in both the
website and the app would be more consistent than a file beside
`localStorage`. What Blue Eel keeps is a small flat set of text keys. The
part that was written twice was the logic over them, in JavaScript for the
website and in Rust for the app, and a different store would not have
removed that.

Measured 2026-12-29 with `rusqlite` 0.44 and `sqlite-wasm-rs` 0.7.1, built
as the release builds (`opt-level = "z"`, `wasm-opt -Oz`), database in
memory only:

| | Money | Effort | First visit | Two tabs | Saved progress | Against |
| --- | --- | --- | --- | --- | --- | --- |
| **Shared Rust logic, thin store** | $0 | 1 thread | About today's 570 KB | As today | Untouched | Two small stores to keep |
| The same, with a SQLite file in the app | $0 | 1 thread, more on each tablet build | The same | As today | Untouched | C code to build for iPad and Android; no more logic shared |
| SQLite in both | $0 | About 3 threads | Adds 465 KB compressed, about 300 to 365 KB with search, sessions and JSON left out; SPRK-013's limit is 600 KB | One at a time | Copied over on a first load | Below |

SQLite in the browser also needs a worker. The only store `sqlite-wasm-vfs`
0.3.1 has that lasts is the browser's private file system, which
"requires a secure context and a dedicated worker", and "concurrent
connections to the same database and WAL are not supported". Blue Eel's
content security policy has `worker-src 'none'`. SQLite's own store over
`localStorage` (kvvfs) belongs to its JavaScript build, not a Rust one.

The store is four calls, so the app's file can become a SQLite file later
without touching the logic, if what is kept ever needs queries.

## What the stores ask of an app for children

Checked 2026-12-24. Apple and Android developer pages were read directly;
the rows marked * come from search results, because the pages were
blocked from the sandbox, and are read again before anything is submitted.

| Rule | What Blue Eel does |
| --- | --- |
| Apple [1.3](https://developer.apple.com/app-store/review/guidelines/#kids-category): no links out, buying or distractions except behind a parental gate; no third-party analytics or ads | Sign-in, grown-ups' pages and links out sit behind a grown-up check. No analytics or ads (item 12) |
| Apple 1.3: once in Kids, later updates must keep to its rules | Accepted: they are our rules already |
| Apple 2.3.8: only the Kids category may say "for kids" | One more reason to be in it |
| Apple [4.8](https://developer.apple.com/app-store/review/guidelines/#login-services): an app with another company's login must offer one like Sign in with Apple | Doesn't apply while sign-in is only our own account system |
| Apple 5.1.4: an app that can send a child's personal data needs a privacy policy and must follow children's privacy law; a parental gate is not consent | The privacy page, and decision 0006's consent levels |
| Apple [4.2](https://developer.apple.com/app-store/review/guidelines/#minimum-functionality): more than "a repackaged website" | Works offline, everything bundled, pen input. The biggest review risk; the reviewer notes say so plainly |
| Apple 5.1.1(v): apps with accounts must offer deletion inside | **Delete my account** is in the app, as on the website |
| Apple [upcoming requirements](https://developer.apple.com/news/upcoming-requirements/): built with Xcode 26 or later | The macOS runner pins it |
| Google Play [Families policy](https://support.google.com/googleplay/android-developer/answer/9893335)*: an app only for children may use only SDKs approved for child-directed services | We add none |
| Google Play [target level](https://developer.android.com/google/play/requirements/target-sdk): Android 16 (API 36) | Set it: `dx` 0.7.10 defaults to 34 |
| [Android developer verification](https://developer.android.com/developer-verification): worldwide in 2027, for apps outside Play too | A Play account covers it |
| COPPA, with [2025 changes](https://www.federalregister.gov/documents/2025/04/22/2025-05904/childrens-online-privacy-protection-rule) due since 2026-04-22 | Decision 0006, as on the website: a learner practicing without an account sends nothing. The store's privacy answers list what accounts keep |
| State app store age laws*: Texas is in force, Utah and Louisiana follow in 2027 | Asked of the lawyer with [HUM-EQXE](../../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md) before a listing goes live |

## Cost at scale

Fees: Apple Developer Program [$99 a year](https://developer.apple.com/programs/enroll/)
(iPad and Mac together); Google Play $25 once; Microsoft Store
[$0 for an individual](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/)
(a company's $99 fee is [being dropped](https://www.windowscentral.com/software-apps/microsoft-store-drops-registration-fees-for-companies-as-part-of-onboarding-overhaul)*);
Linux $0. All three stores are new vendors and
need Jim's sign-off.

GitHub's standard runners, macOS included, are
[free while the repository is public](https://github.com/resources/insights/2026-pricing-changes-for-github-actions).
If it goes private: an estimated four releases a month, each 25 macOS
minutes at $0.062, 25 Windows at $0.010 and 40 Linux at $0.006, is about
$8 a month an app (rates from search results*).

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1 native app) | About $8.25 for Apple, plus $25 once; about $16 if the repository is private | macOS minutes, only if private | About 12 threads |
| 5x (5 native apps) | About $8.25 on one account; about $50 if private | The same | About 4 threads for each more app |
| 100x (100 native apps) | About $8.25 on one account, or about $825 if every product has its own; about $800 more if private | macOS runner concurrency; our own Mac would be cheaper | A standing release check |

## Downsides

- **Review by others.** Apple or Google can refuse or delay a release, and
  a fix takes days, not minutes. The website stays the first place a fix
  lands.
- **Six builds to keep working**, on web views we don't choose. WebKit on
  an iPad is the one agents can test least: a simulator runs on a macOS
  runner, but a real Pencil needs a person.
- **A yearly fee with an edge.** If the Apple membership lapses, the iPad
  and Mac apps leave the store.
- **Two places to practice.** Without an account, progress in the app and
  on the website are separate.
- **More for a store to review.** An app with accounts for children's
  practice gets closer questions than one that collects nothing, and the
  privacy answers are longer.
- **Jim's legal name on a children's app**, unless there is a company.
- **Dioxus mobile is the least proven part**, which is why phase 2 starts
  with an exit test before any fee is paid.
