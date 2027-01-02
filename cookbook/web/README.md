# web

The `web` project is the browser-based frontend for the Cookbook application. It is named "web" because it is the web platform target within the Cookbook workspace, delivering daily recipes and weekly meal plans as a WebAssembly application built with Dioxus and Rust.

## Features

- **Daily Recipes**: Browse recipes for each day of the year (1-365) at `/recipe/{day}`
  - Recipes come from the Markdown files in `../content`, each fetched when its page is opened
  - Each recipe displays title, description, ingredients, instructions, prep/cook time, servings, and tags
  - Previous / next day links move between recipes in the order the weekly plans date them
- **Weekly Meal Plans**: Access meal plans for each week of the year (1-52) at `/plan/{week}`, with a shopping list that sums each ingredient across the week's recipes and lists staples (oils, salt and pepper, garlic) apart
- **Input Validation**: Automatically validates day and week numbers to ensure they're within valid ranges
- **Phone layout**: below 768 px the header stays on one row and its Home / Recipes / Plans links move into the sidebar, which the menu button opens
- **Responsive Routing**: Uses Dioxus Router for seamless navigation between pages
- **Markdown Data Provider**: Uses the `cookbook-data-md` library to read recipes from markdown files
- **Reads at once**: release writes each page's words into its own HTML, so it shows before the app starts and without JavaScript, and an unknown address is a real 404 (see [Pages before the app](#pages-before-the-app))
- **Cache headers**: `public/_headers` keeps the files in `/assets/`, whose names change with their content, for a year, and has everything else checked on each visit
- **Security headers**: `public/_headers` makes Cloudflare Pages send a Content-Security-Policy (the `<meta>` CSP in `src/main.rs` plus `frame-ancestors 'none'`, which a `<meta>` CSP can't set), `Referrer-Policy: no-referrer`, `X-Content-Type-Options`, `X-Frame-Options` and HSTS on every page. `dx bundle` copies `public/` into the build. Change the CSP in both places: the tests in `src/main.rs` fail if they drift apart. The CSP allows no inline styles (`style-src 'self'`), so style with classes in the CSS files in `assets/`, never a `style` attribute or `<style>` element; `tests/csp.spec.ts` loads every page under the real header and fails on any violation.
- **Privacy**: session replay (PostHog) loads only after the visitor accepts it. `../docs/privacy.toml` lists everything the site keeps and sends; the design system builds the consent banner, the footer's **Privacy choices** and the `/privacy` page from it. `src/replay.rs` adds `public/posthog.js` after a yes, never on a page load that holds a sign-in token, and stops it when the yes is taken back. When you change an entry that asks first, update `CONSENT_HASH` there; every visitor is then asked again. The browser tests start as a visitor who said no (`tests/consent.ts`).
- **Themes**: Uses the shared [design system](../../design_system/README.md), earthy by default. The sidebar's Appearance picker switches between the five themes, light or dark, and accessible mode, and remembers the choice in the browser. The CSS in `assets/styling/` uses only `--ds-` tokens, never its own colors. `tests/design-system.spec.ts` runs axe on the main pages in all 20 combinations.

## Prerequisites

Before running this project, you need to have:
- Rust toolchain installed (visit [rustup.rs](https://rustup.rs))
- Dioxus CLI (`dx`) installed
- [mise](https://mise.jdx.dev) for toolchain management

### Installing Required Tools

#### Automated Installation (Recommended)

Install the toolchain (Rust, the wasm target and a matching `dx`) with mise:

```bash
cd cookbook/web
mise install
```

This will automatically install:
- Dioxus CLI (`dx`) version 0.7.2
- Playwright (for end-to-end testing)
- All npm dependencies

#### Manual Installation (Alternative)

Install the Dioxus CLI tool manually:

```bash
cargo install dioxus-cli --version 0.7.2
```

## Running in Development Mode

To run the application locally in development mode with hot-reload:

```bash
mise run dev
```

It first writes the recipe and plan files the app fetches into `public/`
(git-ignored), then runs `dx serve`. Plain `dx serve` works too once they are
there; run `mise run dev` again after changing a recipe.

This will:
- Start a local development server (typically at `http://localhost:8080`)
- Enable hot-reload, so changes to your code will automatically refresh the browser
- Provide detailed error messages and debugging information

### Development Server Options

You can customize the development server behavior:

```bash
# Serve on a specific port
dx serve --port 3000

# Open the browser automatically
dx serve --open

# Enable verbose logging
dx serve --verbose
```

## Routes

The application provides the following routes:

- `/` - Home page: the intro from `../content/intro.md`, rendered as Markdown with `cookbook_core::markdown`, and navigation cards
- `/recipe/{day}` - Recipe for a specific day (1-365)
- `/plan/{week}` - Meal plan for a specific week (1-52)

- `/privacy` - The standard privacy policy with Cookbook's own lists (`src/components/privacy.rs`)
- `/curators` - The curators' library (`src/curators.rs`), in debug builds only; the live site answers "Page not found" until [it is turned on](../issues/one-app-3-turn-curator-pages-on.md)

Invalid day or week numbers will display a helpful error message.

## Sign-in

Login uses Auth0 through `auth_sdk`. Nothing is asked of Auth0 until someone
presses Sign in or comes back from it (`src/auth.rs`), or has signed in to
Cookbook on this browser before: then a hidden frame asks whether they still
are, from any jimhillr app ([auth_sdk decision 0011](../../auth_sdk/docs/decisions/0011-open-signed-in.md),
`tests/already-signed-in.spec.ts`), and session replay stays off. The redirect URI is always the site root
(`https://cookbook.jimhillr.com/`), because Auth0 accepts only an exact
Allowed Callback URL; `infra` manages that list (`WebApp::callback_urls`) and
keeps it to the live site, so with `dx serve` a real account can't sign in. After the redirect, the header
sends the reader back to the page they clicked Login on.
`tests/auth-redirect.spec.ts` checks the redirect URI from other pages.

`/curators` signs in the same way but asks for a token for the curators' API
(`login_to_api`), then asks the [curators' server](../manage_worker/README.md)
who this is. `tests/curators.spec.ts` signs in for real against a pretend
Auth0 (`tests/pretend-auth0.ts`).

## Building

This project is part of a Cargo workspace. To build for production from within the `web` directory, use the npm scripts:

```bash
# Development bundle
npm run bundle

# Production bundle (optimized)
npm run bundle:release
```

Alternatively, you can use the `dx` command directly with the `--package` flag:

```bash
# From the web directory
dx bundle --package web --platform web --release
```

Or run from the parent cookbook directory without the `--package` flag:

```bash
# From the cookbook directory
cd ..
dx bundle --platform web --release
```

The output will be in the `dist/` directory. `mise run release`, which the
deploy runs, builds the same bundle and then writes the pages into it.

## Pages before the app

`cargo run -- site dist/public <YYYY-MM-DD>` (`src/site.rs`) runs after the
bundle. Built for the machine rather than the browser, the same components
draw every page as HTML, and it writes:

- a file for each recipe, plan, book page, the home page, `/privacy` and
  `404.html`, each with its own title, description, canonical link, Open Graph
  tags and, for a recipe, its JSON-LD;
- the Markdown copies `/recipe/42.md`, `/plan/48.md` and `/book.md`, which
  the app fetches and agents read;
- `robots.txt`, `sitemap.xml`, `llms.txt`, and `theme.js`, which applies the
  reader's saved theme before the first paint.

Nobody knows at release what day it will be read, so these pages name no date:
the sidebar lists weekdays and the home page's cards say what is true on any
day. The words sit in `#first-paint`; when the app has drawn the same page, it
takes them away in one step (`src/first_paint.rs`). `today()` in
`src/schedule.rs` is `None` while they are written.

To build the project using cargo directly:

```bash
cargo build
```

To check the project without building:

```bash
cargo check
```

## Testing

This project includes Playwright end-to-end tests. The tests automatically start and stop the development server, so you can simply run:

```bash
npm test
```

For more details on testing, including other test modes and manual setup options, see the [tests README](tests/README.md).

## Project Structure

```
web/
├── src/
│   ├── main.rs        # Entry point: routes, stylesheets and the CSP
│   ├── auth.rs        # Auth0 sign-in button in the header
│   ├── replay.rs      # Session replay, only for visitors who agree
│   ├── index.rs       # Every recipe's title and every week's days, in the app itself
│   ├── content.rs     # The recipes, plans and book, fetched when shown
│   ├── schedule.rs    # Today's recipe and the sidebar's weeks, from
│   │                  #   cookbook_core::calendar and the index
│   ├── first_paint.rs # Swaps the page's words for the app's page
│   ├── site.rs        # Native: writes every page's file at release
│   ├── files.rs       # Native: the Markdown files the app fetches
│   └── components/    # One module per page (home, recipe, plan, not found),
│                      #   plus the header, sidebar and Markdown renderer
├── tests/
│   ├── routing.spec.ts  # Playwright tests for routes
│   └── README.md        # Testing documentation
├── build.rs         # Writes the index from ../content
├── Cargo.toml       # Rust dependencies and project metadata
├── mise.toml        # Tools and standard tasks (mise run ci, dev, ...)
├── Dioxus.toml      # Dioxus build configuration
├── package.json     # npm package for Playwright tests
├── playwright.config.ts  # Playwright test configuration
└── README.md        # This file
```

## Dependencies

This project uses:
- Dioxus 0.7 for building web applications with Rust
- Dioxus Router for client-side routing
- Playwright for end-to-end testing
- `cookbook-core` for recipe data models and traits
- `cookbook-data-md` for reading recipes from Markdown

## Implementation Details

The app carries an index of the content, not the content: `build.rs` writes
each recipe's day, title, status and start-ahead time, and each week's seven
days and theme, which is all the calendar, the menus and the page titles need.
A recipe, a week's shopping list and the book are Markdown files the page
fetches (`src/content.rs`) and reads with the parser in `cookbook-data-md`.
While one is on its way the page shows its title and a "Loading" line, and if
it doesn't arrive, a **Try again** button.

`cookbook-data-md`'s embedded stores hold every recipe, so only native code
(`build.rs`, `src/site.rs`, `src/files.rs` and the tests) may use them. The
release fails if the browser build has a recipe inside.
